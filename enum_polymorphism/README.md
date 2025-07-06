# Enum Polymorphism in Rust

This project demonstrates how to implement polymorphism in Rust using a tree-structured enum approach, showcasing the 4 core Java-style polymorphism operations.

## Domain Model

The project uses a 4-level animal hierarchy:

```
Animal (Root)
├── Generic { name }
└── Mammal (Class)
    ├── Generic { name, habitat }
    ├── Carnivore (Order)
    │   ├── Generic { name, habitat, pack_size }
    │   └── Lion (Species) { name, habitat, pack_size, mane_length, roar_volume }
    └── Herbivore (Order)
        └── Generic { name, habitat, grazing_hours }
```

## Tree Structure Benefits

Unlike a flat enum approach, this tree structure provides:

1. **Type-Specific Functions**: You can create functions that accept only `Mammal`, `Carnivore`, or `Lion` types
2. **Hierarchical Access**: Use `as_mammal()`, `as_carnivore()`, `as_lion()` methods for safe downcasting
3. **Level-Specific Behavior**: Each level has its own methods (e.g., `Mammal::regulate_temperature()`)

## The 4 Core Polymorphism Operations

### 1. Upcasting (Implicit & Infallible)
```rust
let lion = Animal::new_lion("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110);
let animals: Vec<Animal> = vec![lion]; // Automatic upcasting
```

### 2. Runtime Type Identification
```rust
match animal {
    Animal::Mammal(mammal) => match mammal {
        Mammal::Carnivore(carnivore) => match carnivore {
            Carnivore::Lion(lion) => println!("This is a lion: {}", lion.name),
            _ => println!("This is a carnivore"),
        },
        _ => println!("This is a mammal"),
    },
    _ => println!("This is an animal"),
}
```

### 3. Downcasting (Explicit with Runtime Check)
```rust
if let Some(mammal) = animal.as_mammal() {
    if let Some(carnivore) = mammal.as_carnivore() {
        if let Some(lion) = carnivore.as_lion() {
            println!("Lion roars: {}", lion.roar());
        }
    }
}
```

### 4. Polymorphic Collections
```rust
let zoo: Vec<Animal> = vec![
    Animal::new_lion("Simba".to_string(), Habitat::Grassland, 5, 12.5, 110),
    Animal::new_carnivore("Wolf".to_string(), Habitat::Forest, 8),
    Animal::new_herbivore("Deer".to_string(), Habitat::Forest, 12),
];

// Process all animals uniformly
for animal in &zoo {
    println!("{} lives in {:?}", animal.name(), animal.habitat());
}
```

## Type-Specific Functions

The tree structure allows you to create functions that work with specific levels:

```rust
// Only accepts Mammal type
fn mammal_veterinary_checkup(mammal: &Mammal) -> String {
    format!("Checkup for mammal: {}", mammal.name())
}

// Only accepts Carnivore type
fn carnivore_behavior_study(carnivore: &Carnivore) -> String {
    format!("Studying carnivore: {} with pack size {}", carnivore.name(), carnivore.pack_size())
}

// Only accepts Lion type
fn lion_conservation_program(lion: &Lion) -> String {
    format!("Conservation for lion: {} with mane {} cm", lion.name, lion.mane_length)
}
```

## Running the Code

```bash
# Run all tests
cargo test --package enum_polymorphism

# Run the example
cargo run --package enum_polymorphism --example mammal_operations

# Run example tests
cargo test --package enum_polymorphism --example mammal_operations
```

## Key Features

- **Serialization**: All types support JSON serialization/deserialization via serde
- **Type Safety**: Compile-time guarantees with runtime flexibility
- **Hierarchical Methods**: Each level has appropriate methods (e.g., `Lion::roar()`, `Carnivore::hunt()`)
- **Safe Downcasting**: Optional return types prevent runtime panics
- **Polymorphic Behavior**: Single interface for multiple implementations

## Comparison with Java

| Java Concept | Rust Enum Tree Equivalent |
|-------------|---------------------------|
| `instanceof` | Pattern matching + `is_*()` methods |
| Casting | `as_*()` methods returning `Option` |
| Inheritance | Nested enum variants |
| Virtual methods | Methods on each enum type |
| Polymorphic collections | `Vec<Animal>` with pattern matching |

This approach demonstrates how Rust's enum system can elegantly handle complex polymorphic hierarchies while maintaining type safety and performance.
