//! Balanced content tokenization and namespace/DOM construction.
use super::lexical::{Lexical, XmlVersion};
use super::{
    Element, NamespaceId, Node, RDF_XML_LITERAL_MAX_DEPTH, RDF_XML_LITERAL_MAX_NODES,
    RdfXmlLiteralError as Error,
};
use iri_rfc3987::IriRef;
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use std::collections::BTreeMap;

const ROOT: &str = "_rdf_literal_";
const XML: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS: &str = "http://www.w3.org/2000/xmlns/";
type Bindings = Vec<(String, Option<NamespaceId>)>; // bounded: one byte-capped start tag.
struct Frame {
    qname: String,
    element: Option<Element>,
    // bounded: one literal's retained node cap.
    children: Vec<Node>,
    bindings: Bindings,
}
impl Frame {
    fn root() -> Self {
        Self {
            qname: ROOT.to_owned(),
            element: None,
            children: Vec::new(),
            bindings: Vec::new(),
        }
    }
    fn finish(self) -> Node {
        let mut element = self.element.expect("only non-root frames become elements");
        element.children = self.children;
        Node::Element(element)
    }
}

pub(super) struct Parsed {
    pub nodes: Vec<Node>,        // bounded: retained node cap.
    pub namespaces: Vec<String>, // bounded: declared URI bytes plus fixed names.
}

pub(super) struct Parser {
    version: XmlVersion,
    // bounded: depth cap plus one synthetic root frame.
    frames: Vec<Frame>,
    units: usize,
    // bounded: active declarations from one byte/node-capped literal.
    prefixes: BTreeMap<String, NamespaceId>,
    // bounded: unique declared URI bytes plus three fixed namespaces.
    uris: BTreeMap<String, NamespaceId>,
}
impl Parser {
    pub fn parse(input: &str) -> Result<Parsed, Error> {
        Self::parse_version(input, XmlVersion::Xml11)
    }
    pub fn parse_version(input: &str, version: XmlVersion) -> Result<Parsed, Error> {
        Self::parse_with_context(input, version, &[])
    }

