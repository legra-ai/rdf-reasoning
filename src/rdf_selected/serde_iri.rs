//! Checked IRI transport for selectable datatypes.
use super::RdfSelectedDatatype;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

impl Serialize for RdfSelectedDatatype {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.iri())
    }
}
impl<'de> Deserialize<'de> for RdfSelectedDatatype {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let iri = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
        Self::from_iri(&iri)
            .ok_or_else(|| serde::de::Error::custom("unknown selectable datatype IRI"))
    }
}
