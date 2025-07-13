# Trait-Based Polymorphism Demo

This project demonstrates trait-based polymorphism in Rust, showcasing how to handle deep inheritance hierarchies using traits and dynamic dispatch for **data modeling** (not behaviors).

## Project Structure

- `traits.rs` - Trait definitions with polymorphic data accessors
- `structs.rs` - Concrete implementations (Lion, Elephant, Dog) with data fields
- `casting.rs` - Framework utility functions for type checking and casting
- `operations.rs` - Clean demonstration functions for polymorphism operations  
- `lib.rs` - Main demo runner and tests

## Domain Model

```
Animal (trait)
  ↓
Mammal (trait) 
  ↓
├── Carnivore (trait) ── Lion (struct)
│                    └── Dog (struct)  
└── Herbivore (trait) ── Elephant (struct)
```

## Key Features

### 1. Clean Data-Only Trait Hierarchy
- **Animal**: Base trait with core data access (`name()`, `habitat()`, `get_type_name()`)
- **Mammal**: Provides polymorphic data access (`gestation_period()`)
- **Carnivore/Herbivore**: Specialized data accessors (`pack_size()`, `daily_food_intake()`)
- **Concrete Structs**: Lion, Elephant, Dog with embedded data fields:
  - Data stored as struct fields: `gestation_period`, `pack_size`, `daily_food_intake`
  - Accessible polymorphically through trait methods
  - `friend` fields for polymorphic relationships

### 2. Framework vs Demo Code Separation
- **Framework Code**: Clean trait-based utilities in `casting.rs`
  - `CastTo<T>` trait for polymorphic trait casting
  - `DowncastTo<T>` trait for concrete type downcasting
  - Default implementations for checking (`can_cast_to()`, `can_downcast_to()`)
  - **Comprehensive test suite**: 6 test functions covering all casting scenarios
- **Demo Code**: Clean demonstration functions in `operations.rs` and `lib.rs`
- **No function pollution**: Elegant trait-based API instead of helper functions

### 3. Four Core Polymorphism Operations

#### 1. **Upcasting** 🔄
Automatic conversion from concrete types to trait objects:
```rust
let lion = Lion::new(...);
let animal: Box<dyn Animal> = Box::new(lion); // Automatic upcasting
```

#### 2. **Runtime Type Identification** 🔍
Check types at runtime using `Any`:
```rust
fn get_type_name(animal: &dyn Animal) -> &'static str {
    let any = animal as &dyn Any;
    if any.is::<Lion>() { "Lion" } else { "Unknown" }
}
```

#### 3. **Downcasting** ⬇️
Convert from trait objects back to concrete types (VimAny pattern):
```rust
// Animal -> Any -> Lion -> Carnivore
if let Some(lion) = (animal as &dyn Any).downcast_ref::<Lion>() {
    let carnivore: &dyn Carnivore = lion;
}
```

#### 4. **Polymorphic Collections** 📦
Process different types uniformly using trait accessors:
```rust
// Access mammal data polymorphically 
for mammal in mammals {
    println!("Gestation: {} days", mammal.gestation_period());
}

// Access carnivore data polymorphically
for carnivore in carnivores {
    println!("Pack size: {}", carnivore.pack_size());
}
```

### 4. Polymorphic Serialization
- Uses `typetag` for clean JSON serialization of trait objects
- **Consistent type field**: `#[serde(tag = "type")]` ensures type discriminator appears in both direct struct and trait object serialization
- Supports polymorphic `friend` fields
- Maintains type information in JSON for proper deserialization

## Dependencies

- **serde**: Serialization framework
- **serde_json**: JSON support  
- **typetag**: Trait object serialization (replaces complex custom serde code)

## Running the Code

```bash
# Run the main polymorphism demo
cargo test test_polymorphism_operations -- --nocapture

# Or use the API directly:
use trait_polymorphism::run_polymorphism_demo;
run_polymorphism_demo();

# Test polymorphic serialization
cargo test test_polymorphic_field_serialization -- --nocapture

# Run all tests
cargo test -- --nocapture
```

## Example Usage

```rust
use trait_polymorphism::*;

// Run the complete demo
run_polymorphism_demo();

// Or use individual operations
let animals = demonstrate_upcasting();
demonstrate_type_identification(&animals);
demonstrate_downcasting(&animals);
demonstrate_polymorphic_operations(&animals);

// Use framework trait-based utilities
if CastTo::<dyn Carnivore>::can_cast_to(animal.as_ref()) {
    if let Some(carnivore) = CastTo::<dyn Carnivore>::cast_to(animal.as_ref()) {
        println!("Pack size: {}", carnivore.pack_size());
    }
}

// Downcast to concrete types
if let Some(lion) = DowncastTo::<Lion>::downcast_to(animal.as_ref()) {
    println!("Mane length: {}", lion.mane_length);
}
```

## Example Output

```
=== UPCASTING DEMONSTRATION ===
Successfully upcast 3 animals to Animal trait objects
  - Simba from African Savanna
  - Dumbo from African Grassland  
  - Rex from Human homes

=== DOWNCASTING DEMONSTRATION ===
Attempting to downcast Simba...
  ✓ Successfully downcast to Lion! Mane length: 12.5cm
  ↳ As Carnivore: pack size = 5
```

## Key Advantages Over Enums

1. **Open Extension**: Easy to add new types without modifying existing code
2. **Polymorphic Data Access**: Access data uniformly through trait methods
3. **Dynamic Dispatch**: Runtime method resolution for data accessors
4. **Cross-Trait Casting**: Convert between different trait views of the same object (VimAny pattern)
5. **Rich Type Relationships**: Model complex inheritance hierarchies for data
6. **Clean API**: No need for downcasting - direct polymorphic data access

## Comparison with enum_polymorphism

| Feature | Traits | Enums |
|---------|---------|-------|
| **Extension** | Open (add new types easily) | Closed (modify enum) |
| **Memory** | Heap allocation + vtable | Stack allocation |
| **Performance** | Dynamic dispatch overhead | Direct match, faster |
| **Serialization** | Complex (needs typetag) | Simple with serde |
| **Type Safety** | Runtime downcasting | Compile-time matching |
| **Use Case** | Deep inheritance, behaviors | Flat variants, data |
