use crate::convert::CastFrom;
use crate::dyn_serialize;
use crate::struct_type::StructType;
use crate::structs::{Animal, Cat, DataObject, Dog, Plant, Tree};
use crate::vim_any::VimAny;
use crate::vim_object_trait::VimObjectTrait;
use serde::de;
use std::{any, fmt};

pub trait DataObjectTrait: VimObjectTrait {}

impl serde::Serialize for dyn DataObjectTrait {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        dyn_serialize::dyn_serialize(self.as_vim_object_ref(), serializer)
    }
}

impl<'de> de::Deserialize<'de> for Box<dyn DataObjectTrait> {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(DataObjectTraitVisitor)
    }
}

struct DataObjectTraitVisitor;

impl<'de> de::Visitor<'de> for DataObjectTraitVisitor {
    type Value = Box<dyn DataObjectTrait>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a valid DataObjectTrait JSON object with a _typeName field")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: de::MapAccess<'de>,
    {
        let deserializer = de::value::MapAccessDeserializer::new(&mut map);
        let any: VimAny = de::Deserialize::deserialize(deserializer)?;
        match any {
            VimAny::Object(obj) => Ok(CastFrom::from_box(obj)
                .map_err(|_| de::Error::custom("Internal error converting to trait type"))?),
            VimAny::Value(value) => Err(de::Error::custom(format!(
                "expected object not wrapped value: {:?}",
                value
            ))),
            VimAny::Unknown(value) => {
                // Deserialize into DataObject and then cast to trait
                let data_object: DataObject =
                    serde_json::from_value(value).map_err(de::Error::custom)?;
                Ok(Box::new(data_object))
            }
        }
    }
}

/// Logic to cast VIM trait references into DataObjectTrait.
impl<From: VimObjectTrait + ?Sized + 'static> CastFrom<From> for dyn DataObjectTrait {
    fn from_ref<'a>(from: &'a From) -> Option<&'a Self> {
        let data_type = from.data_type();
        match data_type {
            StructType::DataObject => Some(from.as_any_ref().downcast_ref::<DataObject>()?),
            StructType::Animal => Some(from.as_any_ref().downcast_ref::<Animal>()?),
            StructType::Dog => Some(from.as_any_ref().downcast_ref::<Dog>()?),
            StructType::Cat => Some(from.as_any_ref().downcast_ref::<Cat>()?),
            StructType::Plant => Some(from.as_any_ref().downcast_ref::<Plant>()?),
            StructType::Tree => Some(from.as_any_ref().downcast_ref::<Tree>()?),
            _ => None,
        }
    }

    fn from_box(from: Box<From>) -> Result<Box<Self>, Box<dyn any::Any + 'static>> {
        let data_type = from.data_type();
        match data_type {
            StructType::DataObject => Ok(from.as_any_box().downcast::<DataObject>()?),
            StructType::Animal => Ok(from.as_any_box().downcast::<Animal>()?),
            StructType::Dog => Ok(from.as_any_box().downcast::<Dog>()?),
            StructType::Cat => Ok(from.as_any_box().downcast::<Cat>()?),
            StructType::Plant => Ok(from.as_any_box().downcast::<Plant>()?),
            StructType::Tree => Ok(from.as_any_box().downcast::<Tree>()?),
            _ => Err(from.as_any_box()),
        }
    }
}

impl DataObjectTrait for DataObject {}

impl DataObjectTrait for Animal {}

impl DataObjectTrait for Dog {}

impl DataObjectTrait for Cat {}

impl DataObjectTrait for Plant {}

impl DataObjectTrait for Tree {}

pub trait AnimalTrait: DataObjectTrait {
    fn name(&self) -> &str;
}

impl serde::Serialize for dyn AnimalTrait {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        dyn_serialize::dyn_serialize(self.as_vim_object_ref(), serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Box<dyn AnimalTrait> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(AnimalVisitor)
    }
}

struct AnimalVisitor;

