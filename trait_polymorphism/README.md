# Trait-Based Polymorphism Demo

This project demonstrates trait-based polymorphism in Rust, showcasing how to handle deep inheritance hierarchies using traits and dynamic dispatch.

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

### 1. Clean Trait Hierarchy
- **Animal**: Base trait with core animal behaviors
- **Mammal**: Extends Animal with mammal-specific traits  
- **Carnivore/Herbivore**: Specialized behaviors for diet types
- **Concrete Structs**: Lion, Elephant, Dog with `friend` fields for polymorphic relationships

### 2. Four Core Polymorphism Operations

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
Process different types uniformly:
```rust
let animals: Vec<Box<dyn Animal>> = vec![
    Box::new(lion), Box::new(elephant), Box::new(dog)
];
for animal in animals { animal.make_sound(); }
```

### 3. Polymorphic Serialization
- Uses `typetag` for clean JSON serialization of trait objects
- Supports polymorphic `friend` fields
- Maintains type information in JSON with discriminator fields

## Dependencies

- **serde**: Serialization framework
- **serde_json**: JSON support  
- **typetag**: Trait object serialization (replaces complex custom serde code)

## Running the Code

```bash
# Run all tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_polymorphism_operations -- --nocapture

# Test polymorphic serialization
cargo test test_polymorphic_field_serialization -- --nocapture
```

## Example Output

```
=== UPCASTING DEMONSTRATION ===
Successfully upcast 3 animals to Animal trait objects
  - Simba: ROAR! (110dB)
  - Dumbo: Trumpet!
  - Rex: Woof!

=== DOWNCASTING DEMONSTRATION ===
Attempting to downcast Simba...
  ✓ Successfully downcast to Lion! Mane length: 12.5cm
  ↳ As Carnivore: pack size = 5
```

## Key Advantages Over Enums

1. **Open Extension**: Easy to add new types without modifying existing code
2. **Behavior Polymorphism**: Each type can have different implementations
3. **Dynamic Dispatch**: Runtime method resolution
4. **Cross-Trait Casting**: Convert between different trait views of the same object
5. **Rich Type Relationships**: Model complex inheritance hierarchies

## Comparison with enum_polymorphism

| Feature | Traits | Enums |
|---------|---------|-------|
| **Extension** | Open (add new types easily) | Closed (modify enum) |
| **Memory** | Heap allocation + vtable | Stack allocation |
| **Performance** | Dynamic dispatch overhead | Direct match, faster |
| **Serialization** | Complex (needs typetag) | Simple with serde |
| **Type Safety** | Runtime downcasting | Compile-time matching |
| **Use Case** | Deep inheritance, behaviors | Flat variants, data |
