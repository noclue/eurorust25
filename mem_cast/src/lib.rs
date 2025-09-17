pub mod model;

pub use model::*;


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_struct_type_child_of() {
        assert!(StructType::Lion.child_of(StructType::Mammal));
        assert!(!StructType::Mammal.child_of(StructType::Lion));
    }

    #[test]
    fn test_lion_creation() {
        let lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };

        assert_eq!(lion.struct_type(), StructType::Lion);
        assert!(lion.struct_type().child_of(StructType::Lion));
    }

    #[test]
    fn test_cast_ref() {
        let lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };

        let animal: &dyn VimAny = &lion;
        let casted: Option<&Mammal> = cast_ref(animal);
        assert!(casted.is_some());
        assert_eq!(casted.unwrap().name, "Simba");
    }

    #[test]
    fn test_cast_ref_positive() {
        let lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };

        let animal: &dyn VimAny = &lion;
        let casted: Option<&Lion> = cast_ref(animal);
        assert!(casted.is_some());
        assert_eq!(casted.unwrap().name, "Simba");
    }

    #[test]
    fn test_cast_ref_negative() {
        let mammal = Mammal {
            name: "Generic Mammal".to_string(),
            habitat: Habitat::Forest,
            ..Default::default()
        };

        let animal: &dyn VimAny = &mammal;
        let casted: Option<&Lion> = cast_ref(animal);
        assert!(casted.is_none());
    }

    #[test]
    fn test_cast_ref_to_parent() {
        let lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };

        let animal: &dyn VimAny = &lion;
        let casted: Option<&Mammal> = cast_ref(animal);
        assert!(casted.is_some());
        assert_eq!(casted.unwrap().name, "Simba");
    }

    #[test]
    fn test_cast_ref_to_unrelated() {
        let herbivore = Herbivore {
            name: "Deer".to_string(),
            habitat: Habitat::Grassland,
            grazing_hours: 5,
            ..Default::default()
        };

        let animal: &dyn VimAny = &herbivore;
        let casted: Option<&Carnivore> = cast_ref(animal);
        assert!(casted.is_none());
    }

    #[test]
    fn test_cast_mut_positive() {
        let mut lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };

        let animal: &mut dyn VimAny = &mut lion;
        let casted: Option<&mut Lion> = cast_mut(animal);
        assert!(casted.is_some());
        let casted_lion = casted.unwrap();
        casted_lion.name = "Mufasa".to_string();
        assert_eq!(lion.name, "Mufasa");
    }

    #[test]
    fn test_cast_mut_negative() {
        let mut mammal = Mammal {
            name: "Generic Mammal".to_string(),
            habitat: Habitat::Forest,
            ..Default::default()
        };

        let animal: &mut dyn VimAny = &mut mammal;
        let casted: Option<&mut Lion> = cast_mut(animal);
        assert!(casted.is_none());
    }

    #[test]
    fn test_cast_mut_to_parent() {
        let mut lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };

        let animal: &mut dyn VimAny = &mut lion;
        let casted: Option<&mut Mammal> = cast_mut(animal);
        assert!(casted.is_some());
        let casted_mammal = casted.unwrap();
        casted_mammal.name = "Mufasa".to_string();
        assert_eq!(lion.name, "Mufasa");
    }

    #[test]
    fn test_cast_mut_to_unrelated() {
        let mut herbivore = Herbivore {
            name: "Deer".to_string(),
            habitat: Habitat::Grassland,
            grazing_hours: 5,
            ..Default::default()
        };

        let animal: &mut dyn VimAny = &mut herbivore;
        let casted: Option<&mut Carnivore> = cast_mut(animal);
        assert!(casted.is_none());
    }

    /// Demonstrates the 4 core polymorphism operations using memory casting
    /// 
    /// This module showcases how to implement polymorphism in Rust using:
    /// 1. Struct-based inheritance with type discriminators
    /// 2. Memory casting for safe type conversions
    /// 3. Trait objects for homogeneous collections
    /// 4. Runtime type checking and downcasting
    pub mod polymorphism {
        use super::*;

        /// Operation 1: Upcasting (Implicit & infallible)
        /// In struct-based polymorphism, we use Box to create homogeneous collections
        /// All objects are automatically "upcasted" to their parent types via Box<dyn DomainObject>
        /// 
        /// This demonstrates how different concrete types can be stored in a uniform collection
        /// without explicit casting, leveraging Rust's trait objects.
        pub fn demonstrate_upcasting() -> Vec<Box<dyn VimAny>> {
            vec![
                // All of these are DomainObject trait objects - upcasting is automatic via Box
                Box::new(Animal {
                    name: "Fish".to_string(),
                    ..Default::default()
                }) as Box<dyn VimAny>,
                Box::new(Mammal {
                    name: "Bat".to_string(),
                    habitat: Habitat::Forest,
                    ..Default::default()
                }) as Box<dyn VimAny>,
                Box::new(Carnivore {
                    name: "Wolf".to_string(),
                    habitat: Habitat::Forest,
                    pack_size: 8,
                    ..Default::default()
                }) as Box<dyn VimAny>,
                Box::new(Herbivore {
                    name: "Deer".to_string(),
                    habitat: Habitat::Forest,
                    grazing_hours: 12,
                    ..Default::default()
                }) as Box<dyn VimAny>,
                Box::new(Lion {
                    name: "Simba".to_string(),
                    habitat: Habitat::Grassland,
                    pack_size: 5,
                    mane_length: 12.5,
                    roar_volume: 110,
                    ..Default::default()
                }) as Box<dyn VimAny>,
            ]
        }

        /// Operation 2: Runtime Type Identification
        /// Using pattern matching on struct_type and casting methods
        /// 
        /// This shows how to identify the concrete type of an object at runtime
        /// by examining its type discriminator and safely casting to access type-specific data.
        pub fn demonstrate_type_identification(obj: &dyn VimAny) -> String {
            match obj.struct_type() {
                StructType::Animal => {
                    if let Some(animal) = cast_ref::<Animal>(obj) {
                        format!("Generic animal: {}", animal.name)
                    } else {
                        "Unknown animal".to_string()
                    }
                },
                StructType::Mammal => {
                    if let Some(mammal) = cast_ref::<Mammal>(obj) {
                        format!("Generic mammal: {}", mammal.name)
                    } else {
                        "Unknown mammal".to_string()
                    }
                },
                StructType::Carnivore => {
                    if let Some(carnivore) = cast_ref::<Carnivore>(obj) {
                        if let Some(lion) = cast_ref::<Lion>(carnivore) {
                            format!("Lion: {}", lion.name)
                        } else {
                            format!("Generic carnivore: {}", carnivore.name)
                        }
                    } else {
                        "Internal error. Cannot cast to carnivore".to_string()
                    }
                },
                StructType::Herbivore => {
                    if let Some(herbivore) = cast_ref::<Herbivore>(obj) {
                        format!("Generic herbivore: {}", herbivore.name)
                    } else {
                        "Unknown herbivore".to_string()
                    }
                },
                StructType::Lion => {
                    if let Some(lion) = cast_ref::<Lion>(obj) {
                        format!("Lion: {}", lion.name)
                    } else {
                        "Unknown lion".to_string()
                    }
                },
            }
        }

        /// Operation 3: Downcasting (Explicit with Runtime Check)
        /// Extract specific variant data safely using memory casting
        /// 
        /// This demonstrates how to safely access subtype-specific data by checking
        /// the runtime type and performing validated memory casts.
        pub fn demonstrate_downcasting(obj: &dyn VimAny) -> Option<String> {
            match obj.struct_type() {
                StructType::Lion => {
                    if let Some(lion) = cast_ref::<Lion>(obj) {
                        Some(format!(
                            "Lion with mane length: {}, roar volume: {}",
                            lion.mane_length, lion.roar_volume
                        ))
                    } else {
                        None
                    }
                },
                StructType::Carnivore => {
                    if let Some(carnivore) = cast_ref::<Carnivore>(obj) {
                        Some(format!(
                            "Carnivore with pack size: {}", carnivore.pack_size
                        ))
                    } else {
                        None
                    }
                },
                StructType::Herbivore => {
                    if let Some(herbivore) = cast_ref::<Herbivore>(obj) {
                        Some(format!(
                            "Herbivore grazing {} hours", herbivore.grazing_hours
                        ))
                    } else {
                        None
                    }
                },
                _ => None,
            }
        }

        /// Operation 4: Polymorphic Collections
        /// Process collections of different animal types uniformly
        /// 
        /// This shows how to work with heterogeneous collections where each element
        /// can be of a different concrete type, but all share a common interface.
        /// The function processes each animal uniformly while accessing type-specific behavior.
        pub fn demonstrate_polymorphic_collections(animals: Vec<Box<dyn VimAny>>) -> Vec<String> {
            animals.iter()
                .map(|animal| {
                    let habitat_str = match animal.struct_type() {
                        StructType::Animal => "Unknown".to_string(),
                        StructType::Mammal | StructType::Carnivore | StructType::Herbivore | StructType::Lion => {
                            if let Some(mammal) = cast_ref::<Mammal>(animal.as_ref()) {
                                format!("{:?}", mammal.habitat)
                            } else {
                                "Unknown".to_string()
                            }
                        },
                    };
                    format!("{} lives in {}", demonstrate_type_identification(animal.as_ref()), habitat_str)
                })
                .collect()
        }

        /// Demonstrate mammal-specific operations
        pub fn demonstrate_mammal_operations(animals: Vec<Box<dyn VimAny>>) -> Vec<String> {
            animals.iter()
                .filter_map(|animal| cast_ref::<Mammal>(animal.as_ref()))
                .map(|mammal| format!("{} is regulating body temperature as a warm-blooded mammal", mammal.name))
                .collect()
        }

        /// Demonstrate carnivore-specific operations
        pub fn demonstrate_carnivore_operations(animals: Vec<Box<dyn VimAny>>) -> Vec<String> {
            animals.iter()
                .filter_map(|animal| cast_ref::<Carnivore>(animal.as_ref()))
                .map(|carnivore| format!("{} is hunting with a pack of {}", carnivore.name, carnivore.pack_size))
                .collect()
        }
    }

    #[test]
    fn test_upcasting() {
        let zoo = polymorphism::demonstrate_upcasting();

        // All animals are the same type - no casting needed
        assert_eq!(zoo.len(), 5);
        assert_eq!(polymorphism::demonstrate_type_identification(zoo[0].as_ref()), "Generic animal: Fish");
        assert_eq!(polymorphism::demonstrate_type_identification(zoo[1].as_ref()), "Generic mammal: Bat");
        assert_eq!(polymorphism::demonstrate_type_identification(zoo[2].as_ref()), "Generic carnivore: Wolf");
        assert_eq!(polymorphism::demonstrate_type_identification(zoo[3].as_ref()), "Generic herbivore: Deer");
        assert_eq!(polymorphism::demonstrate_type_identification(zoo[4].as_ref()), "Lion: Simba");
    }

    #[test]
    fn test_runtime_type_identification() {
        let lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };
        let carnivore = Carnivore {
            name: "Wolf".to_string(),
            habitat: Habitat::Forest,
            pack_size: 8,
            ..Default::default()
        };
        let herbivore = Herbivore {
            name: "Deer".to_string(),
            habitat: Habitat::Forest,
            grazing_hours: 12,
            ..Default::default()
        };
        let mammal = Mammal {
            name: "Bat".to_string(),
            habitat: Habitat::Forest,
            ..Default::default()
        };
        let animal = Animal {
            name: "Fish".to_string(),
            ..Default::default()
        };

        assert_eq!(polymorphism::demonstrate_type_identification(&lion), "Lion: Simba");
        assert_eq!(polymorphism::demonstrate_type_identification(&carnivore), "Generic carnivore: Wolf");
        assert_eq!(polymorphism::demonstrate_type_identification(&herbivore), "Generic herbivore: Deer");
        assert_eq!(polymorphism::demonstrate_type_identification(&mammal), "Generic mammal: Bat");
        assert_eq!(polymorphism::demonstrate_type_identification(&animal), "Generic animal: Fish");

        // Test hierarchy checks using methods
        assert!(lion.struct_type().child_of(StructType::Mammal));
        assert!(carnivore.struct_type().child_of(StructType::Mammal));
        assert!(herbivore.struct_type().child_of(StructType::Mammal));
        assert!(mammal.struct_type().child_of(StructType::Mammal));
        assert!(animal.struct_type().child_of(StructType::Animal));
    }

    #[test]
    fn test_downcasting() {
        let lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };
        let carnivore = Carnivore {
            name: "Wolf".to_string(),
            habitat: Habitat::Forest,
            pack_size: 8,
            ..Default::default()
        };
        let herbivore = Herbivore {
            name: "Deer".to_string(),
            habitat: Habitat::Forest,
            grazing_hours: 12,
            ..Default::default()
        };
        let mammal = Mammal {
            name: "Bat".to_string(),
            habitat: Habitat::Forest,
            ..Default::default()
        };

        // Test downcasting through pattern matching
        assert_eq!(
            polymorphism::demonstrate_downcasting(&lion),
            Some("Lion with mane length: 12.5, roar volume: 110".to_string())
        );
        assert_eq!(
            polymorphism::demonstrate_downcasting(&carnivore),
            Some("Carnivore with pack size: 8".to_string())
        );
        assert_eq!(
            polymorphism::demonstrate_downcasting(&herbivore),
            Some("Herbivore grazing 12 hours".to_string())
        );
        assert_eq!(polymorphism::demonstrate_downcasting(&mammal), None);

        // Test safe nested access
        if let Some(mammal_ref) = cast_ref::<Mammal>(&lion) {
            if let Some(carnivore_ref) = cast_ref::<Carnivore>(mammal_ref) {
                if let Some(lion_ref) = cast_ref::<Lion>(carnivore_ref) {
                    assert_eq!(lion_ref.mane_length, 12.5);
                    assert_eq!(lion_ref.roar_volume, 110);
                }
            }
        }
    }

    #[test]
    fn test_polymorphic_collections() {
        let zoo = vec![
            Box::new(Animal {
                name: "Fish".to_string(),
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Mammal {
                name: "Bat".to_string(),
                habitat: Habitat::Forest,
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Carnivore {
                name: "Wolf".to_string(),
                habitat: Habitat::Forest,
                pack_size: 8,
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Herbivore {
                name: "Deer".to_string(),
                habitat: Habitat::Forest,
                grazing_hours: 12,
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Lion {
                name: "Simba".to_string(),
                habitat: Habitat::Grassland,
                pack_size: 5,
                mane_length: 12.5,
                roar_volume: 110,
                ..Default::default()
            }) as Box<dyn VimAny>,
        ];

        let descriptions = polymorphism::demonstrate_polymorphic_collections(zoo);

        assert_eq!(descriptions.len(), 5);
        assert!(descriptions[0].contains("Generic animal: Fish"));
        assert!(descriptions[1].contains("Generic mammal: Bat"));
        assert!(descriptions[2].contains("Generic carnivore: Wolf"));
        assert!(descriptions[3].contains("Generic herbivore: Deer"));
        assert!(descriptions[4].contains("Lion: Simba"));
    }

    #[test]
    fn test_mammal_specific_operations() {
        let zoo = vec![
            Box::new(Lion {
                name: "Simba".to_string(),
                habitat: Habitat::Grassland,
                pack_size: 5,
                mane_length: 12.5,
                roar_volume: 110,
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Carnivore {
                name: "Wolf".to_string(),
                habitat: Habitat::Forest,
                pack_size: 8,
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Herbivore {
                name: "Deer".to_string(),
                habitat: Habitat::Forest,
                grazing_hours: 12,
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Mammal {
                name: "Bat".to_string(),
                habitat: Habitat::Forest,
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Animal {
                name: "Fish".to_string(),
                ..Default::default()
            }) as Box<dyn VimAny>, // This should be filtered out
        ];

        let mammal_behaviors = polymorphism::demonstrate_mammal_operations(zoo);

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
            Box::new(Lion {
                name: "Simba".to_string(),
                habitat: Habitat::Grassland,
                pack_size: 5,
                mane_length: 12.5,
                roar_volume: 110,
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Carnivore {
                name: "Wolf".to_string(),
                habitat: Habitat::Forest,
                pack_size: 8,
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Herbivore {
                name: "Deer".to_string(),
                habitat: Habitat::Forest,
                grazing_hours: 12,
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Mammal {
                name: "Bat".to_string(),
                habitat: Habitat::Forest,
                ..Default::default()
            }) as Box<dyn VimAny>,
            Box::new(Animal {
                name: "Fish".to_string(),
                ..Default::default()
            }) as Box<dyn VimAny>,
        ];

        let carnivore_behaviors = polymorphism::demonstrate_carnivore_operations(zoo);

        // Only carnivores should be processed (2 out of 5)
        assert_eq!(carnivore_behaviors.len(), 2);
        assert!(carnivore_behaviors[0].contains("Simba"));
        assert!(carnivore_behaviors[0].contains("hunting"));
        assert!(carnivore_behaviors[1].contains("Wolf"));
        assert!(carnivore_behaviors[1].contains("hunting"));
    }

    #[test]
    fn test_lion_specific_behavior() {
        let lion = Lion {
            name: "Simba".to_string(),
            habitat: Habitat::Grassland,
            pack_size: 5,
            mane_length: 12.5,
            roar_volume: 110,
            ..Default::default()
        };

        if let Some(mammal) = cast_ref::<Mammal>(&lion) {
            if let Some(carnivore) =  cast_ref::<Carnivore>(mammal) {
                if let Some(lion_ref) = cast_ref::<Lion>(carnivore) {
                    assert_eq!(lion_ref.name, "Simba");
                    assert_eq!(lion_ref.mane_length, 12.5);
                    assert_eq!(lion_ref.roar_volume, 110);
                }
            }
        }
    }
}

