use crate::traits::{Animal, Mammal, Carnivore, Herbivore};
use crate::casting::{CastTo, DowncastTo};

/// Demonstration functions for the four core polymorphism operations

/// 1. UPCASTING: Convert specific types to more general trait objects
/// This happens automatically when we put concrete types into trait object containers
pub fn demonstrate_upcasting() -> Vec<Box<dyn Animal>> {
    println!("=== UPCASTING DEMONSTRATION ===");
    
    let lion = crate::structs::Lion {
        name: "Simba".to_string(),
        habitat: "African Savanna".to_string(),
        gestation_period: 110,
        pack_size: 5,
        mane_length: 12.5,
        roar_volume: 110,
        friend: None,
    };
    
    let elephant = crate::structs::Elephant {
        name: "Dumbo".to_string(),
        habitat: "African Grassland".to_string(),
        gestation_period: 645,
        daily_food_intake: 150.0,
        trunk_length: 150.0,
        tusk_length: 80.0,
        weight: 6000.0,
        friend: None,
    };
    
    let dog = crate::structs::Dog {
        name: "Rex".to_string(),
        habitat: "Human homes".to_string(),
        gestation_period: 63,
        pack_size: 1,
        breed: "Golden Retriever".to_string(),
        is_domestic: true,
        friend: None,
    };
    
    // Automatic upcasting to Animal trait objects
    let animals: Vec<Box<dyn Animal>> = vec![
        Box::new(lion),
        Box::new(elephant),
        Box::new(dog),
    ];
    
    println!("Successfully upcast {} animals to Animal trait objects", animals.len());
    for animal in &animals {
        println!("  - {} from {}", animal.name(), animal.habitat());
    }
    
    animals
}

/// 2. RUNTIME TYPE IDENTIFICATION: Check types at runtime
pub fn demonstrate_type_identification(animals: &[Box<dyn Animal>]) {
    println!("\n=== RUNTIME TYPE IDENTIFICATION ===");
    
    for animal in animals {
        println!("{} is a {}", animal.name(), animal.get_type_name());
        
        // Check if it implements specific traits
        if CastTo::<dyn Carnivore>::can_cast_to(animal.as_ref()) {
            println!("  ↳ {} is a carnivore", animal.name());
        }
        if CastTo::<dyn Herbivore>::can_cast_to(animal.as_ref()) {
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
        if let Some(lion) = DowncastTo::<crate::structs::Lion>::downcast_to(animal.as_ref()) {
            println!("  ✓ Successfully downcast to Lion! Mane length: {}cm", lion.mane_length);
            
            // Cross-trait cast: Animal -> Lion (which implements Carnivore)
            let carnivore: &dyn Carnivore = lion;
            println!("  ↳ As Carnivore: pack size = {}", carnivore.pack_size());
        }
        
        // Try to downcast to Elephant
        if let Some(elephant) = DowncastTo::<crate::structs::Elephant>::downcast_to(animal.as_ref()) {
            println!("  ✓ Successfully downcast to Elephant! Weight: {}kg", elephant.weight);
            
            // Cross-trait cast: Animal -> Elephant (which implements Herbivore)
            let herbivore: &dyn Herbivore = elephant;
            println!("  ↳ As Herbivore: daily intake = {}kg", herbivore.daily_food_intake());
        }
        
        // Try to downcast to Dog
        if let Some(dog) = DowncastTo::<crate::structs::Dog>::downcast_to(animal.as_ref()) {
            println!("  ✓ Successfully downcast to Dog! Breed: {}", dog.breed);
        }
    }
}

/// 4. POLYMORPHIC COLLECTIONS: Process different types uniformly
pub fn demonstrate_polymorphic_operations(animals: &[Box<dyn Animal>]) {
    println!("\n=== POLYMORPHIC COLLECTIONS ===");
    
    // Uniform processing of all animals
    println!("All animals and their habitats:");
    for animal in animals {
        println!("  🌍 {} lives in {}", animal.name(), animal.habitat());
    }
    
    // Filter and process mammals - show gestation periods using trait accessors
    let mammals: Vec<&dyn Mammal> = animals.iter()
        .filter_map(|a| CastTo::<dyn Mammal>::cast_to(a.as_ref()))
        .collect();
        
    println!("\nMammal gestation periods:");
    for mammal in mammals {
        println!("  🤰 {}: {} days", mammal.name(), mammal.gestation_period());
    }
    
    // Process carnivores specifically - show pack sizes using trait accessors
    let carnivores: Vec<&dyn Carnivore> = animals.iter()
        .filter_map(|a| CastTo::<dyn Carnivore>::cast_to(a.as_ref()))
        .collect();
        
    println!("\nCarnivore pack sizes:");
    for carnivore in carnivores {
        println!("  🦁 {}: pack size = {}", carnivore.name(), carnivore.pack_size());
    }
}
