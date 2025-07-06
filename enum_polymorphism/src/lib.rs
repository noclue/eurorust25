pub mod model;

pub use model::*;

/// Demonstrates the 4 core polymorphism operations using Rust enums
pub mod polymorphism {
    use super::*;

    /// Operation 1: Upcasting (Implicit & infallible)
    /// In Rust tree enums, nested variants are automatically "upcasted" to their parent type
    pub fn demonstrate_upcasting() -> Vec<Animal> {
        vec![
            // All of these are Animal type - upcasting is automatic
            Animal::new_lion("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110),
            Animal::new_carnivore("Wolf".to_string(), Habitat::Forest, 8),
            Animal::new_herbivore("Deer".to_string(), Habitat::Forest, 12),
            Animal::new_mammal("Bat".to_string(), Habitat::Forest),
            Animal::new_generic("Fish".to_string()),
        ]
    }

    /// Operation 2: Runtime Type Identification
    /// Using pattern matching and type checking methods
    pub fn demonstrate_type_identification(animal: &Animal) -> String {
        match animal {
            Animal::Generic(animal) => format!("Generic animal: {}", animal.name),
            Animal::Mammal(mammal) => match mammal {
                Mammal::Generic(mammal_struct) => format!("Generic mammal: {}", mammal_struct.name),
                Mammal::Carnivore(carnivore) => match carnivore {
                    Carnivore::Generic(carnivore_struct) => format!("Generic carnivore: {}", carnivore_struct.name),
                    Carnivore::Lion(lion) => format!("Lion: {}", lion.name),
                },
                Mammal::Herbivore(herbivore) => match herbivore {
                    Herbivore::Generic(herbivore_struct) => format!("Generic herbivore: {}", herbivore_struct.name),
                },
            },
        }
    }

    /// Operation 3: Downcasting (Explicit with Runtime Check)
    /// Extract specific variant data safely
    pub fn demonstrate_downcasting(animal: &Animal) -> Option<String> {
        match animal {
            Animal::Mammal(mammal) => match mammal {
                Mammal::Carnivore(carnivore) => match carnivore {
                    Carnivore::Lion(lion) => Some(format!(
                        "Lion with mane length: {}, roar volume: {}", 
                        lion.mane_length, lion.roar_volume
                    )),
                    Carnivore::Generic(carnivore_struct) => Some(format!(
                        "Carnivore with pack size: {}", carnivore_struct.pack_size
                    )),
                },
                Mammal::Herbivore(herbivore) => match herbivore {
                    Herbivore::Generic(herbivore_struct) => Some(format!(
                        "Herbivore grazing {} hours", herbivore_struct.grazing_hours
                    )),
                },
                _ => None,
            },
            _ => None,
        }
    }

    /// Operation 4: Polymorphic Collections
    /// Process collections of different animal types uniformly
    pub fn demonstrate_polymorphic_collections(animals: Vec<Animal>) -> Vec<String> {
        animals.iter()
            .map(|animal| {
                let habitat_str = match animal.habitat() {
                    Some(h) => format!("{:?}", h),
                    None => "Unknown".to_string(),
                };
                format!("{} lives in {}", animal.name(), habitat_str)
            })
            .collect()
    }

    /// Demonstrate mammal-specific operations
    /// This shows how you can work with just mammals
    pub fn demonstrate_mammal_operations(animals: Vec<Animal>) -> Vec<String> {
        animals.iter()
            .filter_map(|animal| animal.as_mammal())
            .map(|mammal| mammal.regulate_temperature())
            .collect()
    }

    /// Demonstrate carnivore-specific operations
    pub fn demonstrate_carnivore_operations(animals: Vec<Animal>) -> Vec<String> {
        animals.iter()
            .filter_map(|animal| animal.as_mammal())
            .filter_map(|mammal| mammal.as_carnivore())
            .map(|carnivore| carnivore.hunt())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::polymorphism::*;

    #[test]
    fn test_upcasting() {
        let zoo = demonstrate_upcasting();
        
        // All animals are the same type - no casting needed
        assert_eq!(zoo.len(), 5);
        assert_eq!(zoo[0].name(), "Simba");
        assert_eq!(zoo[1].name(), "Wolf");
        assert_eq!(zoo[2].name(), "Deer");
        assert_eq!(zoo[3].name(), "Bat");
        assert_eq!(zoo[4].name(), "Fish");
    }

    #[test]
    fn test_runtime_type_identification() {
        let lion = Animal::new_lion("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110);
        let carnivore = Animal::new_carnivore("Wolf".to_string(), Habitat::Forest, 8);
        let herbivore = Animal::new_herbivore("Deer".to_string(), Habitat::Forest, 12);
        let mammal = Animal::new_mammal("Bat".to_string(), Habitat::Forest);
        let generic = Animal::new_generic("Fish".to_string());

        assert_eq!(demonstrate_type_identification(&lion), "Lion: Simba");
        assert_eq!(demonstrate_type_identification(&carnivore), "Generic carnivore: Wolf");
        assert_eq!(demonstrate_type_identification(&herbivore), "Generic herbivore: Deer");
        assert_eq!(demonstrate_type_identification(&mammal), "Generic mammal: Bat");
        assert_eq!(demonstrate_type_identification(&generic), "Generic animal: Fish");

        // Test hierarchy checks using methods
        assert!(lion.is_mammal());
        assert!(carnivore.is_mammal());
        assert!(herbivore.is_mammal());
        assert!(mammal.is_mammal());
        assert!(!generic.is_mammal());
        
        // Test specific type checking
        if let Some(mammal) = lion.as_mammal() {
            assert!(mammal.is_carnivore());
            assert!(!mammal.is_herbivore());
            if let Some(carnivore) = mammal.as_carnivore() {
                assert!(carnivore.is_lion());
            }
        }
    }

    #[test]
    fn test_downcasting() {
        let lion = Animal::new_lion("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110);
        let carnivore = Animal::new_carnivore("Wolf".to_string(), Habitat::Forest, 8);
        let herbivore = Animal::new_herbivore("Deer".to_string(), Habitat::Forest, 12);
        let mammal = Animal::new_mammal("Bat".to_string(), Habitat::Forest);

        // Test downcasting through pattern matching
        assert_eq!(
            demonstrate_downcasting(&lion),
            Some("Lion with mane length: 12.5, roar volume: 110".to_string())
        );
        assert_eq!(
            demonstrate_downcasting(&carnivore),
            Some("Carnivore with pack size: 8".to_string())
        );
        assert_eq!(
            demonstrate_downcasting(&herbivore),
            Some("Herbivore grazing 12 hours".to_string())
        );
        assert_eq!(demonstrate_downcasting(&mammal), None);

        // Test safe nested access
        if let Some(mammal) = lion.as_mammal() {
            if let Some(carnivore) = mammal.as_carnivore() {
                if let Some(lion) = carnivore.as_lion() {
                    assert_eq!(lion.mane_length, 12.5);
                    assert_eq!(lion.roar_volume, 110);
                }
            }
        }
    }

    #[test]
    fn test_polymorphic_collections() {
        let zoo = vec![
            Animal::new_lion("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110),
            Animal::new_carnivore("Wolf".to_string(), Habitat::Forest, 8),
            Animal::new_herbivore("Deer".to_string(), Habitat::Forest, 12),
            Animal::new_mammal("Bat".to_string(), Habitat::Forest),
            Animal::new_generic("Fish".to_string()),
        ];

        let descriptions = demonstrate_polymorphic_collections(zoo);
        
        assert_eq!(descriptions.len(), 5);
        assert_eq!(descriptions[0], "Simba lives in Grassland");
        assert_eq!(descriptions[1], "Wolf lives in Forest");
        assert_eq!(descriptions[2], "Deer lives in Forest");
        assert_eq!(descriptions[3], "Bat lives in Forest");
        assert_eq!(descriptions[4], "Fish lives in Unknown");
    }

    #[test]
    fn test_mammal_specific_operations() {
        let zoo = vec![
            Animal::new_lion("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110),
            Animal::new_carnivore("Wolf".to_string(), Habitat::Forest, 8),
            Animal::new_herbivore("Deer".to_string(), Habitat::Forest, 12),
            Animal::new_mammal("Bat".to_string(), Habitat::Forest),
            Animal::new_generic("Fish".to_string()), // This should be filtered out
        ];

        let mammal_behaviors = demonstrate_mammal_operations(zoo);
        
        // Only mammals should be processed (4 out of 5)
        assert_eq!(mammal_behaviors.len(), 4);
        assert!(mammal_behaviors[0].contains("Simba"));
        assert!(mammal_behaviors[0].contains("regulating body temperature"));
        assert!(mammal_behaviors[1].contains("Wolf"));
        assert!(mammal_behaviors[2].contains("Deer"));
        assert!(mammal_behaviors[3].contains("Bat"));
    }

    #[test]
    fn test_carnivore_specific_operations() {
        let zoo = vec![
            Animal::new_lion("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110),
            Animal::new_carnivore("Wolf".to_string(), Habitat::Forest, 8),
            Animal::new_herbivore("Deer".to_string(), Habitat::Forest, 12),
            Animal::new_mammal("Bat".to_string(), Habitat::Forest),
            Animal::new_generic("Fish".to_string()),
        ];

        let carnivore_behaviors = demonstrate_carnivore_operations(zoo);
        
        // Only carnivores should be processed (2 out of 5)
        assert_eq!(carnivore_behaviors.len(), 2);
        assert!(carnivore_behaviors[0].contains("Simba"));
        assert!(carnivore_behaviors[0].contains("hunting"));
        assert!(carnivore_behaviors[1].contains("Wolf"));
        assert!(carnivore_behaviors[1].contains("hunting"));
    }

    #[test]
    fn test_lion_specific_behavior() {
        let lion = Animal::new_lion("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110);
        
        if let Some(mammal) = lion.as_mammal() {
            if let Some(carnivore) = mammal.as_carnivore() {
                if let Some(lion) = carnivore.as_lion() {
                    let roar = lion.roar();
                    assert!(roar.contains("Simba"));
                    assert!(roar.contains("110"));
                    
                    let mane = lion.display_mane();
                    assert!(mane.contains("Simba"));
                    assert!(mane.contains("12.5"));
                }
            }
        }
    }

    #[test]
    fn test_serialization() {
        let lion = Animal::new_lion("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110);
        
        // Test serialization - should produce flat format with type discriminator
        let json = serde_json::to_string(&lion).unwrap();
        println!("🦁 Serialized Lion: {}", json);
        assert!(json.contains("\"type\":\"Lion\""));
        assert!(json.contains("\"name\":\"Simba\""));
        assert!(json.contains("\"habitat\":\"Grassland\""));
        assert!(json.contains("\"pack_size\":5"));
        assert!(json.contains("\"mane_length\":12.5"));
        assert!(json.contains("\"roar_volume\":110"));
        
        // Test deserialization
        let deserialized: Animal = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, lion);
    }

    #[test]
    fn test_all_types_serialization() {
        // Test all different animal types
        let animals = vec![
            Animal::new_generic("Fish".to_string()),
            Animal::new_mammal("Bat".to_string(), Habitat::Forest),
            Animal::new_herbivore("Deer".to_string(), Habitat::Forest, 12),
            Animal::new_carnivore("Wolf".to_string(), Habitat::Forest, 8),
            Animal::new_lion("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110),
        ];

        for animal in animals {
            let json = serde_json::to_string(&animal).unwrap();
            println!("🔍 Serialized {}: {}", animal.name(), json);
            
            // Test that it deserializes back to the same value
            let deserialized: Animal = serde_json::from_str(&json).unwrap();
            assert_eq!(deserialized, animal);
        }
    }
}
