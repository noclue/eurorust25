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
    pub struct_type: StructType,
    pub name: String,
}

impl Animal {
    /// Create a new generic animal
    pub fn new(name: String) -> Box<Self> {
        Box::new(Animal {
            struct_type: StructType::Animal,
            name,
        })
    }

    /// Get the name of the animal
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Check if this animal is a mammal
    pub fn is_mammal(&self) -> bool {
        self.struct_type.child_of(StructType::Mammal)
    }

    /// Get the mammal if this is a mammal (safe downcast)
    pub fn as_mammal(&self) -> Option<&Mammal> {
        if self.is_mammal() {
            unsafe { Some(&*(self as *const Animal as *const Mammal)) }
        } else {
            None
        }
    }
}

/// Level 2: Class - Mammal (2 properties)
#[repr(C, align(8))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mammal {
    pub struct_type: StructType,
    pub name: String,
    pub habitat: Habitat,
}

impl Mammal {
    /// Create a new generic mammal
    pub fn new(name: String, habitat: Habitat) -> Box<Self> {
        Box::new(Mammal {
            struct_type: StructType::Mammal,
            name,
            habitat,
        })
    }

    /// Get the name of the mammal
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the habitat of the mammal
    pub fn habitat(&self) -> &Habitat {
        &self.habitat
    }

    /// Check if this mammal is a carnivore
    pub fn is_carnivore(&self) -> bool {
        self.struct_type.child_of(StructType::Carnivore)
    }

    /// Check if this mammal is a herbivore
    pub fn is_herbivore(&self) -> bool {
        self.struct_type.child_of(StructType::Herbivore)
    }

    /// Get the carnivore if this is a carnivore (safe downcast)
    pub fn as_carnivore(&self) -> Option<&Carnivore> {
        if self.is_carnivore() {
            unsafe { Some(&*(self as *const Mammal as *const Carnivore)) }
        } else {
            None
        }
    }

    /// Get the herbivore if this is a herbivore (safe downcast)
    pub fn as_herbivore(&self) -> Option<&Herbivore> {
        if self.is_herbivore() {
            unsafe { Some(&*(self as *const Mammal as *const Herbivore)) }
        } else {
            None
        }
    }

    /// Mammal-specific behavior: regulate body temperature
    pub fn regulate_temperature(&self) -> String {
        format!("{} is regulating body temperature as a warm-blooded mammal", self.name())
    }
}

/// Level 3: Order - Carnivore (3 properties)
#[repr(C, align(8))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Carnivore {
    pub struct_type: StructType,
    pub name: String,
    pub habitat: Habitat,
    pub pack_size: u32,
}

impl Carnivore {
    /// Create a new generic carnivore
    pub fn new(name: String, habitat: Habitat, pack_size: u32) -> Box<Self> {
        Box::new(Carnivore {
            struct_type: StructType::Carnivore,
            name,
            habitat,
            pack_size,
        })
    }

    /// Get the name of the carnivore
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the habitat of the carnivore
    pub fn habitat(&self) -> &Habitat {
        &self.habitat
    }

    /// Get the pack size of the carnivore
    pub fn pack_size(&self) -> u32 {
        self.pack_size
    }

    /// Check if this carnivore is a lion
    pub fn is_lion(&self) -> bool {
        self.struct_type == StructType::Lion
    }

    /// Get the lion if this is a lion (safe downcast)
    pub fn as_lion(&self) -> Option<&Lion> {
        if self.is_lion() {
            unsafe { Some(&*(self as *const Carnivore as *const Lion)) }
        } else {
            None
        }
    }

    /// Carnivore-specific behavior: hunt
    pub fn hunt(&self) -> String {
        format!("{} is hunting with a pack of {}", self.name(), self.pack_size())
    }
}

/// Level 3: Order - Herbivore (3 properties)
#[repr(C, align(8))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Herbivore {
    pub struct_type: StructType,
    pub name: String,
    pub habitat: Habitat,
    pub grazing_hours: u32,
}

impl Herbivore {
    /// Create a new generic herbivore
    pub fn new(name: String, habitat: Habitat, grazing_hours: u32) -> Box<Self> {
        Box::new(Herbivore {
            struct_type: StructType::Herbivore,
            name,
            habitat,
            grazing_hours,
        })
    }

    /// Get the name of the herbivore
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the habitat of the herbivore
    pub fn habitat(&self) -> &Habitat {
        &self.habitat
    }

    /// Get the grazing hours of the herbivore
    pub fn grazing_hours(&self) -> u32 {
        self.grazing_hours
    }

    /// Herbivore-specific behavior: graze
    pub fn graze(&self) -> String {
        format!("{} is grazing for {} hours per day", self.name(), self.grazing_hours())
    }
}

/// Level 4: Species - Lion (5 properties)
#[repr(C, align(8))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lion {
    pub struct_type: StructType,
    pub name: String,
    pub habitat: Habitat,
    pub pack_size: u32,
    pub mane_length: f32,
    pub roar_volume: u32,
}

impl Lion {
    /// Create a new lion
    pub fn new(name: String, habitat: Habitat, pack_size: u32, mane_length: f32, roar_volume: u32) -> Box<Self> {
        Box::new(Lion {
            struct_type: StructType::Lion,
            name,
            habitat,
            pack_size,
            mane_length,
            roar_volume,
        })
    }

    /// Get the name of the lion
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the habitat of the lion
    pub fn habitat(&self) -> &Habitat {
        &self.habitat
    }

    /// Get the pack size of the lion
    pub fn pack_size(&self) -> u32 {
        self.pack_size
    }

    /// Lion-specific behavior: roar
    pub fn roar(&self) -> String {
        format!("{} roars with volume {} dB!", self.name, self.roar_volume)
    }

