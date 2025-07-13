use crate::traits::{Animal, Mammal, Carnivore, Herbivore};

/// Unified trait for both checking and casting to a specific trait type
/// Similar to From/Into but for polymorphic trait casting
pub trait CastTo<T: ?Sized> {
    /// Cast to the target trait type
    fn cast_to(&self) -> Option<&T>;
    
    /// Check if casting is possible (default implementation)
    fn can_cast_to(&self) -> bool {
        self.cast_to().is_some()
    }
}

/// Trait for downcasting an Animal to a specific concrete type
pub trait DowncastTo<T> {
    /// Downcast to the target concrete type
    fn downcast_to(&self) -> Option<&T>;
    
    /// Check if downcasting is possible (default implementation)
    fn can_downcast_to(&self) -> bool {
        self.downcast_to().is_some()
    }
}

// Implement CastTo for all animals -> Mammal
impl CastTo<dyn Mammal> for dyn Animal {
    fn cast_to(&self) -> Option<&dyn Mammal> {
        if let Some(lion) = self.as_any().downcast_ref::<crate::structs::Lion>() {
            Some(lion as &dyn Mammal)
        } else if let Some(elephant) = self.as_any().downcast_ref::<crate::structs::Elephant>() {
            Some(elephant as &dyn Mammal)
        } else if let Some(dog) = self.as_any().downcast_ref::<crate::structs::Dog>() {
            Some(dog as &dyn Mammal)
        } else {
            None
        }
    }
}

// Implement CastTo for animals -> Carnivore
impl CastTo<dyn Carnivore> for dyn Animal {
    fn cast_to(&self) -> Option<&dyn Carnivore> {
        if let Some(lion) = self.as_any().downcast_ref::<crate::structs::Lion>() {
            Some(lion as &dyn Carnivore)
        } else if let Some(dog) = self.as_any().downcast_ref::<crate::structs::Dog>() {
            Some(dog as &dyn Carnivore)
        } else {
            None
        }
    }
}

// Implement CastTo for animals -> Herbivore
impl CastTo<dyn Herbivore> for dyn Animal {
    fn cast_to(&self) -> Option<&dyn Herbivore> {
        if let Some(elephant) = self.as_any().downcast_ref::<crate::structs::Elephant>() {
            Some(elephant as &dyn Herbivore)
        } else {
            None
        }
    }
}

// Implement DowncastTo for concrete types
impl DowncastTo<crate::structs::Lion> for dyn Animal {
    fn downcast_to(&self) -> Option<&crate::structs::Lion> {
        self.as_any().downcast_ref::<crate::structs::Lion>()
    }
}

impl DowncastTo<crate::structs::Elephant> for dyn Animal {
    fn downcast_to(&self) -> Option<&crate::structs::Elephant> {
        self.as_any().downcast_ref::<crate::structs::Elephant>()
    }
}

