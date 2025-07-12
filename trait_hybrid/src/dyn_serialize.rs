use crate::struct_type::StructType;
use crate::structs::*;
use crate::vim_object_trait::VimObjectTrait;
use serde::Serialize;

/// Serialize a polymorphic VimObjectTrait into serde::Serializer
///
/// Dispatches serialization to the specific data type using the StructType enum. Dispatch is with
/// O(1) complexity.
pub fn dyn_serialize<S>(p: &dyn VimObjectTrait, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let data_type = p.data_type();
    match data_type {
        StructType::DataObject => DataObject::serialize(
            p.as_any_ref().downcast_ref::<DataObject>().unwrap(),
            serializer,
        ),
        StructType::Animal => {
            Animal::serialize(p.as_any_ref().downcast_ref::<Animal>().unwrap(), serializer)
        }
        StructType::Dog => {
            Dog::serialize(p.as_any_ref().downcast_ref::<Dog>().unwrap(), serializer)
        }
        StructType::Cat => {
            Cat::serialize(p.as_any_ref().downcast_ref::<Cat>().unwrap(), serializer)
        }
        StructType::Plant => {
            Plant::serialize(p.as_any_ref().downcast_ref::<Plant>().unwrap(), serializer)
        }
        StructType::Tree => {
            Tree::serialize(p.as_any_ref().downcast_ref::<Tree>().unwrap(), serializer)
        }
        _ => Err(serde::ser::Error::custom("Unknown VIM data type")),
    }
}
