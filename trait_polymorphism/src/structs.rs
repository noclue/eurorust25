use crate::traits::{Animal, Mammal, Carnivore, Herbivore};
use serde::{Deserialize, Serialize};

/// Lion - a carnivorous mammal
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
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
#[serde(tag = "type")]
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
#[serde(tag = "type")]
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::Animal;
    use serde_json;

    #[test]
    fn test_struct_serialization_includes_type_field() {
        println!("\n=== STRUCT SERIALIZATION WITH TYPE FIELD ===");
        
        let lion = Lion {
            name: "Simba".to_string(),
            habitat: "African Savanna".to_string(),
            gestation_period: 110,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            friend: None,
        };
        
        let elephant = Elephant {
            name: "Dumbo".to_string(),
            habitat: "African Grassland".to_string(),
            gestation_period: 645,
            daily_food_intake: 150.0,
            trunk_length: 150.0,
            tusk_length: 80.0,
            weight: 6000.0,
            friend: None,
        };
        
        let dog = Dog {
            name: "Rex".to_string(),
            habitat: "Human homes".to_string(),
            gestation_period: 63,
            pack_size: 1,
            breed: "Golden Retriever".to_string(),
            is_domestic: true,
            friend: None,
        };
        
        // Serialize concrete structs directly - should NOW have "type" field
        let lion_json = serde_json::to_string_pretty(&lion).unwrap();
        let elephant_json = serde_json::to_string_pretty(&elephant).unwrap();
        let dog_json = serde_json::to_string_pretty(&dog).unwrap();
        
        println!("Direct Lion serialization:\n{}\n", lion_json);
        println!("Direct Elephant serialization:\n{}\n", elephant_json);
        println!("Direct Dog serialization:\n{}\n", dog_json);
        
        // Verify all structs have "type" field when serialized directly
        assert!(lion_json.contains("\"type\": \"Lion\""), "Lion should have type field");
        assert!(elephant_json.contains("\"type\": \"Elephant\""), "Elephant should have type field");
        assert!(dog_json.contains("\"type\": \"Dog\""), "Dog should have type field");
        
        // Also test through trait objects to ensure consistency
        let animals: Vec<Box<dyn Animal>> = vec![
            Box::new(lion),
            Box::new(elephant),
            Box::new(dog),
        ];
        
        println!("Trait object serialization:");
        for animal in &animals {
            let trait_json = serde_json::to_string_pretty(animal.as_ref()).unwrap();
            println!("{}:\n{}\n", animal.get_type_name(), trait_json);
            
            // Verify trait object serialization also has type field
            assert!(trait_json.contains("\"type\""), "Trait object should have type field");
        }
        
        println!("✅ All serializations include type field successfully!");
    }
    
    #[test]
    fn test_struct_deserialization_with_type_field() {
        println!("\n=== STRUCT DESERIALIZATION WITH TYPE FIELD ===");
        
        // JSON with explicit type field
        let lion_json = r#"{
            "type": "Lion",
            "name": "Mufasa",
            "habitat": "Pride Rock",
            "gestation_period": 110,
            "pack_size": 8,
            "mane_length": 18.0,
            "roar_volume": 130,
            "friend": null
        }"#;
        
        // Deserialize should work
        let lion: Lion = serde_json::from_str(lion_json).unwrap();
        println!("Deserialized Lion: {} from {}", lion.name, lion.habitat);
        
        assert_eq!(lion.name, "Mufasa");
        assert_eq!(lion.habitat, "Pride Rock");
        assert_eq!(lion.pack_size, 8);
        
        println!("✅ Deserialization with type field works correctly!");
    }
}