impl DowncastTo<crate::structs::Dog> for dyn Animal {
    fn downcast_to(&self) -> Option<&crate::structs::Dog> {
        self.as_any().downcast_ref::<crate::structs::Dog>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structs::{Lion, Elephant, Dog};
    use crate::traits::Animal;

    fn create_test_animals() -> Vec<Box<dyn Animal>> {
        vec![
            Box::new(Lion {
                name: "Simba".to_string(),
                habitat: "African Savanna".to_string(),
                gestation_period: 110,
                pack_size: 5,
                mane_length: 12.5,
                roar_volume: 110,
                friend: None,
            }),
            Box::new(Elephant {
                name: "Dumbo".to_string(),
                habitat: "African Grassland".to_string(),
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
        ]
    }

    #[test]
    fn test_cast_to_mammal() {
        println!("\n=== TESTING CastTo<dyn Mammal> ===");
        let animals = create_test_animals();
        
        for animal in &animals {
            let animal_ref = animal.as_ref();
            
            // All animals should be able to cast to Mammal
            assert!(CastTo::<dyn Mammal>::can_cast_to(animal_ref), 
                "{} should be castable to Mammal", animal.get_type_name());
            
            if let Some(mammal) = CastTo::<dyn Mammal>::cast_to(animal_ref) {
                println!("✅ {} → Mammal: gestation period = {} days", 
                    animal.get_type_name(), mammal.gestation_period());
                
                // Verify mammal methods work
                assert!(mammal.gestation_period() > 0, "Gestation period should be positive");
                assert!(!mammal.name().is_empty(), "Name should not be empty");
            } else {
                panic!("{} failed to cast to Mammal", animal.get_type_name());
            }
        }
    }

    #[test]
    fn test_cast_to_carnivore() {
        println!("\n=== TESTING CastTo<dyn Carnivore> ===");
        let animals = create_test_animals();
        
        for animal in &animals {
            let animal_ref = animal.as_ref();
            let type_name = animal.get_type_name();
            
            let should_be_carnivore = matches!(type_name, "Lion" | "Dog");
            
            if should_be_carnivore {
                assert!(CastTo::<dyn Carnivore>::can_cast_to(animal_ref), 
                    "{} should be castable to Carnivore", type_name);
                
                if let Some(carnivore) = CastTo::<dyn Carnivore>::cast_to(animal_ref) {
                    println!("✅ {} → Carnivore: pack size = {}", 
                        type_name, carnivore.pack_size());
                    
                    // Verify carnivore methods work
                    assert!(carnivore.pack_size() > 0, "Pack size should be positive");
                } else {
                    panic!("{} failed to cast to Carnivore", type_name);
                }
            } else {
                assert!(!CastTo::<dyn Carnivore>::can_cast_to(animal_ref), 
                    "{} should NOT be castable to Carnivore", type_name);
                
                assert!(CastTo::<dyn Carnivore>::cast_to(animal_ref).is_none(), 
                    "{} should return None when casting to Carnivore", type_name);
                
                println!("✅ {} correctly cannot cast to Carnivore", type_name);
            }
        }
    }

    #[test]
    fn test_cast_to_herbivore() {
        println!("\n=== TESTING CastTo<dyn Herbivore> ===");
        let animals = create_test_animals();
        
        for animal in &animals {
            let animal_ref = animal.as_ref();
            let type_name = animal.get_type_name();
            
            let should_be_herbivore = type_name == "Elephant";
            
            if should_be_herbivore {
                assert!(CastTo::<dyn Herbivore>::can_cast_to(animal_ref), 
                    "{} should be castable to Herbivore", type_name);
                
                if let Some(herbivore) = CastTo::<dyn Herbivore>::cast_to(animal_ref) {
                    println!("✅ {} → Herbivore: daily intake = {} kg", 
                        type_name, herbivore.daily_food_intake());
                    
                    // Verify herbivore methods work
                    assert!(herbivore.daily_food_intake() > 0.0, "Daily intake should be positive");
                } else {
                    panic!("{} failed to cast to Herbivore", type_name);
                }
            } else {
                assert!(!CastTo::<dyn Herbivore>::can_cast_to(animal_ref), 
                    "{} should NOT be castable to Herbivore", type_name);
                
                assert!(CastTo::<dyn Herbivore>::cast_to(animal_ref).is_none(), 
                    "{} should return None when casting to Herbivore", type_name);
                
                println!("✅ {} correctly cannot cast to Herbivore", type_name);
            }
        }
    }

    #[test]
    fn test_downcast_to_concrete_types() {
        println!("\n=== TESTING DowncastTo<ConcreteType> ===");
        let animals = create_test_animals();
        
        for animal in &animals {
            let animal_ref = animal.as_ref();
            let type_name = animal.get_type_name();
            
            // Test downcasting to Lion
            if type_name == "Lion" {
                assert!(DowncastTo::<Lion>::can_downcast_to(animal_ref), 
                    "Lion should be downcastable to Lion");
                
                if let Some(lion) = DowncastTo::<Lion>::downcast_to(animal_ref) {
                    println!("✅ {} → Lion: mane length = {} cm", type_name, lion.mane_length);
                    assert_eq!(lion.name, "Simba");
                    assert!(lion.mane_length > 0.0);
                } else {
                    panic!("Lion failed to downcast to Lion");
                }
            } else {
                assert!(!DowncastTo::<Lion>::can_downcast_to(animal_ref), 
                    "{} should NOT be downcastable to Lion", type_name);
                assert!(DowncastTo::<Lion>::downcast_to(animal_ref).is_none());
            }
            
            // Test downcasting to Elephant
            if type_name == "Elephant" {
                assert!(DowncastTo::<Elephant>::can_downcast_to(animal_ref), 
                    "Elephant should be downcastable to Elephant");
                
                if let Some(elephant) = DowncastTo::<Elephant>::downcast_to(animal_ref) {
                    println!("✅ {} → Elephant: weight = {} kg", type_name, elephant.weight);
                    assert_eq!(elephant.name, "Dumbo");
                    assert!(elephant.weight > 0.0);
                } else {
                    panic!("Elephant failed to downcast to Elephant");
                }
            } else {
                assert!(!DowncastTo::<Elephant>::can_downcast_to(animal_ref), 
                    "{} should NOT be downcastable to Elephant", type_name);
                assert!(DowncastTo::<Elephant>::downcast_to(animal_ref).is_none());
            }
            
            // Test downcasting to Dog
            if type_name == "Dog" {
                assert!(DowncastTo::<Dog>::can_downcast_to(animal_ref), 
                    "Dog should be downcastable to Dog");
                
                if let Some(dog) = DowncastTo::<Dog>::downcast_to(animal_ref) {
                    println!("✅ {} → Dog: breed = {}", type_name, dog.breed);
                    assert_eq!(dog.name, "Rex");
                    assert_eq!(dog.breed, "Golden Retriever");
                    assert!(dog.is_domestic);
                } else {
                    panic!("Dog failed to downcast to Dog");
                }
            } else {
                assert!(!DowncastTo::<Dog>::can_downcast_to(animal_ref), 
                    "{} should NOT be downcastable to Dog", type_name);
                assert!(DowncastTo::<Dog>::downcast_to(animal_ref).is_none());
            }
        }
    }

    #[test]
    fn test_casting_chain_combinations() {
        println!("\n=== TESTING CASTING CHAIN COMBINATIONS ===");
        let animals = create_test_animals();
        
        for animal in &animals {
            let animal_ref = animal.as_ref();
            let type_name = animal.get_type_name();
            
            println!("Testing casting chains for {}", type_name);
            
            // Test: Animal → Mammal → specific behavior trait
            if let Some(mammal) = CastTo::<dyn Mammal>::cast_to(animal_ref) {
                println!("  ✅ Animal → Mammal (gestation: {} days)", mammal.gestation_period());
                
                // Try to cast the same animal to carnivore/herbivore
                match type_name {
                    "Lion" | "Dog" => {
                        if let Some(carnivore) = CastTo::<dyn Carnivore>::cast_to(animal_ref) {
                            println!("  ✅ Animal → Carnivore (pack: {})", carnivore.pack_size());
                        }
                        assert!(CastTo::<dyn Herbivore>::cast_to(animal_ref).is_none(), 
                            "{} should not cast to Herbivore", type_name);
                    }
                    "Elephant" => {
                        if let Some(herbivore) = CastTo::<dyn Herbivore>::cast_to(animal_ref) {
                            println!("  ✅ Animal → Herbivore (intake: {} kg)", herbivore.daily_food_intake());
                        }
                        assert!(CastTo::<dyn Carnivore>::cast_to(animal_ref).is_none(), 
                            "Elephant should not cast to Carnivore");
                    }
                    _ => unreachable!()
                }
            }
            
            // Test: Animal → Concrete → back to trait
            match type_name {
                "Lion" => {
                    if let Some(lion) = DowncastTo::<Lion>::downcast_to(animal_ref) {
                        println!("  ✅ Animal → Lion → back to Carnivore");
                        let carnivore: &dyn Carnivore = lion;
                        assert_eq!(carnivore.pack_size(), lion.pack_size);
                    }
                }
                "Elephant" => {
                    if let Some(elephant) = DowncastTo::<Elephant>::downcast_to(animal_ref) {
                        println!("  ✅ Animal → Elephant → back to Herbivore");
                        let herbivore: &dyn Herbivore = elephant;
                        assert_eq!(herbivore.daily_food_intake(), elephant.daily_food_intake);
                    }
                }
                "Dog" => {
                    if let Some(dog) = DowncastTo::<Dog>::downcast_to(animal_ref) {
                        println!("  ✅ Animal → Dog → back to Carnivore");
                        let carnivore: &dyn Carnivore = dog;
                        assert_eq!(carnivore.pack_size(), dog.pack_size);
                    }
                }
                _ => unreachable!()
            }
        }
    }

    #[test]
    fn test_trait_method_consistency() {
        println!("\n=== TESTING TRAIT METHOD CONSISTENCY ===");
        let animals = create_test_animals();
        
        for animal in &animals {
            let animal_ref = animal.as_ref();
            let type_name = animal.get_type_name();
            
            // Test that trait methods return consistent values
            if let Some(mammal) = CastTo::<dyn Mammal>::cast_to(animal_ref) {
                assert_eq!(mammal.name(), animal.name(), 
                    "Mammal name should match Animal name for {}", type_name);
                assert_eq!(mammal.habitat(), animal.habitat(), 
                    "Mammal habitat should match Animal habitat for {}", type_name);
            }
            
            // Test carnivore consistency
            if let Some(carnivore) = CastTo::<dyn Carnivore>::cast_to(animal_ref) {
                assert_eq!(carnivore.name(), animal.name(), 
                    "Carnivore name should match Animal name for {}", type_name);
                
                // Cross-check with concrete type
                match type_name {
                    "Lion" => {
                        if let Some(lion) = DowncastTo::<Lion>::downcast_to(animal_ref) {
                            assert_eq!(carnivore.pack_size(), lion.pack_size);
                        }
                    }
                    "Dog" => {
                        if let Some(dog) = DowncastTo::<Dog>::downcast_to(animal_ref) {
                            assert_eq!(carnivore.pack_size(), dog.pack_size);
                        }
                    }
                    _ => unreachable!("Non-carnivore should not cast to Carnivore")
                }
            }
            
            // Test herbivore consistency
            if let Some(herbivore) = CastTo::<dyn Herbivore>::cast_to(animal_ref) {
                assert_eq!(herbivore.name(), animal.name(), 
                    "Herbivore name should match Animal name for {}", type_name);
                
                if let Some(elephant) = DowncastTo::<Elephant>::downcast_to(animal_ref) {
                    assert_eq!(herbivore.daily_food_intake(), elephant.daily_food_intake);
                }
            }
            
            println!("✅ {} trait method consistency verified", type_name);
        }
    }
}