impl<'de> de::Visitor<'de> for AnimalVisitor {
    type Value = Box<dyn AnimalTrait>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a valid AnimalTrait JSON object with a _typeName field")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: de::MapAccess<'de>,
    {
        let deserializer = de::value::MapAccessDeserializer::new(&mut map);
        let any: VimAny = de::Deserialize::deserialize(deserializer)?;
        match any {
            VimAny::Object(obj) => Ok(CastFrom::from_box(obj)
                .map_err(|_| de::Error::custom("Internal error converting to trait type"))?),
            VimAny::Value(value) => Err(de::Error::custom(format!(
                "expected object not wrapped value: {:?}",
                value
            ))),
            VimAny::Unknown(value) => {
                // Deserialize into Animal and then cast to trait
                let obj: Animal = serde_json::from_value(value).map_err(de::Error::custom)?;
                Ok(Box::new(obj))
            }
        }
    }
}

/// Logic to cast VIM trait references into AnimalTrait.
impl<From: VimObjectTrait + ?Sized + 'static> CastFrom<From> for dyn AnimalTrait {
    fn from_ref<'a>(from: &'a From) -> Option<&'a Self> {
        let data_type = from.data_type();
        match data_type {
            StructType::Animal => Some(from.as_any_ref().downcast_ref::<Animal>()?),
            StructType::Dog => Some(from.as_any_ref().downcast_ref::<Dog>()?),
            StructType::Cat => Some(from.as_any_ref().downcast_ref::<Cat>()?),
            _ => None,
        }
    }

    fn from_box(from: Box<From>) -> Result<Box<Self>, Box<dyn any::Any + 'static>> {
        let data_type = from.data_type();
        match data_type {
            StructType::Animal => Ok(from.as_any_box().downcast::<Animal>()?),
            StructType::Dog => Ok(from.as_any_box().downcast::<Dog>()?),
            StructType::Cat => Ok(from.as_any_box().downcast::<Cat>()?),
            _ => Err(from.as_any_box()),
        }
    }
}

impl AnimalTrait for Animal {
    fn name(&self) -> &str {
        &self.name
    }
}

impl AnimalTrait for Dog {
    fn name(&self) -> &str {
        &self.name
    }
}

impl AnimalTrait for Cat {
    fn name(&self) -> &str {
        &self.name
    }
}

pub trait PlantTrait: DataObjectTrait {
    fn color(&self) -> &str;
}

impl serde::Serialize for dyn PlantTrait {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        dyn_serialize::dyn_serialize(self.as_vim_object_ref(), serializer)
    }
}

impl<'de> de::Deserialize<'de> for Box<dyn PlantTrait> {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(PlantVisitor)
    }
}

struct PlantVisitor;

impl<'de> de::Visitor<'de> for PlantVisitor {
    type Value = Box<dyn PlantTrait>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a valid PlantTrait JSON object with a _typeName field")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: de::MapAccess<'de>,
    {
        let deserializer = de::value::MapAccessDeserializer::new(&mut map);
        let any: VimAny = de::Deserialize::deserialize(deserializer)?;
        match any {
            VimAny::Object(obj) => Ok(CastFrom::from_box(obj)
                .map_err(|_| de::Error::custom("Internal error converting to trait type"))?),
            VimAny::Value(value) => Err(de::Error::custom(format!(
                "expected object not wrapped value: {:?}",
                value
            ))),
            VimAny::Unknown(value) => {
                // Deserialize into Plant and then cast to trait
                let obj: Plant = serde_json::from_value(value).map_err(de::Error::custom)?;
                Ok(Box::new(obj))
            }
        }
    }
}

/// Logic to cast VIM trait references into PlantTrait.
impl<From: VimObjectTrait + ?Sized + 'static> CastFrom<From> for dyn PlantTrait {
    fn from_ref<'a>(from: &'a From) -> Option<&'a Self> {
        let data_type = from.data_type();
        match data_type {
            StructType::Plant => Some(from.as_any_ref().downcast_ref::<Plant>()?),
            StructType::Tree => Some(from.as_any_ref().downcast_ref::<Tree>()?),
            _ => None,
        }
    }

    fn from_box(from: Box<From>) -> Result<Box<Self>, Box<dyn any::Any + 'static>> {
        let data_type = from.data_type();
        match data_type {
            StructType::Plant => Ok(from.as_any_box().downcast::<Plant>()?),
            StructType::Tree => Ok(from.as_any_box().downcast::<Tree>()?),
            _ => Err(from.as_any_box()),
        }
    }
}

impl PlantTrait for Plant {
    fn color(&self) -> &str {
        &self.color
    }
}

impl PlantTrait for Tree {
    fn color(&self) -> &str {
        &self.color
    }
}
