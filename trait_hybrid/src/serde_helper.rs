use base64::Engine;

pub mod vec {
    use serde::{Deserialize, Deserializer, Serializer};
    use base64::{self, Engine};

    pub fn serialize<S: Serializer>(v: &Vec<u8>, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&base64::display::Base64Display::new(
            v,
            &base64::engine::general_purpose::STANDARD
        ))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let base64 = String::deserialize(d)?;
        base64::engine::general_purpose::STANDARD.decode(base64.as_bytes())
            .map_err(|e| serde::de::Error::custom(e))
    }
}

pub mod option {
    use serde::{Deserialize, Deserializer, Serializer};
    use base64::{self, Engine};

    pub fn serialize<S: Serializer>(v: &Option<Vec<u8>>, serializer: S) -> Result<S::Ok, S::Error> {
        match v {
            Some(v) => serializer.collect_str(&base64::display::Base64Display::new(
                v,
                &base64::engine::general_purpose::STANDARD
            )),
            None => serializer.serialize_none()
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<u8>>, D::Error> {
        let base64 = Option::<String>::deserialize(d)?;
        match base64 {
            Some(base64) => base64::engine::general_purpose::STANDARD.decode(base64.as_bytes())
                .map_err(|e| serde::de::Error::custom(e))
                .map(Some),
            None => Ok(None)
        }
    }
}

pub struct SerializeBinary<'a> {
    pub value: &'a Vec<u8>,
}

impl<'a> serde::Serialize for SerializeBinary<'a> {
    fn serialize<S>(&self, s: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        s.collect_str(&base64::display::Base64Display::new(
            self.value,
            &base64::engine::general_purpose::STANDARD,
        ))
    }
}

pub struct DeserializeBinary {
    pub value: Vec<u8>,
}

impl<'de> serde::Deserialize<'de> for DeserializeBinary {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let field = String::deserialize(deserializer)?;
        base64::engine::general_purpose::STANDARD.decode(field.as_bytes())
            .map(|d| DeserializeBinary { value: d })
            .map_err(|e| serde::de::Error::custom(e))
    }
}