    pub(super) fn parse_with_context(
        input: &str,
        version: XmlVersion,
        context: &[(&str, &str)],
    ) -> Result<Parsed, Error> {
        let normalized = Lexical::normalize_lines(input, version);
        // A synthetic unnamespaced root admits content sequences and prevents
        // the tokenizer treating leading U+FEFF content as an encoding BOM.
        let wrapped = format!("<{ROOT}>{normalized}</{ROOT}>");
        let mut reader = Reader::from_str(&wrapped);
        reader.config_mut().check_comments = true;
        reader.config_mut().check_end_names = true;
        let mut parser = Self {
            version,
            frames: vec![Frame::root()],
            units: 0,
            prefixes: BTreeMap::new(),
            uris: [
                ("".to_owned(), NamespaceId(0)),
                (XML.to_owned(), NamespaceId(1)),
                (XMLNS.to_owned(), NamespaceId(2)),
            ]
            .into_iter()
            .collect(),
        };
        for &(prefix, uri) in context {
            parser.reserve()?;
            if (!prefix.is_empty() && !Lexical::ncname(prefix))
                || parser.prefixes.contains_key(prefix)
            {
                return Err(Error::InvalidLexical);
            }
            validate_namespace_binding(prefix, uri)?;
            let id = parser.intern(uri);
            parser.prefixes.insert(prefix.to_owned(), id);
        }
        let mut first = true;
        let mut result = None;
        loop {
            let event = reader.read_event().map_err(|_| Error::InvalidLexical)?;
            if first {
                first = false;
                if !matches!(&event, Event::Start(e) if e.name().as_ref() == ROOT) {
                    return Err(Error::InvalidLexical);
                }
                continue;
            }
            if let Some(nodes) = result.take() {
                if matches!(event, Event::Eof) {
                    return Ok(parser.finish(nodes));
                }
                return Err(Error::InvalidLexical);
            }
            match event {
                Event::Start(tag) => {
                    let frame = parser.start(&tag)?;
                    parser.frames.push(frame);
                }
                Event::Empty(tag) => {
                    let mut frame = parser.start(&tag)?;
                    parser.restore(&mut frame);
                    parser.append(frame.finish())?;
                }
                Event::End(tag) => {
                    let mut frame = parser.frames.pop().ok_or(Error::InvalidLexical)?;
                    if tag.name().as_ref() != frame.qname.as_str() {
                        return Err(Error::InvalidLexical);
                    }
                    if frame.element.is_none() {
                        result = Some(frame.children);
                    } else {
                        parser.restore(&mut frame);
                        parser.append(frame.finish())?;
                    }
                }
                Event::Text(text) => {
                    let raw = text.as_ref();
                    if raw.contains("]]>") {
                        return Err(Error::InvalidLexical);
                    }
                    parser.leaf(Node::Text(Lexical::decode(raw, false, version)?))?;
                }
                Event::GeneralRef(reference) => parser.leaf(Node::Text(
                    Lexical::reference(reference.as_ref(), version)?.to_string(),
                ))?,
                Event::CData(data) => {
                    let text = data.as_ref();
                    Lexical::validate_literals(text, version)?;
                    parser.leaf(Node::Cdata(text.to_owned()))?;
                }
                Event::Comment(data) => {
                    let text = data.as_ref();
                    Lexical::validate_literals(text, version)?;
                    if text.contains("--") || text.ends_with('-') {
                        return Err(Error::InvalidLexical);
                    }
                    parser.leaf(Node::Comment(text.to_owned()))?;
                }
                Event::PI(data) => {
                    let (target, text) = Lexical::pi(data.as_ref(), version)?;
                    parser.leaf(Node::Pi(target, text))?;
                }
                Event::Decl(_) | Event::DocType(_) | Event::Eof => {
                    return Err(Error::InvalidLexical);
                }
            }
        }
    }
    fn reserve(&mut self) -> Result<(), Error> {
        self.units += 1;
        if self.units > RDF_XML_LITERAL_MAX_NODES {
            return Err(Error::TooManyNodes);
        }
        Ok(())
    }
    fn depth(&self) -> Result<(), Error> {
        if self.frames.len() > RDF_XML_LITERAL_MAX_DEPTH {
            return Err(Error::TooDeep);
        }
        Ok(())
    }
    fn append(&mut self, node: Node) -> Result<(), Error> {
        self.depth()?;
        self.frames
            .last_mut()
            .ok_or(Error::InvalidLexical)?
            .children
            .push(node);
        Ok(())
    }
    fn leaf(&mut self, node: Node) -> Result<(), Error> {
        self.depth()?;
        if let Node::Text(text) = &node {
            if text.is_empty() {
                return Ok(());
            }
            if let Some(Node::Text(previous)) = self
                .frames
                .last_mut()
                .ok_or(Error::InvalidLexical)?
                .children
                .last_mut()
            {
                previous.push_str(text);
                return Ok(());
            }
        }
        self.reserve()?;
        self.append(node)
    }
    fn intern(&mut self, uri: &str) -> NamespaceId {
        if let Some(id) = self.uris.get(uri) {
            return *id;
        }
        let id = NamespaceId(self.uris.len());
        self.uris.insert(uri.to_owned(), id);
        id
    }
    fn finish(self, mut nodes: Vec<Node>) -> Parsed {
        // bounded: one entry per declared URI plus three fixed namespaces.
        let mut ranks = vec![NamespaceId(0); self.uris.len()];
        let mut namespaces = Vec::with_capacity(self.uris.len());
        for (rank, (uri, id)) in self.uris.into_iter().enumerate() {
            ranks[id.0] = NamespaceId(rank);
            namespaces.push(uri);
        }
        for node in &mut nodes {
            node.remap_namespaces(&ranks);
        }
        Parsed { nodes, namespaces }
    }
    fn restore(&mut self, frame: &mut Frame) {
        for (prefix, previous) in frame.bindings.drain(..).rev() {
            match previous {
                Some(uri) => {
                    self.prefixes.insert(prefix, uri);
                }
                None => {
                    self.prefixes.remove(&prefix);
                }
            }
        }
    }
    fn resolve(&self, prefix: Option<&str>, attribute: bool) -> Result<NamespaceId, Error> {
        if prefix == Some("xml") {
            return Ok(NamespaceId(1));
        }
        if prefix == Some("xmlns") {
            return Err(Error::InvalidLexical);
        }
        if prefix.is_none() && attribute {
            return Ok(NamespaceId(0));
        }
        let prefix = prefix.unwrap_or("");
        if let Some(uri) = self.prefixes.get(prefix) {
            return Ok(*uri);
        }
        if prefix.is_empty() {
            Ok(NamespaceId(0))
        } else {
            Err(Error::InvalidLexical)
        }
    }
    fn start(&mut self, tag: &BytesStart<'_>) -> Result<Frame, Error> {
        self.depth()?;
        self.reserve()?;
        let raw_name = tag.name();
        let qname = raw_name.as_ref();
        let (prefix, local) = Lexical::qname(qname)?;
        // bounded: attributes belong to this byte-capped tag and count as units.
        Lexical::attribute_syntax(tag.attributes_raw())?;
        let mut attrs = Vec::new();
        for attribute in tag.attributes() {
            self.reserve()?;
            let attribute = attribute.map_err(|_| Error::InvalidLexical)?;
            let name = attribute.key.as_ref();
            Lexical::qname(name)?;
            attrs.push((
                name.to_owned(),
                Lexical::decode(attribute.value.as_ref(), true, self.version)?,
            ));
        }
        let mut bindings = Vec::new(); // bounded: this start tag's attributes.
        for (name, value) in &attrs {
            let binding = if name == "xmlns" {
                Some("")
            } else {
                name.strip_prefix("xmlns:")
            };
            if let Some(binding) = binding {
                validate_namespace_binding(binding, value)?;
                let namespace = self.intern(value);
                let previous = self.prefixes.insert(binding.to_owned(), namespace);
                bindings.push((binding.to_owned(), previous));
            }
        }
        let namespace = self.resolve(prefix, false)?;
        let mut attributes = BTreeMap::new(); // bounded: current tag's capped units.
        for (name, value) in attrs {
            let (prefix, local) = Lexical::qname(&name)?;
            let namespace = if name == "xmlns" || prefix == Some("xmlns") {
                NamespaceId(2)
            } else {
                self.resolve(prefix, true)?
            };
            if attributes
                .insert((namespace, local.to_owned()), value)
                .is_some()
            {
                return Err(Error::InvalidLexical);
            }
        }
        Ok(Frame {
            qname: qname.to_owned(),
            element: Some(Element {
                namespace,
                prefix: prefix.map(str::to_owned),
                local: local.to_owned(),
                attributes,
                children: Vec::new(),
            }),
            children: Vec::new(),
            bindings,
        })
    }
}

fn validate_namespace_binding(prefix: &str, uri: &str) -> Result<(), Error> {
    if prefix == "xmlns"
        || (prefix == "xml" && uri != XML)
        || (prefix != "xml" && uri == XML)
        || uri == XMLNS
        || (!prefix.is_empty() && uri.is_empty())
        || !uri.is_ascii()
        || IriRef::parse(uri).is_err()
    {
        return Err(Error::InvalidLexical);
    }
    Ok(())
}
