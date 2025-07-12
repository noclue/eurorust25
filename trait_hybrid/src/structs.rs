use crate::traits::AnimalTrait;
use serde::de;
use serde::de::MapAccess;
use serde::ser::{SerializeStruct,SerializeMap};
use std::collections::HashMap;
use std::fmt::Formatter;
use crate::serde_helper::{DeserializeBinary, SerializeBinary};
use crate::struct_type::StructType;

struct FmtWriter<'a, 'b> {
    formatter: &'a mut Formatter<'b>,
}

impl<'a, 'b> std::io::Write for FmtWriter<'a, 'b> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        // Convert bytes to string and write to formatter
        match std::str::from_utf8(buf) {
            Ok(s) => {
                self.formatter.write_str(s).map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::Other, e)
                })?;
                Ok(buf.len())
            }
            Err(e) => Err(std::io::Error::new(std::io::ErrorKind::InvalidData, e)),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl std::fmt::Debug for Dog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut writer = FmtWriter { formatter: f };
        serde_json::to_writer_pretty(&mut writer, self)
            .map_err(|_| std::fmt::Error)
    }
}


#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(tag = "_typeName")]
pub struct DataObject {
    /// Extra fields that are not part of the schema. This is used to deserialize unknown data
    /// types that come in a field of the current schema.
    #[serde(flatten, skip_serializing)]
    pub extra_fields_: HashMap<String, serde_json::Value>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(tag = "_typeName")]
#[repr(C, align(8))]
pub struct Animal {
    pub name: String,
    /// Extra fields that are not part of the schema. This is used to deserialize unknown data
    /// types that come in a field of the current schema.
    #[serde(flatten, skip_serializing)]
    pub extra_fields_: HashMap<String, serde_json::Value>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(tag = "_typeName")]
pub struct Dog {
    pub name: String,
    pub breed: String,
}

#[derive(Debug)] //, serde::Serialize)] // , serde::Deserialize)]
                 //#[serde(tag = "_typeName")]
pub struct Cat {
    pub name: String,
    pub tricolor: bool,
    //#[serde(skip_serializing_if = "Option::is_none")]
    pub friend: Option<Box<dyn AnimalTrait>>,
    //#[serde(with = "crate::base64::option")]
    pub data: Option<Vec<u8>>,
}

impl serde::Serialize for Cat {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("Cat", 4)?;
        state.serialize_field("_typeName", "Cat")?;
        state.serialize_field("name", &self.name)?;
        state.serialize_field("tricolor", &self.tricolor)?;
        if let Some(field_value) = &self.friend {
            state.serialize_field("friend", field_value)?;
        } else {
            state.skip_field("friend")?;
        };
        if let Some(field_value) = &self.data {
            state.serialize_field("data", &SerializeBinary { value: field_value })?;
        } else {
            state.skip_field("data")?;
        };

        state.end()
    }
}

impl<'de> de::Deserialize<'de> for Cat {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(__CatVisitor)
    }
}

struct __CatVisitor;

impl<'de> de::Visitor<'de> for __CatVisitor {
    type Value = Cat;

    fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
        formatter.write_str("A Cat!")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut field1: Option<String> = None;
        let mut field2: Option<bool> = None;
        let mut field3: Option<Box<dyn AnimalTrait>> = None;
        let mut field4: Option<Vec<u8>> = None;
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "_typeName" => {
                    let discriminator: String = map.next_value()?;
                    if discriminator != "Cat" {
                        return Err(de::Error::custom(format!(
                            "Expected Cat, got {}",
                            discriminator
                        )));
                    }
                }
                "name" => {
                    field1 = Some(map.next_value()?);
                }
                "tricolor" => {
                    field2 = Some(map.next_value()?);
                }
                "friend" => {
                    field3 = Some(map.next_value()?);
                }
                "data" => {
                    field4 = Some(map.next_value::<DeserializeBinary>()?.value);
                }
                _ => {
                    let _: serde_json::Value = map.next_value()?;
                }
            }
        }
        Ok(Cat {
            name: field1.ok_or(de::Error::missing_field("name"))?,
            tricolor: field2.ok_or(de::Error::missing_field("tricolor"))?,
            friend: field3,
            data: field4,
        })
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(tag = "_typeName")]
#[repr(C, align(8))]
pub struct Plant {
    pub color: String,
}

#[derive(Debug)]
pub struct Tree {
    pub color: String,
    pub height: f64,
    pub data: Option<Vec<u8>>,

    pub type_: Option<StructType>,
    /// Extra fields that are not part of the schema. This is used to deserialize unknown data
    /// types that come in a field of the current schema.
    pub extra_fields_: HashMap<String, serde_json::Value>,
}

impl serde::Serialize for Tree {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_map(None)?;
        let type_ = self.type_.as_ref().unwrap_or(&StructType::Tree);
        state.serialize_entry("_typeName", type_)?;
        state.serialize_entry("color", &self.color)?;
        state.serialize_entry("height", &self.height)?;
        if let Some(field_value) = &self.data {
            state.serialize_entry("data", &SerializeBinary { value: field_value })?;
        }

        for (key, value) in &self.extra_fields_ {
            state.serialize_entry(key, &value)?;
        }

        state.end()
    }
}


impl<'de> de::Deserialize<'de> for Tree {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(__TreeVisitor(None))
    }
}

pub struct __TreeVisitor(pub Option<StructType>);

impl<'de> de::Visitor<'de> for __TreeVisitor {
    type Value = Tree;

    fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
        formatter.write_str("A tree!")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut field1: Option<String> = None;
        let mut field2: Option<f64> = None;
        let mut field3: Option<Vec<u8>> = None;
        let mut type_: Option<StructType> = self.0;
        let mut extra_fields_: HashMap<String, serde_json::Value> = HashMap::new();
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "_typeName" => {
                    let discriminator: StructType = map.next_value()?;
                    if discriminator != StructType::Tree {
                        type_ = Some(discriminator);
                    }
                }
                "color" => {
                    field1 = Some(map.next_value()?);
                }
                "height" => {
                    field2 = Some(map.next_value()?);
                }
                "data" => {
                    field3 = Some(map.next_value::<DeserializeBinary>()?.value);
                }
                _ => {
                    let value: serde_json::Value = map.next_value()?;
                    extra_fields_.insert(key, value);
                }
            }
        }
        Ok(Tree {
            color: field1.ok_or(de::Error::missing_field("color"))?,
            height: field2.ok_or(de::Error::missing_field("height"))?,
            data: field3,
            type_,
            extra_fields_,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dog_debug_implementation() {
        let dog = Dog {
            name: String::from("Rex"),
            breed: String::from("Golden Retriever"),
        };

        // Format the dog using Debug trait
        let debug_output = format!("{:?}", dog);

        // Parse the output as JSON to verify it's valid
        let parsed: serde_json::Value = serde_json::from_str(&debug_output)
            .expect("Debug output should be valid JSON");

        // Check the values are correctly serialized
        assert_eq!(parsed["_typeName"], "Dog");
        assert_eq!(parsed["name"], "Rex");
        assert_eq!(parsed["breed"], "Golden Retriever");

        // Verify the output has pretty formatting (contains newlines and indentation)
        assert!(debug_output.contains("\n"));
        assert!(debug_output.contains("  "));
    }
}
