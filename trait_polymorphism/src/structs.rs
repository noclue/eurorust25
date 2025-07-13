use crate::traits::{Animal, Mammal, Carnivore, Herbivore};
use serde::{Deserialize, Serialize};

/// Lion - a carnivorous mammal
#[derive(Debug, Serialize, Deserialize)]
pub struct Lion {
    pub name: String,
    pub habitat: String,
    pub gestation_period: u32, // in days
    pub pack_size: u32,
    pub mane_length: f64, // in cm
    pub roar_volume: u32, // in decibels
    pub friend: Option<Box<dyn Animal>>, // Polymorphic field for demonstration
}



#[typetag::serde]
impl Animal for Lion {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn habitat(&self) -> &str {
        &self.habitat
    }
    
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    
    fn get_type_name(&self) -> &'static str {
        "Lion"
    }
}

#[typetag::serde]
impl Mammal for Lion {
    fn gestation_period(&self) -> u32 {
        self.gestation_period
    }
}

#[typetag::serde]
impl Carnivore for Lion {
    fn pack_size(&self) -> u32 {
        self.pack_size
    }
}

/// Elephant - a herbivorous mammal
#[derive(Debug, Serialize, Deserialize)]
pub struct Elephant {
    pub name: String,
    pub habitat: String,
    pub gestation_period: u32, // in days
    pub daily_food_intake: f64, // in kg
    pub trunk_length: f64, // in cm
    pub tusk_length: f64,  // in cm
    pub weight: f64,       // in kg
    pub friend: Option<Box<dyn Animal>>, // Polymorphic field for demonstration
}



#[typetag::serde]
impl Animal for Elephant {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn habitat(&self) -> &str {
        &self.habitat
    }
    
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    
    fn get_type_name(&self) -> &'static str {
        "Elephant"
    }
}

#[typetag::serde]
impl Mammal for Elephant {
    fn gestation_period(&self) -> u32 {
        self.gestation_period
    }
}

#[typetag::serde]
impl Herbivore for Elephant {
    fn daily_food_intake(&self) -> f64 {
        self.daily_food_intake
    }
}

/// Dog - a carnivorous mammal (domestic)
#[derive(Debug, Serialize, Deserialize)]
pub struct Dog {
    pub name: String,
    pub habitat: String,
    pub gestation_period: u32, // in days
    pub pack_size: u32,
    pub breed: String,
    pub is_domestic: bool,
    pub friend: Option<Box<dyn Animal>>, // Polymorphic field for demonstration
}



#[typetag::serde]
impl Animal for Dog {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn habitat(&self) -> &str {
        &self.habitat
    }
    
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    
    fn get_type_name(&self) -> &'static str {
        "Dog"
    }
}

#[typetag::serde]
impl Mammal for Dog {
    fn gestation_period(&self) -> u32 {
        self.gestation_period
    }
}

#[typetag::serde]
impl Carnivore for Dog {
    fn pack_size(&self) -> u32 {
        self.pack_size
    }
}
