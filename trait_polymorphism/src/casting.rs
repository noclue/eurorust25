use crate::traits::{Animal, Mammal, Carnivore, Herbivore};

/// Utility functions for type checking and casting operations
/// These demonstrate the various ways to perform polymorphic casts in Rust

/// Check if an animal is a mammal
pub fn is_mammal(animal: &dyn Animal) -> bool {
    as_mammal(animal).is_some()
}

/// Check if an animal is a carnivore
pub fn is_carnivore(animal: &dyn Animal) -> bool {
    as_carnivore(animal).is_some()
}

/// Check if an animal is a herbivore
pub fn is_herbivore(animal: &dyn Animal) -> bool {
    as_herbivore(animal).is_some()
}

/// Cast an animal to a mammal trait object
pub fn as_mammal(animal: &dyn Animal) -> Option<&dyn Mammal> {
    if let Some(lion) = animal.as_any().downcast_ref::<crate::structs::Lion>() {
        Some(lion as &dyn Mammal)
    } else if let Some(elephant) = animal.as_any().downcast_ref::<crate::structs::Elephant>() {
        Some(elephant as &dyn Mammal)
    } else if let Some(dog) = animal.as_any().downcast_ref::<crate::structs::Dog>() {
        Some(dog as &dyn Mammal)
    } else {
        None
    }
}

/// Cast an animal to a carnivore trait object
pub fn as_carnivore(animal: &dyn Animal) -> Option<&dyn Carnivore> {
    if let Some(lion) = animal.as_any().downcast_ref::<crate::structs::Lion>() {
        Some(lion as &dyn Carnivore)
    } else if let Some(dog) = animal.as_any().downcast_ref::<crate::structs::Dog>() {
        Some(dog as &dyn Carnivore)
    } else {
        None
    }
}

/// Cast an animal to a herbivore trait object
pub fn as_herbivore(animal: &dyn Animal) -> Option<&dyn Herbivore> {
    if let Some(elephant) = animal.as_any().downcast_ref::<crate::structs::Elephant>() {
        Some(elephant as &dyn Herbivore)
    } else {
        None
    }
}

/// Downcast an animal to a specific Lion struct
pub fn downcast_to_lion(animal: &dyn Animal) -> Option<&crate::structs::Lion> {
    animal.as_any().downcast_ref::<crate::structs::Lion>()
}

/// Downcast an animal to a specific Elephant struct
pub fn downcast_to_elephant(animal: &dyn Animal) -> Option<&crate::structs::Elephant> {
    animal.as_any().downcast_ref::<crate::structs::Elephant>()
}

/// Downcast an animal to a specific Dog struct
pub fn downcast_to_dog(animal: &dyn Animal) -> Option<&crate::structs::Dog> {
    animal.as_any().downcast_ref::<crate::structs::Dog>()
}
