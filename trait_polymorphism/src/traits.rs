use std::fmt::Debug;
use std::any::Any;

/// Base trait for all animals - provides core animal behaviors
#[typetag::serde(tag = "type")]
pub trait Animal: Debug + Send + Sync + Any {
    fn name(&self) -> &str;
    fn make_sound(&self) -> String;
    fn habitat(&self) -> &str;
    
    /// VimAny pattern: allows downcasting through Any
    fn as_any(&self) -> &dyn Any;
    
    /// Helper method for upcasting - returns self as Animal trait object
    fn as_animal(&self) -> &dyn Animal where Self: Sized {
        self
    }
}

/// Trait for mammals - extends Animal with mammal-specific behaviors
#[typetag::serde(tag = "type")]
pub trait Mammal: Animal {
    fn gestation_period(&self) -> u32; // in days
    fn fur_color(&self) -> &str;
    
    /// Helper method for upcasting - returns self as Mammal trait object
    fn as_mammal(&self) -> &dyn Mammal where Self: Sized {
        self
    }
}

/// Trait for carnivorous mammals
#[typetag::serde(tag = "type")]
pub trait Carnivore: Mammal {
    fn pack_size(&self) -> u32;
    fn hunt_strategy(&self) -> String;
    
    /// Helper method for upcasting - returns self as Carnivore trait object
    fn as_carnivore(&self) -> &dyn Carnivore where Self: Sized {
        self
    }
}

/// Trait for herbivorous mammals
#[typetag::serde(tag = "type")]
pub trait Herbivore: Mammal {
    fn diet_type(&self) -> String; // grazer, browser, etc.
    fn daily_food_intake(&self) -> f64; // in kg
    
    /// Helper method for upcasting - returns self as Herbivore trait object
    fn as_herbivore(&self) -> &dyn Herbivore where Self: Sized {
        self
    }
}
