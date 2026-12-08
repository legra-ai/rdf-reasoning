//! Source-only format-neutral transport recomputes the checked interpretation.
use super::{XsdDatatype, XsdInterpretation};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
impl Serialize for XsdInterpretation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Wire<'a> {
            datatype: XsdDatatype,
            lexical: &'a str,
        }
        Wire {
            datatype: self.datatype(),
            lexical: self.lexical(),
        }
        .serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for XsdInterpretation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            datatype: XsdDatatype,
            lexical: String,
        }
        let wire = Wire::deserialize(deserializer)?;
        wire.datatype
            .interpret(&wire.lexical)
            .map_err(serde::de::Error::custom)
    }
}
