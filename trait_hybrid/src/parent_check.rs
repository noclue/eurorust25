use crate::struct_type::StructType;
use crate::traits::*;
use crate::vim_object_trait::VimObjectTrait;

/// A trait to check if a type is assignable from another type
pub trait ParentCheck {
    /// Check if the current type is assignable from an instance of another type.
    /// This is used to check if a trait can be cast from another trait. For example,
    /// if a `PlantTrait` reference can be assigned a `Cat` instance living behind
    /// `Animal` reference.
    ///
    /// Example: `<dyn PlantTrait>::assignable_from(&cat)`
    ///
    fn assignable_from(other: &dyn VimObjectTrait) -> bool;
}

impl ParentCheck for dyn DataObjectTrait {
    fn assignable_from(other: &dyn VimObjectTrait) -> bool {
        other.data_type() >= StructType::DataObject && other.data_type() <= StructType::Tree
    }
}

impl ParentCheck for dyn AnimalTrait {
    fn assignable_from(other: &dyn VimObjectTrait) -> bool {
        other.data_type() >= StructType::Animal && other.data_type() <= StructType::Cat
    }
}

impl ParentCheck for dyn PlantTrait {
    fn assignable_from(other: &dyn VimObjectTrait) -> bool {
        other.data_type() >= StructType::Plant && other.data_type() <= StructType::Tree
    }
}
