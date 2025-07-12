use serde::de;
use serde::ser::SerializeStruct;
use crate::deserialize::get_value_deserializer;
use crate::structs::*;
use crate::traits::AnimalTrait;
use crate::traits::DataObjectTrait;
use crate::vim_any::VimAny;

/// enum of boxed data types used inside VimAny enum. This is used to return arrays of specific types
/// and primitives in VIM API *Any* placeholders.
#[derive(Debug)]
pub enum ValueElements {
    /// A boxed array of *Any*.
    ArrayOfAnyType(Vec<VimAny>),
    /// A boxed array of *Animal*.
    ArrayOfDataObject(Vec<Box<dyn DataObjectTrait>>),
    /// A boxed array of *Animal*.
    ArrayOfAnimal(Vec<Box<dyn AnimalTrait>>),
    /// A boxed array of *Dog*.
    ArrayOfDog(Vec<Dog>),
    /// A boxed array of *Cat*.
    ArrayOfCat(Vec<Cat>),
    /// A boxed Boolean primitive.
    PrimitiveBoolean(bool),
    /// A boxed array of *PrimitiveBoolean*.
    ArrayOfBoolean(Vec<bool>),
    /// A boxed Byte primitive.
    PrimitiveByte(i8),
}

impl serde::Serialize for ValueElements {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut state = serializer.serialize_struct("ValueElements", 2)?;
        match self {
            ValueElements::ArrayOfAnyType(value) => {
                state.serialize_field("_typeName", "ArrayOfAnyType")?;
                state.serialize_field("_value", value)?;
            }
            ValueElements::ArrayOfDataObject(value) => {
                state.serialize_field("_typeName", "ArrayOfDataObject")?;
                state.serialize_field("_value", value)?;
            }
            ValueElements::ArrayOfAnimal(value) => {
                state.serialize_field("_typeName", "ArrayOfAnimal")?;
                state.serialize_field("_value", value)?;
            }
            ValueElements::ArrayOfDog(value) => {
                state.serialize_field("_typeName", "ArrayOfDog")?;
                state.serialize_field("_value", value)?;
            }
            ValueElements::ArrayOfCat(value) => {
                state.serialize_field("_typeName", "ArrayOfCat")?;
                state.serialize_field("_value", value)?;
            }
            ValueElements::PrimitiveBoolean(value) => {
                state.serialize_field("_typeName", "boolean")?;
                state.serialize_field("_value", value)?;
            }
            ValueElements::ArrayOfBoolean(value) => {
                state.serialize_field("_typeName", "ArrayOfBoolean")?;
                state.serialize_field("_value", value)?;
            }
            ValueElements::PrimitiveByte(value) => {
                state.serialize_field("_typeName", "byte")?;
                state.serialize_field("_value", value)?;
            }
        }
        state.end()
    }
}

impl<'de> de::Deserialize<'de> for ValueElements {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(__ValueElementsVisitor)
    }
}

struct __ValueElementsVisitor;

impl<'de> de::Visitor<'de> for __ValueElementsVisitor {
    type Value = ValueElements;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("A ValueElements!")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: de::MapAccess<'de>,
    {
        let mut type_name: Option<String> = None;
        let mut value: Option<&serde_json::value::RawValue> = None;
        while let Some(key) = map.next_key()? {
            match key {
                "_typeName" => {
                    if type_name.is_some() {
                        return Err(de::Error::duplicate_field("_typeName"));
                    }
                    type_name = Some(map.next_value()?);
                }
                "_value" => {
                    if value.is_some() {
                        return Err(de::Error::duplicate_field("_value"));
                    }
                    value = Some(map.next_value()?);
                }
                _ => {
                    return Err(de::Error::unknown_field(key, &["_typeName", "_value"]));
                }
            }
        }
        let type_name = type_name.ok_or_else(|| de::Error::missing_field("_typeName"))?;
        let value = value.ok_or_else(|| de::Error::missing_field("_value"))?;
        let Some(dsfunc) = get_value_deserializer(type_name.as_str()) else {
            return Err(de::Error::custom(format!("Unknown type: {}", type_name)));
        };
        dsfunc(value).map_err(de::Error::custom)       
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    #[test]
    fn test_serialize_value_elements() {
        let value = ValueElements::PrimitiveBoolean(true);
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, r#"{"_typeName":"boolean","_value":true}"#);
    }

    #[test]
    fn test_deserialize_value_elements() {
        let json = r#"{"_typeName":"boolean","_value":true}"#;
        let value: ValueElements = serde_json::from_str(json).unwrap();
        match value {
            ValueElements::PrimitiveBoolean(value) => {
                assert_eq!(value, true);
            }
            _ => panic!("Expected PrimitiveBoolean"),
        }
    }
    
    // Test for ValueElements::ArrayOfAnyType
    #[test]
    fn test_serialize_array_of_any_type() {
        let value = ValueElements::ArrayOfAnyType(vec![VimAny::Value(ValueElements::PrimitiveBoolean(true))]);
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(json, r#"{"_typeName":"ArrayOfAnyType","_value":[{"_typeName":"boolean","_value":true}]}"#);
    }
    
    #[test]
    fn test_deserialize_array_of_any_type() {
        let json = r#"{"_typeName":"ArrayOfAnyType","_value":[{"_typeName":"boolean","_value":true}]}"#;
        let value: ValueElements = serde_json::from_str(json).unwrap();
        match value {
            ValueElements::ArrayOfAnyType(value) => {
                assert_eq!(value.len(), 1);
                match value[0] {
                    VimAny::Value(ValueElements::PrimitiveBoolean(value)) => {
                        assert_eq!(value, true);
                    }
                    _ => panic!("Expected PrimitiveBoolean"),
                }
            }
            _ => panic!("Expected ArrayOfAnyType"),
        }
    }
}
