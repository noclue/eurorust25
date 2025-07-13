pub mod traits;
pub mod structs;
pub mod operations;
pub mod casting;

pub use traits::{Animal, Mammal, Carnivore, Herbivore};
pub use structs::{Lion, Elephant, Dog};
pub use operations::*;
pub use casting::*;

/// Demonstration runner for all four core polymorphism operations
pub fn run_polymorphism_demo() {
    println!("Testing all 4 core polymorphism operations...\n");
    
    // 1. Upcasting
    let animals = demonstrate_upcasting();
    
    // 2. Runtime Type Identification
    demonstrate_type_identification(&animals);
    
    // 3. Downcasting
    demonstrate_downcasting(&animals);
    
    // 4. Polymorphic Collections
    demonstrate_polymorphic_operations(&animals);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    #[test]
    fn test_polymorphism_operations() {
        run_polymorphism_demo();
    }
    
    #[test]
    fn test_polymorphic_field_serialization() {
        println!("\n=== POLYMORPHIC FIELD SERIALIZATION ===");
        
        // Create a lion with an elephant friend
        let elephant_friend = Box::new(Elephant {
            name: "Jumbo".to_string(),
            habitat: "Zoo".to_string(),
            gestation_period: 645,
            daily_food_intake: 150.0,
            trunk_length: 140.0,
            tusk_length: 70.0,
            weight: 5500.0,
            friend: None,
        });
        
        let mut lion_with_friend = Lion {
            name: "Leo".to_string(),
            habitat: "Zoo".to_string(),
            gestation_period: 110,
            pack_size: 3,
            mane_length: 15.0,
            roar_volume: 105,
            friend: None,
        };
        lion_with_friend.friend = Some(elephant_friend);
        
        // Serialize to JSON
        let json = serde_json::to_string_pretty(&lion_with_friend)
            .expect("Failed to serialize lion");
        
        println!("Lion with elephant friend serialized:");
        println!("{}", json);
        
        // Deserialize back
        let deserialized: Lion = serde_json::from_str(&json)
            .expect("Failed to deserialize lion");
        
        println!("\nDeserialized lion:");
        println!("Name: {}", deserialized.name);
        if let Some(ref friend) = deserialized.friend {
            println!("Friend: {} from {}", friend.name(), friend.habitat());
        }
        
        // Verify the friend is still polymorphic
        assert!(deserialized.friend.is_some());
        let friend = deserialized.friend.as_ref().unwrap();
        assert_eq!(friend.name(), "Jumbo");
        assert_eq!(friend.habitat(), "Zoo");
    }
    
    #[test]
    fn test_cross_trait_casting() {
        println!("\n=== CROSS TRAIT CASTING ===");
        
        let lion = Lion {
            name: "Aslan".to_string(),
            habitat: "Narnia".to_string(),
            gestation_period: 110,
            pack_size: 7,
            mane_length: 18.0,
            roar_volume: 120,
            friend: None,
        };
        
        // Start with Animal reference
        let animal: &dyn Animal = &lion;
        println!("Animal: {}", animal.name());
        
        // Cast Animal -> Any -> Lion (which implements Mammal and Carnivore)
        if let Some(lion_ref) = animal.as_any().downcast_ref::<Lion>() {
            let mammal: &dyn Mammal = lion_ref;
            let carnivore: &dyn Carnivore = lion_ref;
            
            println!("As Mammal - Gestation: {} days", mammal.gestation_period());
            println!("As Carnivore - Pack size: {}", carnivore.pack_size());
        }
        
        // Try invalid cast: Animal -> Any -> Lion -> Herbivore (should fail)
        if let Some(_lion_ref) = animal.as_any().downcast_ref::<Lion>() {
            // This won't compile because Lion doesn't implement Herbivore
            // let herbivore: &dyn Herbivore = lion_ref as &dyn Herbivore; // ❌ Compile error
            println!("✓ Type safety maintained - cannot cast Lion to Herbivore");
        }
    }
    
    #[test] 
    fn test_flat_json_serialization() {
        println!("\n=== FLAT JSON SERIALIZATION ===");
        
        let animals: Vec<Box<dyn Animal>> = vec![
            Box::new(Lion {
                name: "Simba".to_string(),
                habitat: "Grassland".to_string(),
                gestation_period: 110,
                pack_size: 5,
                mane_length: 12.5,
                roar_volume: 110,
                friend: None,
            }),
            Box::new(Elephant {
                name: "Dumbo".to_string(),
                habitat: "Savanna".to_string(),
                gestation_period: 645,
                daily_food_intake: 150.0,
                trunk_length: 150.0,
                tusk_length: 80.0,
                weight: 6000.0,
                friend: None,
            }),
            Box::new(Dog {
                name: "Rex".to_string(),
                habitat: "Human homes".to_string(),
                gestation_period: 63,
                pack_size: 1,
                breed: "Golden Retriever".to_string(),
                is_domestic: true,
                friend: None,
            }),
        ];
        
        for animal in &animals {
            let json = serde_json::to_string_pretty(animal.as_ref())
                .expect("Failed to serialize animal");
            println!("{}:\n{}\n", animal.name(), json);
        }
    }
}
