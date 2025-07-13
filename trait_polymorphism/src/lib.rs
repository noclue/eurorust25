pub mod traits;
pub mod structs;
pub mod operations;

pub use traits::{Animal, Mammal, Carnivore, Herbivore};
pub use structs::{Lion, Elephant, Dog};
pub use operations::PolymorphismOps;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    #[test]
    fn test_polymorphism_operations() {
        println!("Testing all 4 core polymorphism operations...\n");
        
        // 1. Upcasting
        let animals = PolymorphismOps::demonstrate_upcasting();
        
        // 2. Runtime Type Identification
        PolymorphismOps::demonstrate_type_identification(&animals);
        
        // 3. Downcasting
        PolymorphismOps::demonstrate_downcasting(&animals);
        
        // 4. Polymorphic Collections
        PolymorphismOps::demonstrate_polymorphic_operations(&animals);
    }
    
    #[test]
    fn test_polymorphic_field_serialization() {
        println!("\n=== POLYMORPHIC FIELD SERIALIZATION ===");
        
        // Create a lion with an elephant friend
        let elephant_friend = Box::new(Elephant::new(
            "Jumbo".to_string(),
            "Zoo".to_string(),
            140.0,
            70.0,
            5500.0
        ));
        
        let lion_with_friend = Lion::new(
            "Leo".to_string(),
            "Zoo".to_string(),
            3,
            15.0,
            105
        ).with_friend(elephant_friend);
        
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
            println!("Friend: {} ({})", friend.name(), friend.make_sound());
        }
        
        // Verify the friend is still polymorphic
        assert!(deserialized.friend.is_some());
        let friend = deserialized.friend.as_ref().unwrap();
        assert_eq!(friend.name(), "Jumbo");
        assert_eq!(friend.make_sound(), "Trumpet!");
    }
    
    #[test]
    fn test_cross_trait_casting() {
        println!("\n=== CROSS TRAIT CASTING ===");
        
        let lion = Lion::new(
            "Aslan".to_string(),
            "Narnia".to_string(),
            7,
            18.0,
            120
        );
        
        // Start with Animal reference
        let animal: &dyn Animal = &lion;
        println!("Animal: {}", animal.name());
        
        // Cast Animal -> Any -> Lion -> Mammal
        if let Some(lion_ref) = animal.as_any().downcast_ref::<Lion>() {
            let mammal: &dyn Mammal = lion_ref as &dyn Mammal;
            println!("As Mammal - Gestation: {} days, Fur: {}", 
                     mammal.gestation_period(), mammal.fur_color());
            
            // Cast Animal -> Any -> Lion -> Carnivore  
            let carnivore: &dyn Carnivore = lion_ref as &dyn Carnivore;
            println!("As Carnivore - Pack size: {}, Strategy: {}", 
                     carnivore.pack_size(), carnivore.hunt_strategy());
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
            Box::new(Lion::new("Simba".to_string(), "Grassland".to_string(), 5, 12.5, 110)),
            Box::new(Elephant::new("Dumbo".to_string(), "Savanna".to_string(), 150.0, 80.0, 6000.0)),
            Box::new(Dog::new("Rex".to_string(), "Golden Retriever".to_string())),
        ];
        
        for animal in &animals {
            let json = serde_json::to_string_pretty(animal.as_ref())
                .expect("Failed to serialize animal");
            println!("{}:\n{}\n", animal.name(), json);
        }
    }
}