    /// Lion-specific behavior: display mane
    pub fn display_mane(&self) -> String {
        format!("{} displays a magnificent mane of {} cm", self.name, self.mane_length)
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
    fn struct_type(&self) -> StructType;
    fn parent_of(other: StructType) -> bool where Self: Sized;
}

impl VimAny for Animal {
    fn struct_type(&self) -> StructType {
        self.struct_type
    }
    fn parent_of(other: StructType) -> bool where Self: Sized {
        other.child_of(StructType::Animal)
    }
}

impl VimAny for Mammal {
    fn struct_type(&self) -> StructType {
        self.struct_type
    }
    fn parent_of(other: StructType) -> bool where Self: Sized {
        other.child_of(StructType::Mammal)
    }
}

impl VimAny for Carnivore {
    fn struct_type(&self) -> StructType {
        self.struct_type
    }
    fn parent_of(other: StructType) -> bool where Self: Sized {
        other.child_of(StructType::Carnivore)
    }
}

impl VimAny for Herbivore {
    fn struct_type(&self) -> StructType {
        self.struct_type
    }
    fn parent_of(other: StructType) -> bool where Self: Sized {
        other.child_of(StructType::Herbivore)
    }
}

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
        let animal = Animal::new("Fish".to_string());
        assert_eq!(animal.struct_type, StructType::Animal);
        assert_eq!(animal.name(), "Fish");
    }

    #[test]
    fn test_mammal_creation() {
        let mammal = Mammal::new("Bat".to_string(), Habitat::Forest);
        assert_eq!(mammal.struct_type, StructType::Mammal);
        assert_eq!(mammal.name(), "Bat");
        assert_eq!(mammal.habitat(), &Habitat::Forest);
    }

    #[test]
    fn test_carnivore_creation() {
        let carnivore = Carnivore::new("Wolf".to_string(), Habitat::Forest, 8);
        assert_eq!(carnivore.struct_type, StructType::Carnivore);
        assert_eq!(carnivore.name(), "Wolf");
        assert_eq!(carnivore.habitat(), &Habitat::Forest);
        assert_eq!(carnivore.pack_size(), 8);
    }

    #[test]
    fn test_herbivore_creation() {
        let herbivore = Herbivore::new("Deer".to_string(), Habitat::Forest, 12);
        assert_eq!(herbivore.struct_type, StructType::Herbivore);
        assert_eq!(herbivore.name(), "Deer");
        assert_eq!(herbivore.habitat(), &Habitat::Forest);
        assert_eq!(herbivore.grazing_hours(), 12);
    }

    #[test]
    fn test_lion_creation() {
        let lion = Lion::new("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110);
        assert_eq!(lion.struct_type, StructType::Lion);
        assert_eq!(lion.name(), "Simba");
        assert_eq!(lion.habitat(), &Habitat::Grassland);
        assert_eq!(lion.pack_size(), 5);
        assert_eq!(lion.mane_length, 12.5);
        assert_eq!(lion.roar_volume, 110);
    }

    #[test]
    fn test_lion_specific_behavior() {
        let lion = Lion::new("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110);
        assert_eq!(lion.roar(), "Simba roars with volume 110 dB!");
        assert_eq!(lion.display_mane(), "Simba displays a magnificent mane of 12.5 cm");
    }

    #[test]
    fn test_mammal_behavior() {
        let mammal = Mammal::new("Bat".to_string(), Habitat::Forest);
        assert_eq!(mammal.regulate_temperature(), "Bat is regulating body temperature as a warm-blooded mammal");
    }

    #[test]
    fn test_carnivore_behavior() {
        let carnivore = Carnivore::new("Wolf".to_string(), Habitat::Forest, 8);
        assert_eq!(carnivore.hunt(), "Wolf is hunting with a pack of 8");
    }

    #[test]
    fn test_herbivore_behavior() {
        let herbivore = Herbivore::new("Deer".to_string(), Habitat::Forest, 12);
        assert_eq!(herbivore.graze(), "Deer is grazing for 12 hours per day");
    }

    #[test]
    fn test_safe_downcasting() {
        let lion = Lion::new("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110);

        // Test animal -> mammal
        let animal: &dyn VimAny = &*lion;
        assert!(animal.struct_type().child_of(StructType::Animal));

        let mammal = cast_ref::<Mammal>(animal);
        assert!(mammal.is_some());
        assert_eq!(mammal.unwrap().name(), "Simba");

        // Test mammal -> carnivore
        let mammal_obj: &dyn VimAny = mammal.unwrap();
        let carnivore = cast_ref::<Carnivore>(mammal_obj);
        assert!(carnivore.is_some());
        assert_eq!(carnivore.unwrap().name(), "Simba");

        // Test carnivore -> lion
        let carnivore_obj: &dyn VimAny = carnivore.unwrap();
        let lion_casted = cast_ref::<Lion>(carnivore_obj);
        assert!(lion_casted.is_some());
        assert_eq!(lion_casted.unwrap().name(), "Simba");
    }

    #[test]
    fn test_invalid_downcasting() {
        let mammal = Mammal::new("Bat".to_string(), Habitat::Forest);
        let animal: &dyn VimAny = &*mammal;

        // Try to cast mammal to lion (should fail)
        let lion = cast_ref::<Lion>(animal);
        assert!(lion.is_none());
    }

    #[test]
    fn test_serialization() {
        let lion = Lion::new("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110);
        let json = serde_json::to_string(&*lion).unwrap();
        println!("🦁 Serialized Lion: {}", json);

        let deserialized: Lion = serde_json::from_str(&json).unwrap();
        assert_eq!(*lion, deserialized);
    }
}
