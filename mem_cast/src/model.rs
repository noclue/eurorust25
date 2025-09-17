
use serde::{Deserialize, Serialize};


/// Represents different habitats where animals can live
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Habitat {
    Forest,
    Desert,
    Ocean,
    Grassland,
    Mountains,
    Arctic,
}

/// Level 1: Root Animal (1 property)
/// In mem_cast approach, we use structs with type information
#[repr(C, align(8))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Animal {
    #[deprecated(note = "Use Default trait and curly brace initialization instead")]
    pub struct_type: StructType,

    pub name: String,
}

#[allow(deprecated)]
impl Default for Animal {
    fn default() -> Self {
        Animal {
            struct_type: StructType::Animal,
            name: String::new(),
        }
    }
}

/// Level 2: Class - Mammal (2 properties)
#[repr(C, align(8))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mammal {
    #[deprecated(note = "Use Default trait and curly brace initialization instead")]
    pub struct_type: StructType,

    pub name: String,

    pub habitat: Habitat,
}

#[allow(deprecated)]
impl Default for Mammal {
    fn default() -> Self {
        Mammal {
            struct_type: StructType::Mammal,
            name: String::new(),
            habitat: Habitat::Forest,
        }
    }
}

/// Level 3: Order - Carnivore (3 properties)
#[repr(C, align(8))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Carnivore {
    #[deprecated(note = "Use Default trait and curly brace initialization instead")]
    pub struct_type: StructType,

    pub name: String,

    pub habitat: Habitat,

    pub pack_size: u32,
}

#[allow(deprecated)]
impl Default for Carnivore {
    fn default() -> Self {
        Carnivore {
            struct_type: StructType::Carnivore,
            name: String::new(),
            habitat: Habitat::Forest,
            pack_size: 1,
        }
    }
}

/// Level 3: Order - Herbivore (3 properties)
#[repr(C, align(8))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Herbivore {
    #[allow(deprecated)]
    #[deprecated(note = "Use Default trait and curly brace initialization instead")]
    pub struct_type: StructType,

    pub name: String,

    pub habitat: Habitat,

    pub grazing_hours: u32,
}

#[allow(deprecated)]
impl Default for Herbivore {
    fn default() -> Self {
        Herbivore {
            struct_type: StructType::Herbivore,
            name: String::new(),
            habitat: Habitat::Grassland,
            grazing_hours: 8,
        }
    }
}

/// Level 4: Species - Lion (5 properties)
#[repr(C, align(8))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lion {
    #[allow(deprecated)]
    #[deprecated(note = "Use Default trait and curly brace initialization instead")]
    pub struct_type: StructType,

    pub name: String,

    pub habitat: Habitat,

    pub pack_size: u32,

    pub mane_length: f32,

    pub roar_volume: u32,
}

#[allow(deprecated)]
impl Default for Lion {
    fn default() -> Self {
        Lion {
            struct_type: StructType::Lion,
            name: String::new(),
            habitat: Habitat::Grassland,
            pack_size: 1,
            mane_length: 0.0,
            roar_volume: 0,
        }
    }
}

/// Type discriminator for struct hierarchy
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Serialize, Deserialize)]
pub enum StructType {
    Animal = 1,
    Mammal,
    Carnivore,
    Lion,
    Herbivore,
}

impl StructType {
    /// Check if self is a child of other in the hierarchy
    pub fn child_of(self, other: StructType) -> bool {
        if self < other {
            false // Not equals and not a child - false
        } else if other == self {
            true // Equals - true
        } else {
            match other {
                StructType::Animal => self <= StructType::Herbivore,
                StructType::Mammal => self == StructType::Carnivore || self == StructType::Herbivore || self == StructType::Lion,
                StructType::Carnivore => self == StructType::Lion,
                StructType::Herbivore => false,
                StructType::Lion => false,
            }
        }
    }
}

/// DomainObject trait for runtime type checking and casting
pub trait VimAny {
    /// Get the struct type of the object
    fn struct_type(&self) -> StructType;
    fn parent_of(other: StructType) -> bool where Self: Sized;
}

#[allow(deprecated)]
impl VimAny for Animal {
    fn struct_type(&self) -> StructType {
        self.struct_type
    }
    fn parent_of(other: StructType) -> bool where Self: Sized {
        other.child_of(StructType::Animal)
    }
}

#[allow(deprecated)]
impl VimAny for Mammal {
    fn struct_type(&self) -> StructType {
        self.struct_type
    }
    fn parent_of(other: StructType) -> bool where Self: Sized {
        other.child_of(StructType::Mammal)
    }
}


#[allow(deprecated)]
impl VimAny for Carnivore {
    fn struct_type(&self) -> StructType {
        self.struct_type
    }
    fn parent_of(other: StructType) -> bool where Self: Sized {
        other.child_of(StructType::Carnivore)
    }
}

#[allow(deprecated)]
impl VimAny for Herbivore {
    fn struct_type(&self) -> StructType {
        self.struct_type
    }
    fn parent_of(other: StructType) -> bool where Self: Sized {
        other.child_of(StructType::Herbivore)
    }
}


