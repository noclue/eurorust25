use std::fmt::Debug;
use std::any::Any;

/// Base trait for all animals - provides core animal data access
#[typetag::serde(tag = "type")]
pub trait Animal: Debug + Send + Sync + Any {
    fn name(&self) -> &str;
    fn habitat(&self) -> &str;
    
    /// VimAny pattern: allows downcasting through Any
    fn as_any(&self) -> &dyn Any;
    
    /// Get the type name of this animal
    fn get_type_name(&self) -> &'static str;
}

/// Trait for mammals - marker trait for mammal types
#[typetag::serde(tag = "type")]
pub trait Mammal: Animal {
    fn gestation_period(&self) -> u32;
}

/// Trait for carnivorous mammals - marker trait
#[typetag::serde(tag = "type")]
pub trait Carnivore: Mammal {
    fn pack_size(&self) -> u32;
}

/// Trait for herbivorous mammals - marker trait
#[typetag::serde(tag = "type")]
pub trait Herbivore: Mammal {
    fn daily_food_intake(&self) -> f64; // in kg
}
