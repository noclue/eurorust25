use serde::{Deserialize, Serialize};

/// A placeholder enum for any type - enums, structs and collections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Any {
    Struct(Animal),
    Box(BoxTypes)
}

/// A placeholder enum for various boxed types. These are serialized as a
/// single value with a discriminator.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag="type", content="value")]
pub enum BoxTypes {
    String(String),
    ArrayOfString(Vec<String>),
    Integer(i32),
    ArrayOfInteger(Vec<i32>),
    Float(f64),
    ArrayOfFloat(Vec<f64>),
    Boolean(bool),
    ArrayOfBoolean(Vec<bool>),
    Habitat(Habitat),
    ArrayOfHabitat(Vec<Habitat>),
    ArrayOfAnimal(Vec<Animal>),
    ArrayOfMammal(Vec<Mammal>),
    ArrayOfCarnivore(Vec<Carnivore>),
    ArrayOfHerbivore(Vec<Herbivore>),
    ArrayOfLion(Vec<Lion>),
    ArrayOfAny(Vec<Any>),
}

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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Animal {
    /// Level 2: Class
    Mammal(Mammal),
    /// Level 1: Generic animals (no further classification)
    Generic (AnimalStruct),
}

/// A struct to represent generic animals
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag="type", rename = "Animal")]
pub struct AnimalStruct {
    pub name: String,
}


/// Level 2: Class (2 properties)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Mammal {
    /// Level 3: Order
    Carnivore(Carnivore),
    /// Level 3: Order
    Herbivore(Herbivore),
    /// Level 2: Generic mammals (no further classification)
    Generic (MammalStruct),
}

/// A struct to represent generic mammals
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag="type", rename = "Mammal")]
pub struct MammalStruct {
    pub name: String,
    pub habitat: Habitat,
}

/// Level 3: Order - Carnivore (3 properties)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Carnivore {
    /// Level 4: Species
    Lion(Lion),
    /// Level 3: Generic carnivores (no further classification)
    Generic (CarnivoreStruct),
}

/// A struct to represent generic carnivores
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag="type", rename = "Carnivore")]
pub struct CarnivoreStruct {
    pub name: String,
    pub habitat: Habitat,
    pub pack_size: u32,
} 

/// Level 3: Order - Herbivore (3 properties)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Herbivore {
    /// Level 3: Generic herbivores (no further classification)
    Generic (HerbivoreStruct),
}

/// A struct to represent generic herbivores
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag="type", rename = "Herbivore")]
pub struct HerbivoreStruct {
    pub name: String,
    pub habitat: Habitat,
    pub grazing_hours: u32,
}

/// Level 4: Species - Lion (5 properties)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag="type")]
pub struct Lion {
    pub name: String,
    pub habitat: Habitat,
    pub pack_size: u32,
    pub mane_length: f32,
    pub roar_volume: u32,
}

// Implementation for Animal (Root level)
impl Animal {
    /// Get the name of any animal variant
    pub fn name(&self) -> &str {
        match self {
            Animal::Generic(animal) => &animal.name,
            Animal::Mammal(mammal) => mammal.name(),
        }
    }
    
    /// Get habitat if the animal has one
    pub fn habitat(&self) -> Option<&Habitat> {
        match self {
            Animal::Generic(_) => None,
            Animal::Mammal(mammal) => mammal.habitat(),
        }
    }
    
    /// Check if this animal is a mammal
    pub fn is_mammal(&self) -> bool {
        matches!(self, Animal::Mammal(_))
    }
    
    /// Get the mammal if this is a mammal
    pub fn as_mammal(&self) -> Option<&Mammal> {
        match self {
            Animal::Mammal(mammal) => Some(mammal),
            _ => None,
        }
    }
    
    /// Get the mammal mutably if this is a mammal
    pub fn as_mammal_mut(&mut self) -> Option<&mut Mammal> {
        match self {
            Animal::Mammal(mammal) => Some(mammal),
            _ => None,
        }
    }
}

// Implementation for Mammal (Class level)
impl Mammal {
    /// Get the name of any mammal variant
    pub fn name(&self) -> &str {
        match self {
            Mammal::Generic(mammal) => &mammal.name,
            Mammal::Carnivore(carnivore) => carnivore.name(),
            Mammal::Herbivore(herbivore) => herbivore.name(),
        }
    }
    
    /// Get habitat of any mammal variant
    pub fn habitat(&self) -> Option<&Habitat> {
        match self {
            Mammal::Generic(mammal) => Some(&mammal.habitat),
            Mammal::Carnivore(carnivore) => carnivore.habitat(),
            Mammal::Herbivore(herbivore) => herbivore.habitat(),
        }
    }
    
    /// Check if this mammal is a carnivore
    pub fn is_carnivore(&self) -> bool {
        matches!(self, Mammal::Carnivore(_))
    }
    
