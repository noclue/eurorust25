use crate::boxed_types::ValueElements;
use crate::structs::*;
use crate::traits::AnimalTrait;
use crate::traits::DataObjectTrait;
use crate::vim_any::VimAny;
use serde::{de, Deserialize};
use serde_json::{to_value, Value};
use std::fmt;
use crate::struct_type::StructType;

pub struct VimAnyVisitor;

impl<'de> de::Visitor<'de> for VimAnyVisitor {
    type Value = VimAny;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("vim JSON object with _typeName field discrimnator")
    }

    fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut type_name = None;
        let mut map_data: Vec<(String, &serde_json::value::RawValue)> = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            if key == "_typeName" {
                if type_name.is_none() {
                    let value: String = map.next_value()?;
                    type_name = Some(value);
                } // ignore subsequent _typeName fields
                if map_data.is_empty() {
                    break;
                };
            } else {
                let value: &serde_json::value::RawValue = map.next_value()?;
                map_data.push((key, value));
            }
        }
        let Some(type_name) = type_name else {
            return Err(de::Error::missing_field("_typeName"));
        };
        if map_data.is_empty() {
            // Optimize the case when the first element is the discriminator
            // Attempt to deserialize object from type_name and map
            if let Some(dsfunc) = get_object_deserializer(&type_name) {
                let ds = de::value::MapAccessDeserializer::new(map);
                return dsfunc(ds).map_err(de::Error::custom);
            } else {
                let Some(dsfunc) = get_value_deserializer(&type_name) else {
                    // Deserialize into unknown value
                    let mut map_data: serde_json::map::Map<String, Value> =
                        serde_json::map::Map::new();
                    map_data.insert("_typeName".to_string(), to_value(type_name).unwrap());
                    while let Some(key) = map.next_key::<String>()? {
                        let value: serde_json::Value = map.next_value()?;
                        map_data.insert(key, value);
                    }
                    return Ok(VimAny::Unknown(serde_json::Value::Object(map_data)));
                };
                let Some(key) = map.next_key::<String>()? else {
                    return Err(de::Error::custom("Missing key"));
                };
                if key == "_value" {
                    let v: &serde_json::value::RawValue = map.next_value()?;
                    return dsfunc(v).map_err(de::Error::custom).map(|x| VimAny::Value(x));
                }
                return Err(de::Error::custom(format!(
                    "Expected key '_value' and found {}",
                    key
                )));
            }
        };

        // We have buffered all keys try to make sense of it
        // Process value elements
        if let Some(dsfunc) = get_object_deserializer(&type_name) {
            let ds = de::value::MapDeserializer::new(map_data.into_iter());
            return dsfunc(ds).map_err(de::Error::custom);
        }

        // Process value elements
        let Some(dsfunc) = get_value_deserializer(&type_name) else {
            //return Err(de::Error::custom(format!("Unknown variant: {}", type_name)));
            let value: serde_json::Value = serde_json::Value::Object(
                map_data
                    .into_iter()
                    .map(|x| (x.0, to_value(x.1).unwrap()))
                    .chain(std::iter::once((
                        "_typeName".to_string(),
                        to_value(type_name).unwrap(),
                    )))
                    .collect(),
            );
            return Ok(VimAny::Unknown(value));
        };
        if map_data.len() == 1 && map_data[0].0 == "_value" {
            let v: &serde_json::value::RawValue = map_data
                .get(0)
                .ok_or_else(|| de::Error::missing_field("_value"))?
                .1;
            return dsfunc(v).map_err(de::Error::custom).map(|x| VimAny::Value(x));
        }
        Err(de::Error::custom(format!(
            "Misplaced `_value` filed in: {}",
            type_name
        )))
    }
}

pub fn get_value_deserializer(
    type_name: &str,
) -> Option<fn(&serde_json::value::RawValue) -> Result<ValueElements, serde_json::Error>> {
    match type_name {
        "ArrayOfAnyType" => Some(|raw| {
            let value: Vec<VimAny> = serde_json::from_str(raw.get())?;
            Ok(ValueElements::ArrayOfAnyType(value))
        }),
        "ArrayOfDataObject" => Some(|raw| {
            let value: Vec<Box<dyn DataObjectTrait>> = serde_json::from_str(raw.get())?;
            Ok(ValueElements::ArrayOfDataObject(value))
        }),
        "ArrayOfAnimal" => Some(|raw| {
            let value: Vec<Box<dyn AnimalTrait>> = serde_json::from_str(raw.get())?;
            Ok(ValueElements::ArrayOfAnimal(value))
        }),
        "ArrayOfDog" => Some(|raw| {
            let value: Vec<Dog> = serde_json::from_str(raw.get())?;
            Ok(ValueElements::ArrayOfDog(value))
        }),
        "ArrayOfCat" => Some(|raw| {
            let value: Vec<Cat> = serde_json::from_str(raw.get())?;
            Ok(ValueElements::ArrayOfCat(value))
        }),
        "boolean" => Some(|raw| {
            let value: bool = serde_json::from_str(raw.get())?;
            Ok(ValueElements::PrimitiveBoolean(value))
        }),
        "byte" => Some(|raw| {
            let value: i8 = serde_json::from_str(raw.get())?;
            Ok(ValueElements::PrimitiveByte(value))
        }),
        _ => None,
    }
}

fn get_object_deserializer<'de, D: serde::Deserializer<'de>>(
    type_name: &str,
) -> Option<fn(D) -> Result<VimAny, D::Error>> {
    match type_name {
        "Dog" => Some(|ds| Ok(VimAny::Object(Box::new(Dog::deserialize(ds)?)))),
        "Cat" => Some(|ds| Ok(VimAny::Object(Box::new(Cat::deserialize(ds)?)))),
        "Tree" => {
            Some(|ds| Ok(VimAny::Object(Box::new(Tree::deserialize(ds)?))))
        },
        "Apple" => Some(|ds| {
            let v = __TreeVisitor(Some(StructType::Apple));
            Ok(VimAny::Object(Box::new(ds.deserialize_map(v)?)))
        }),
        "Plant" => Some(|ds| Ok(VimAny::Object(Box::new(Plant::deserialize(ds)?)))),
            "Animal" => {
            Some(|ds| Ok(VimAny::Object(Box::new(Animal::deserialize(ds)?))))
        },
        "DataObject" => {
            Some(|ds| Ok(VimAny::Object(Box::new(DataObject::deserialize(ds)?))))
        },
        _ => None,
    }
}
