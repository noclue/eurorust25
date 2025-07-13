use crate::traits::{Animal, Mammal, Carnivore, Herbivore};

/// Core polymorphism operations for trait-based inheritance
pub struct PolymorphismOps;

impl PolymorphismOps {
    /// 1. UPCASTING: Convert specific types to more general trait objects
    /// This happens automatically when we put concrete types into trait object containers
    pub fn demonstrate_upcasting() -> Vec<Box<dyn Animal>> {
        println!("=== UPCASTING DEMONSTRATION ===");
        
        let lion = crate::structs::Lion::new(
            "Simba".to_string(),
            "African Savanna".to_string(),
            5,
            12.5,
            110
        );
        
        let elephant = crate::structs::Elephant::new(
            "Dumbo".to_string(),
            "African Grassland".to_string(),
            150.0,
            80.0,
            6000.0
        );
        
        let dog = crate::structs::Dog::new(
            "Rex".to_string(),
            "Golden Retriever".to_string()
        );
        
        // Automatic upcasting to Animal trait objects
        let animals: Vec<Box<dyn Animal>> = vec![
            Box::new(lion),
            Box::new(elephant),
            Box::new(dog),
        ];
        
        println!("Successfully upcast {} animals to Animal trait objects", animals.len());
        for animal in &animals {
            println!("  - {}: {}", animal.name(), animal.make_sound());
        }
        
        animals
    }
    
    /// 2. RUNTIME TYPE IDENTIFICATION: Check types at runtime
    pub fn demonstrate_type_identification(animals: &[Box<dyn Animal>]) {
        println!("\n=== RUNTIME TYPE IDENTIFICATION ===");
        
        for animal in animals {
            let type_name = Self::get_type_name(animal.as_ref());
            println!("{} is a {}", animal.name(), type_name);
            
            // Check if it implements specific traits
            if Self::is_carnivore(animal.as_ref()) {
                println!("  ↳ {} is a carnivore", animal.name());
            }
            if Self::is_herbivore(animal.as_ref()) {
                println!("  ↳ {} is a herbivore", animal.name());
            }
        }
    }
    
    /// 3. DOWNCASTING: Convert from general trait objects to specific types
    /// Using the VimAny pattern: Animal -> Any -> Concrete Type -> Target Trait
    pub fn demonstrate_downcasting(animals: &[Box<dyn Animal>]) {
        println!("\n=== DOWNCASTING DEMONSTRATION ===");
        
        for animal in animals {
            println!("Attempting to downcast {}...", animal.name());
            
            // Try to downcast to Lion
            if let Some(lion) = Self::downcast_to_lion(animal.as_ref()) {
                println!("  ✓ Successfully downcast to Lion! Mane length: {}cm", lion.mane_length);
                
                // Cross-trait cast: Animal -> Lion -> Carnivore
                let carnivore: &dyn Carnivore = lion;
                println!("  ↳ As Carnivore: pack size = {}", carnivore.pack_size());
            }
            
            // Try to downcast to Elephant
            if let Some(elephant) = Self::downcast_to_elephant(animal.as_ref()) {
                println!("  ✓ Successfully downcast to Elephant! Weight: {}kg", elephant.weight);
                
                // Cross-trait cast: Animal -> Elephant -> Herbivore
                let herbivore: &dyn Herbivore = elephant;
                println!("  ↳ As Herbivore: daily intake = {}kg", herbivore.daily_food_intake());
            }
            
            // Try to downcast to Dog
            if let Some(dog) = Self::downcast_to_dog(animal.as_ref()) {
                println!("  ✓ Successfully downcast to Dog! Breed: {}", dog.breed);
            }
        }
    }
    
    /// 4. POLYMORPHIC COLLECTIONS: Process different types uniformly
    pub fn demonstrate_polymorphic_operations(animals: &[Box<dyn Animal>]) {
        println!("\n=== POLYMORPHIC COLLECTIONS ===");
        
        // Uniform processing of all animals
        println!("All animals making sounds:");
        for animal in animals {
            println!("  🔊 {}", animal.make_sound());
        }
        
        // Filter and process mammals
        let mammals: Vec<&dyn Mammal> = animals.iter()
            .filter_map(|a| Self::as_mammal(a.as_ref()))
            .collect();
            
        println!("\nMammal gestation periods:");
        for mammal in mammals {
            println!("  🤰 {}: {} days", mammal.name(), mammal.gestation_period());
        }
        
        // Process carnivores specifically
        let carnivores: Vec<&dyn Carnivore> = animals.iter()
            .filter_map(|a| Self::as_carnivore(a.as_ref()))
            .collect();
            
        println!("\nCarnivore hunting strategies:");
        for carnivore in carnivores {
            println!("  🦁 {}: {}", carnivore.name(), carnivore.hunt_strategy());
        }
    }
    
    // Helper methods for type checking and casting
    
    fn get_type_name(animal: &dyn Animal) -> &'static str {
        if animal.as_any().is::<crate::structs::Lion>() {
            "Lion"
        } else if animal.as_any().is::<crate::structs::Elephant>() {
            "Elephant"
        } else if animal.as_any().is::<crate::structs::Dog>() {
            "Dog"
        } else {
            "Unknown"
        }
    }
    
    fn is_carnivore(animal: &dyn Animal) -> bool {
        Self::as_carnivore(animal).is_some()
    }
    
    fn is_herbivore(animal: &dyn Animal) -> bool {
        Self::as_herbivore(animal).is_some()
    }
    
    fn as_mammal(animal: &dyn Animal) -> Option<&dyn Mammal> {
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
    
    fn as_carnivore(animal: &dyn Animal) -> Option<&dyn Carnivore> {
        if let Some(lion) = animal.as_any().downcast_ref::<crate::structs::Lion>() {
            Some(lion as &dyn Carnivore)
        } else if let Some(dog) = animal.as_any().downcast_ref::<crate::structs::Dog>() {
            Some(dog as &dyn Carnivore)
        } else {
            None
        }
    }
    
    fn as_herbivore(animal: &dyn Animal) -> Option<&dyn Herbivore> {
        if let Some(elephant) = animal.as_any().downcast_ref::<crate::structs::Elephant>() {
            Some(elephant as &dyn Herbivore)
        } else {
            None
        }
    }
    
    fn downcast_to_lion(animal: &dyn Animal) -> Option<&crate::structs::Lion> {
        animal.as_any().downcast_ref::<crate::structs::Lion>()
    }
    
    fn downcast_to_elephant(animal: &dyn Animal) -> Option<&crate::structs::Elephant> {
        animal.as_any().downcast_ref::<crate::structs::Elephant>()
    }
    
    fn downcast_to_dog(animal: &dyn Animal) -> Option<&crate::structs::Dog> {
        animal.as_any().downcast_ref::<crate::structs::Dog>()
    }
}
