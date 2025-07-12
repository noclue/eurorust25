use crate::boxed_types::ValueElements;
use crate::deserialize::VimAnyVisitor;
use crate::vim_object_trait::VimObjectTrait;

#[derive(Debug, serde::Serialize)]
#[serde(untagged)]
pub enum VimAny {
    Object(Box<dyn VimObjectTrait>),
    Value(ValueElements),
    Unknown(serde_json::Value),
}

impl<'de> serde::Deserialize<'de> for VimAny {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(VimAnyVisitor)
    }
}
