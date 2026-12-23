//! Text in a language: the values of `rdf:langString`.

/// A string and a language tag without case, as RDF 1.2 and `rdf:PlainLiteral` have them.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct LanguageString {
    text: Box<str>,
    language: Box<str>,
}
impl LanguageString {
    /// `None` if the tag does not have the form that the RDF syntaxes require.
    pub fn try_new(text: &str, language: &str) -> Option<Self> {
        Self::is_tag(language).then(|| Self {
            text: text.into(),
            language: language.to_ascii_lowercase().into(),
        })
    }
    // Letters, then groups of letters and digits after hyphens, each of 1 to 8.
    fn is_tag(language: &str) -> bool {
        let mut parts = language.split('-');
        let has_length = |part: &str| (1..=8).contains(&part.len());
        parts.next().is_some_and(|first| {
            has_length(first) && first.bytes().all(|byte| byte.is_ascii_alphabetic())
        }) && parts
            .all(|part| has_length(part) && part.bytes().all(|byte| byte.is_ascii_alphanumeric()))
    }
}