    /// Check if this mammal is a herbivore
    pub fn is_herbivore(&self) -> bool {
        matches!(self, Mammal::Herbivore(_))
    }
    
    /// Get the carnivore if this is a carnivore
    pub fn as_carnivore(&self) -> Option<&Carnivore> {
        match self {
            Mammal::Carnivore(carnivore) => Some(carnivore),
            _ => None,
        }
    }
    
    /// Get the herbivore if this is a herbivore
    pub fn as_herbivore(&self) -> Option<&Herbivore> {
        match self {
            Mammal::Herbivore(herbivore) => Some(herbivore),
            _ => None,
        }
    }
    
    /// Mammal-specific behavior: regulate body temperature
    pub fn regulate_temperature(&self) -> String {
        format!("{} is regulating body temperature as a warm-blooded mammal", self.name())
    }
    
    /// Mammal-specific behavior: produce milk
    pub fn produce_milk(&self) -> String {
        format!("{} is producing milk for offspring", self.name())
    }
}

// Implementation for Carnivore (Order level)
impl Carnivore {
    /// Get the name of any carnivore variant
    pub fn name(&self) -> &str {
        match self {
            Carnivore::Generic(carnivore) => &carnivore.name,
            Carnivore::Lion(lion) => &lion.name,
        }
    }
    
    /// Get habitat of any carnivore variant
    pub fn habitat(&self) -> Option<&Habitat> {
        match self {
            Carnivore::Generic(carnivore) => Some(&carnivore.habitat),
            Carnivore::Lion(lion) => Some(&lion.habitat),
        }
    }
    
    /// Get pack size of any carnivore variant
    pub fn pack_size(&self) -> u32 {
        match self {
            Carnivore::Generic(carnivore) => carnivore.pack_size,
            Carnivore::Lion(lion) => lion.pack_size,
        }
    }
    
    /// Check if this carnivore is a lion
    pub fn is_lion(&self) -> bool {
        matches!(self, Carnivore::Lion(_))
    }
    
    /// Get the lion if this is a lion
    pub fn as_lion(&self) -> Option<&Lion> {
        match self {
            Carnivore::Lion(lion) => Some(lion),
            _ => None,
        }
    }
    
    /// Carnivore-specific behavior: hunt
    pub fn hunt(&self) -> String {
        format!("{} is hunting with a pack of {}", self.name(), self.pack_size())
    }
}

// Implementation for Herbivore (Order level)
impl Herbivore {
    /// Get the name of any herbivore variant
    pub fn name(&self) -> &str {
        match self {
            Herbivore::Generic(herbivore) => &herbivore.name,
        }
    }
    
    /// Get habitat of any herbivore variant
    pub fn habitat(&self) -> Option<&Habitat> {
        match self {
            Herbivore::Generic(herbivore) => Some(&herbivore.habitat),
        }
    }
    
    /// Get grazing hours of any herbivore variant
    pub fn grazing_hours(&self) -> u32 {
        match self {
            Herbivore::Generic(herbivore) => herbivore.grazing_hours,
        }
    }
    
    /// Herbivore-specific behavior: graze
    pub fn graze(&self) -> String {
        format!("{} is grazing for {} hours per day", self.name(), self.grazing_hours())
    }
}

// Implementation for Lion (Species level)
impl Lion {
    /// Lion-specific behavior: roar
    pub fn roar(&self) -> String {
        format!("{} roars with volume {} dB!", self.name, self.roar_volume)
    }
    
    /// Lion-specific behavior: display mane
    pub fn display_mane(&self) -> String {
        format!("{} displays a magnificent mane of {} cm", self.name, self.mane_length)
    }
}

/// Helper functions for creating animals
impl Animal {
    pub fn new_generic(name: String) -> Self {
        Animal::Generic(AnimalStruct { name })
   }
    
    pub fn new_mammal(name: String, habitat: Habitat) -> Self {
        Animal::Mammal(Mammal::Generic(MammalStruct { name, habitat }))
    }
    
    pub fn new_carnivore(name: String, habitat: Habitat, pack_size: u32) -> Self {
        Animal::Mammal(Mammal::Carnivore(Carnivore::Generic(CarnivoreStruct { name, habitat, pack_size })))
    }
    
    pub fn new_herbivore(name: String, habitat: Habitat, grazing_hours: u32) -> Self {
        Animal::Mammal(Mammal::Herbivore(Herbivore::Generic( HerbivoreStruct { name, habitat, grazing_hours })))
    }
    
    pub fn new_lion(name: String, habitat: Habitat, pack_size: u32, mane_length: f32, roar_volume: u32) -> Self {
        Animal::Mammal(Mammal::Carnivore(Carnivore::Lion(Lion {
            name,
            habitat,
            pack_size,
            mane_length,
            roar_volume,
        })))
    }
}
