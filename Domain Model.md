# Domain Model for Rust Polymorphism Demonstration

## Overview
This domain model demonstrates type polymorphism in Rust using a 4-level animal hierarchy with progressive property complexity and habitat characteristics.

## Object Hierarchy

### Level 1: Root (1 property)
```rust
struct Animal {
    name: String,
}
```
### Level 2: Class (2 properties)
```rust
struct Mammal {
    name: String,
    habitat: Habitat,
}
```
### Level 3: Order - Two Descendants (3 properties each)
```rust
struct Carnivore {
    name: String,
    habitat: Habitat,
    pack_size: u32,
}

struct Herbivore {
    name: String,
    habitat: Habitat,
    grazing_hours: u32,
}
```
### Level 4: Species - Deepest Level (5 properties)
```rust
struct Lion {
    name: String,
    habitat: Habitat,
    pack_size: u32,
    mane_length: f32,
    roar_volume: u32,
}
```
## Enum Type for Characteristics
```rust
#[derive(Debug, Clone)]
enum Habitat {
    Forest,
    Desert,
    Ocean,
    Grassland,
    Mountains,
    Arctic,
}
```
## Design Rationale
* Universally Known: Animal classification follows biological taxonomy
* Culturally Acceptable: Non-controversial, educational domain
* Clear Hierarchy: Animal → Mammal → Carnivore/Herbivore → Lion
* Progressive Complexity: Properties increase naturally (1→2→3→5)
* Multiple Descendants: Mammal branches into Carnivore and Herbivore
* Common Characteristics: Habitat enum applies to all levels, demonstrating shared traits
* Rich Polymorphism: Perfect for traits, dynamic dispatch, and enum variants

This model effectively demonstrates how Rust handles inheritance-like hierarchies while showcasing the enum patterns discussed in the "Conquering a 7,000-Type API" presentation.


