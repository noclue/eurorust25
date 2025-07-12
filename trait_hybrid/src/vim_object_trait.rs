use crate::as_any::AsAny;
use crate::dyn_serialize;
use crate::struct_type::StructType;
use crate::structs::{Animal, Cat, DataObject, Dog, Plant, Tree};

/// Base trait of all VIM (Virtual Infrastructure Management) objects.
/// This trait is used to obtain the actual data type of object even
/// when used through a trait reference. The other use of this trait is
/// to upcast a trait reference to a VimObjectTrait reference needed by
/// common library functionality.
pub trait VimObjectTrait: AsAny + std::fmt::Debug + Send + Sync {
    fn as_vim_object_ref<'a>(self: &'a Self) -> &'a dyn VimObjectTrait;
    fn data_type(&self) -> StructType;
}

impl serde::Serialize for dyn VimObjectTrait {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        dyn_serialize::dyn_serialize(self, serializer)
    }
}

impl VimObjectTrait for DataObject {
    fn as_vim_object_ref<'a>(self: &'a Self) -> &'a dyn VimObjectTrait {
        self
    }

    fn data_type(&self) -> StructType {
        StructType::DataObject
    }
}

impl VimObjectTrait for Animal {
    fn as_vim_object_ref<'a>(self: &'a Self) -> &'a dyn VimObjectTrait {
        self
    }

    fn data_type(&self) -> StructType {
        StructType::Animal
    }
}

impl VimObjectTrait for Dog {
    fn as_vim_object_ref<'a>(self: &'a Self) -> &'a dyn VimObjectTrait {
        self
    }

    fn data_type(&self) -> StructType {
        StructType::Dog
    }
}

impl VimObjectTrait for Cat {
    fn as_vim_object_ref<'a>(self: &'a Self) -> &'a dyn VimObjectTrait {
        self
    }

    fn data_type(&self) -> StructType {
        StructType::Cat
    }
}

impl VimObjectTrait for Plant {
    fn as_vim_object_ref<'a>(self: &'a Self) -> &'a dyn VimObjectTrait {
        self
    }

    fn data_type(&self) -> StructType {
        StructType::Plant
    }
}

impl VimObjectTrait for Tree {
    fn as_vim_object_ref<'a>(self: &'a Self) -> &'a dyn VimObjectTrait {
        self
    }

    fn data_type(&self) -> StructType {
        StructType::Tree
    }
}
