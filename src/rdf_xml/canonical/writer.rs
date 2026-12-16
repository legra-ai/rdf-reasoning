//! Reparse validated XML to preserve qualified names discarded by DOM equality.
use super::{RDF_XML_CANONICAL_MAX_BYTES, RdfXmlCanonicalError as Error};
use crate::rdf_xml::lexical::{Lexical, XmlVersion};
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use std::collections::BTreeMap;

const ROOT: &str = "_rdf_literal_";
const XML: &str = "http://www.w3.org/XML/1998/namespace";
type Undo = Vec<(String, Option<usize>)>; // bounded: one input-capped start tag.
struct Frame {
    qname: String,
    bindings: Undo,
    rendered: Undo,
}
struct Attribute {
    namespace: usize,
    prefix: Option<String>,
    local: String,
    value: String,
}

pub(super) struct Writer<'a> {
    namespaces: &'a [String],
    // bounded: active declarations within the validated byte/node/depth caps.
    bindings: BTreeMap<String, usize>,
    // bounded: visibly rendered declarations on the active bounded ancestor path.
    rendered: BTreeMap<String, usize>,
    // bounded: every append checks RDF_XML_CANONICAL_MAX_BYTES first.
    output: String,
}
impl<'a> Writer<'a> {
    pub(super) fn write(
        input: &str,
        namespaces: &'a [String],
        context: Option<&[(&str, &str)]>,
    ) -> Result<String, Error> {
        let normalized = Lexical::normalize_lines(input, XmlVersion::Xml10);
        // bounded: one capped input plus a constant namespace-neutral wrapper.
        let wrapped = format!("<{ROOT}>{normalized}</{ROOT}>");
        let mut reader = Reader::from_str(&wrapped);
        let mut writer = Self {
            namespaces,
            bindings: BTreeMap::new(),
            rendered: BTreeMap::new(),
            output: String::new(),
        };
        for &(prefix, uri) in context.unwrap_or_default() {
            writer
                .bindings
                .insert(prefix.to_owned(), writer.namespace(uri));
        }
        // bounded: input already passed the shared depth limit.
        let mut frames = Vec::new();
        let mut first = true;
        loop {
            match reader.read_event().map_err(|_| Error::InvalidXml10)? {
                Event::Start(tag) if first => {
                    let _ = tag;
                    first = false;
                }
                Event::Start(tag) => {
                    let apex = context.is_some() && frames.is_empty();
                    frames.push(writer.start(&tag, apex)?);
                }
                Event::Empty(tag) => {
                    let frame = writer.start(&tag, context.is_some() && frames.is_empty())?;
                    writer.end(frame)?;
                }
                Event::End(_) => {
                    if let Some(frame) = frames.pop() {
                        writer.end(frame)?;
                    }
                }
                Event::Text(text) => writer.escape(
                    &Lexical::decode(text.as_ref(), false, XmlVersion::Xml10)?,
                    false,
                )?,
                Event::GeneralRef(reference) => writer.escape(
                    &Lexical::reference(reference.as_ref(), XmlVersion::Xml10)?.to_string(),
                    false,
                )?,
                Event::CData(text) => writer.escape(text.as_ref(), false)?,
                Event::Comment(text) => {
                    writer.raw("<!--")?;
                    writer.comment_data(text.as_ref())?;
                    writer.raw("-->")?;
                }
                Event::PI(text) => {
                    let (target, data) = Lexical::pi(text.as_ref(), XmlVersion::Xml10)?;
                    writer.raw("<?")?;
                    writer.raw(&target)?;
                    if !data.is_empty() {
                        writer.raw(" ")?;
                        writer.comment_data(&data)?;
                    }
                    writer.raw("?>")?;
                }
                Event::Eof => return Ok(writer.output),
                Event::Decl(_) | Event::DocType(_) => return Err(Error::InvalidXml10),
            }
        }
    }
    fn namespace(&self, uri: &str) -> usize {
        self.namespaces
            .binary_search_by(|value| value.as_str().cmp(uri))
            .expect("validated namespace table contains every declaration")
    }
    fn resolve(&self, prefix: Option<&str>, attribute: bool) -> usize {
        if prefix == Some("xml") {
            return self.namespace(XML);
        }
        if prefix.is_none() && attribute {
            return self.namespace("");
        }
        self.bindings
            .get(prefix.unwrap_or(""))
            .copied()
            .unwrap_or_else(|| {
                assert!(prefix.is_none(), "validated prefix is bound");
                self.namespace("")
            })
    }
    fn start(&mut self, tag: &BytesStart<'_>, preserve_bindings: bool) -> Result<Frame, Error> {
        let name = tag.name();
        let (prefix, local) = Lexical::qname(name.as_ref())?;
        // bounded: one validated byte-capped tag, including decoded attributes.
        let mut raw_attributes = Vec::new();
        let mut bindings = Vec::new();
        for attribute in tag.attributes() {
            let attribute = attribute.map_err(|_| Error::InvalidXml10)?;
            let name = attribute.key.as_ref();
            let value = Lexical::decode(attribute.value.as_ref(), true, XmlVersion::Xml10)?;
            let binding = if name == "xmlns" {
                Some("")
            } else {
                name.strip_prefix("xmlns:")
            };
            if let Some(binding) = binding {
                let previous = self
                    .bindings
                    .insert(binding.to_owned(), self.namespace(&value));
                bindings.push((binding.to_owned(), previous));
            } else {
                raw_attributes.push((name.to_owned(), value));
            }
        }
        // bounded: one desired binding per active prefix at this capped apex,
        // or per visible prefix in an ordinary capped tag.
        let mut visible = if preserve_bindings {
            self.bindings.clone()
        } else {
            BTreeMap::new()
        };
        visible.insert(prefix.unwrap_or("").to_owned(), self.resolve(prefix, false));
        // bounded: ordinary attributes of this capped tag only.
        let mut attributes = Vec::new();
        for (name, value) in raw_attributes {
            let (prefix, local) = Lexical::qname(&name)?;
            let namespace = self.resolve(prefix, true);
            if let Some(prefix) = prefix
                && prefix != "xml"
            {
                visible.insert(prefix.to_owned(), namespace);
            }
            attributes.push(Attribute {
                namespace,
                prefix: prefix.map(str::to_owned),
                local: local.to_owned(),
                value,
            });
        }
        attributes.sort_by(|left, right| {
            (left.namespace, &left.local).cmp(&(right.namespace, &right.local))
        });
        self.raw("<")?;
        self.qname(prefix, local)?;
        let mut rendered = Vec::new(); // bounded: visible bindings of this tag.
        for (prefix, namespace) in visible {
            if prefix == "xml" {
                continue;
            }
            let previous = self.rendered.get(&prefix).copied();
            if previous == Some(namespace)
                || (prefix.is_empty()
                    && previous.is_none()
                    && self.namespaces[namespace].is_empty())
            {
                continue;
            }
            self.raw(" xmlns")?;
            if !prefix.is_empty() {
                self.raw(":")?;
                self.raw(&prefix)?;
            }
            self.raw("=\"")?;
            self.escape(&self.namespaces[namespace], true)?;
            self.raw("\"")?;
            self.rendered.insert(prefix.clone(), namespace);
            rendered.push((prefix, previous));
        }
        for attribute in attributes {
            self.raw(" ")?;
            self.qname(attribute.prefix.as_deref(), &attribute.local)?;
            self.raw("=\"")?;
            self.escape(&attribute.value, true)?;
            self.raw("\"")?;
        }
        self.raw(">")?;
        Ok(Frame {
            qname: name.as_ref().to_owned(),
            bindings,
            rendered,
        })
    }
    fn end(&mut self, frame: Frame) -> Result<(), Error> {
        self.raw("</")?;
        self.raw(&frame.qname)?;
        self.raw(">")?;
        Self::restore(&mut self.bindings, frame.bindings);
        Self::restore(&mut self.rendered, frame.rendered);
        Ok(())
    }
    fn restore(map: &mut BTreeMap<String, usize>, undo: Undo) {
        for (prefix, previous) in undo.into_iter().rev() {
            if let Some(previous) = previous {
                map.insert(prefix, previous);
            } else {
                map.remove(&prefix);
            }
        }
    }
    fn qname(&mut self, prefix: Option<&str>, local: &str) -> Result<(), Error> {
        if let Some(prefix) = prefix {
            self.raw(prefix)?;
            self.raw(":")?;
        }
        self.raw(local)
    }
    fn raw(&mut self, text: &str) -> Result<(), Error> {
        if text.len() > RDF_XML_CANONICAL_MAX_BYTES - self.output.len() {
            return Err(Error::OutputTooLarge);
        }
        self.output.push_str(text);
        Ok(())
    }
    fn escape(&mut self, text: &str, attribute: bool) -> Result<(), Error> {
        for c in text.chars() {
            match c {
                '&' => self.raw("&amp;")?,
                '<' => self.raw("&lt;")?,
                '>' if !attribute => self.raw("&gt;")?,
                '"' if attribute => self.raw("&quot;")?,
                '\t' if attribute => self.raw("&#x9;")?,
                '\n' if attribute => self.raw("&#xA;")?,
                '\r' => self.raw("&#xD;")?,
                _ => {
                    self.raw(c.encode_utf8(&mut [0; 4]))?;
                }
            }
        }
        Ok(())
    }
    fn comment_data(&mut self, text: &str) -> Result<(), Error> {
        for chunk in text.split_inclusive('\r') {
            if let Some(before) = chunk.strip_suffix('\r') {
                self.raw(before)?;
                self.raw("&#xD;")?;
            } else {
                self.raw(chunk)?;
            }
        }
        Ok(())
    }
}