#[allow(deprecated)]
impl VimAny for Lion {
    fn struct_type(&self) -> StructType {
        self.struct_type
    }
    fn parent_of(other: StructType) -> bool where Self: Sized {
        other.child_of(StructType::Lion)
    }
}

/// Safe casting functions using memory casting
pub fn cast_ref<U: VimAny>(obj: &dyn VimAny) -> Option<&U> {
    if U::parent_of(obj.struct_type()) {
        let ptr = obj as *const dyn VimAny as *const U;
        unsafe { Some(&*ptr) }
    } else {
        None
    }
}

pub fn cast_mut<U: VimAny>(obj: &mut dyn VimAny) -> Option<&mut U> {
    if U::parent_of(obj.struct_type()) {
        let ptr = obj as *mut dyn VimAny as *mut U;
        unsafe { Some(&mut *ptr) }
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_struct_type_child_of() {
        assert!(StructType::Lion.child_of(StructType::Mammal));
        assert!(StructType::Carnivore.child_of(StructType::Mammal));
        assert!(StructType::Herbivore.child_of(StructType::Mammal));
        assert!(StructType::Mammal.child_of(StructType::Animal));
        assert!(!StructType::Mammal.child_of(StructType::Lion));
        assert!(!StructType::Carnivore.child_of(StructType::Herbivore));
    }

    #[test]
    fn test_animal_creation() {
        let animal = Animal {
            name: "Fish".to_string(),
            ..Default::default()
        };
        assert_eq!(animal.struct_type(), StructType::Animal);
        assert_eq!(animal.name, "Fish");
    }

    #[test]
    fn test_mammal_creation() {
        let mammal = Mammal {
            name: "Bat".to_string(),
            habitat: Habitat::Forest,
            ..Default::default()
        };
        assert_eq!(mammal.struct_type(), StructType::Mammal);
        assert_eq!(mammal.name, "Bat");
        assert_eq!(mammal.habitat, Habitat::Forest);
    }

    #[test]
    fn test_carnivore_creation() {
        let carnivore = Carnivore {
            name: "Wolf".to_string(),
            habitat: Habitat::Forest,
            pack_size: 8,
            ..Default::default()
        };
        assert_eq!(carnivore.struct_type(), StructType::Carnivore);
        assert_eq!(carnivore.name, "Wolf");
        assert_eq!(carnivore.habitat, Habitat::Forest);
        assert_eq!(carnivore.pack_size, 8);
    }

    #[test]
    fn test_herbivore_creation() {
        let herbivore = Herbivore {
            name: "Deer".to_string(),
            habitat: Habitat::Forest,
            grazing_hours: 12,
            ..Default::default()
        };
        assert_eq!(herbivore.struct_type(), StructType::Herbivore);
        assert_eq!(herbivore.name, "Deer");
        assert_eq!(herbivore.habitat, Habitat::Forest);
        assert_eq!(herbivore.grazing_hours, 12);
    }

    #[test]
    fn test_lion_creation() {
        let lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };
        assert_eq!(lion.struct_type(), StructType::Lion);
        assert_eq!(lion.name, "Simba");
        assert_eq!(lion.habitat, Habitat::Grassland);
        assert_eq!(lion.pack_size, 5);
        assert_eq!(lion.mane_length, 12.5);
        assert_eq!(lion.roar_volume, 110);
    }

    #[test]
    fn test_safe_downcasting() {
        let lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };

        // Test animal -> mammal
        let animal: &dyn VimAny = &lion;
        assert!(animal.struct_type().child_of(StructType::Animal));

        let mammal = cast_ref::<Mammal>(animal);
        assert!(mammal.is_some());
        assert_eq!(mammal.unwrap().name, "Simba");

        // Test mammal -> carnivore
        let mammal_obj: &dyn VimAny = mammal.unwrap();
        let carnivore = cast_ref::<Carnivore>(mammal_obj);
        assert!(carnivore.is_some());
        assert_eq!(carnivore.unwrap().name, "Simba");

        // Test carnivore -> lion
        let carnivore_obj: &dyn VimAny = carnivore.unwrap();
        let lion_casted = cast_ref::<Lion>(carnivore_obj);
        assert!(lion_casted.is_some());
        assert_eq!(lion_casted.unwrap().name, "Simba");
    }

    #[test]
    fn test_invalid_downcasting() {
        let mammal = Mammal {
            name: "Bat".to_string(),
            habitat: Habitat::Forest,
            ..Default::default()
        };
        let animal: &dyn VimAny = &mammal;

        // Try to cast mammal to lion (should fail)
        let lion = cast_ref::<Lion>(animal);
        assert!(lion.is_none());
    }

    #[test]
    fn test_serialization() {
        let lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };
        let json = serde_json::to_string(&lion).unwrap();
        println!("🦁 Serialized Lion: {}", json);

        let deserialized: Lion = serde_json::from_str(&json).unwrap();
        assert_eq!(lion, deserialized);
    }
}
