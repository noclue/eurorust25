use crate::traits::{Animal, Mammal, Carnivore, Herbivore};
use serde::{Deserialize, Serialize};

/// Lion - a carnivorous mammal
#[derive(Debug, Serialize, Deserialize)]
pub struct Lion {
    pub name: String,
    pub habitat: String,
    pub pack_size: u32,
    pub mane_length: f64, // in cm
    pub roar_volume: u32, // in decibels
    pub friend: Option<Box<dyn Animal>>, // Polymorphic field for demonstration
}

impl Lion {
    pub fn new(name: String, habitat: String, pack_size: u32, mane_length: f64, roar_volume: u32) -> Self {
        Self {
            name,
            habitat,
            pack_size,
            mane_length,
            roar_volume,
            friend: None,
        }
    }
    
    pub fn with_friend(mut self, friend: Box<dyn Animal>) -> Self {
        self.friend = Some(friend);
        self
    }
}

#[typetag::serde]
impl Animal for Lion {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn make_sound(&self) -> String {
        format!("ROAR! ({}dB)", self.roar_volume)
    }
    
    fn habitat(&self) -> &str {
        &self.habitat
    }
    
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[typetag::serde]
impl Mammal for Lion {
    fn gestation_period(&self) -> u32 {
        110 // days
    }
    
    fn fur_color(&self) -> &str {
        "Golden"
    }
}

#[typetag::serde]
impl Carnivore for Lion {
    fn pack_size(&self) -> u32 {
        self.pack_size
    }
    
    fn hunt_strategy(&self) -> String {
        "Coordinated pride hunting".to_string()
    }
}

/// Elephant - a herbivorous mammal
#[derive(Debug, Serialize, Deserialize)]
pub struct Elephant {
    pub name: String,
    pub habitat: String,
    pub trunk_length: f64, // in cm
    pub tusk_length: f64,  // in cm
    pub weight: f64,       // in kg
    pub friend: Option<Box<dyn Animal>>, // Polymorphic field for demonstration
}

impl Elephant {
    pub fn new(name: String, habitat: String, trunk_length: f64, tusk_length: f64, weight: f64) -> Self {
        Self {
            name,
            habitat,
            trunk_length,
            tusk_length,
            weight,
            friend: None,
        }
    }
    
    pub fn with_friend(mut self, friend: Box<dyn Animal>) -> Self {
        self.friend = Some(friend);
        self
    }
}

#[typetag::serde]
impl Animal for Elephant {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn make_sound(&self) -> String {
        "Trumpet!".to_string()
    }
    
    fn habitat(&self) -> &str {
        &self.habitat
    }
    
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[typetag::serde]
impl Mammal for Elephant {
    fn gestation_period(&self) -> u32 {
        645 // days (22 months!)
    }
    
    fn fur_color(&self) -> &str {
        "Gray"
    }
}

#[typetag::serde]
impl Herbivore for Elephant {
    fn diet_type(&self) -> String {
        "Mixed feeder (grazer and browser)".to_string()
    }
    
    fn daily_food_intake(&self) -> f64 {
        150.0 // kg per day
    }
}

/// Dog - a carnivorous mammal (domestic)
#[derive(Debug, Serialize, Deserialize)]
pub struct Dog {
    pub name: String,
    pub habitat: String,
    pub breed: String,
    pub is_domestic: bool,
    pub friend: Option<Box<dyn Animal>>, // Polymorphic field for demonstration
}

impl Dog {
    pub fn new(name: String, breed: String) -> Self {
        Self {
            name,
            habitat: "Human homes".to_string(),
            breed,
            is_domestic: true,
            friend: None,
        }
    }
    
    pub fn with_friend(mut self, friend: Box<dyn Animal>) -> Self {
        self.friend = Some(friend);
        self
    }
}

#[typetag::serde]
impl Animal for Dog {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn make_sound(&self) -> String {
        "Woof!".to_string()
    }
    
    fn habitat(&self) -> &str {
        &self.habitat
    }
    
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[typetag::serde]
impl Mammal for Dog {
    fn gestation_period(&self) -> u32 {
        63 // days
    }
    
    fn fur_color(&self) -> &str {
        "Varies by breed"
    }
}

#[typetag::serde]
impl Carnivore for Dog {
    fn pack_size(&self) -> u32 {
        1 // domestic dogs typically don't hunt in packs
    }
    
    fn hunt_strategy(&self) -> String {
        if self.is_domestic {
            "Begging for treats".to_string()
        } else {
            "Scavenging and small prey hunting".to_string()
        }
    }
}
