# How to Fit an Elephant in a Rusty Refrigerator

This repository contains the source code and examples for the presentation "How to Fit an Elephant in a Rusty Refrigerator: Conquering a 7,000-Type API" delivered at the October 2025 conference.

## Project Structure

```
├── Domain Model.md                    # Domain model documentation
├── key data type polymorhism traits.md  # Java polymorphism traits analysis
├── preso.md                          # Presentation outline
├── enum_polymorphism/                # Main demonstration project
│   ├── src/
│   │   ├── lib.rs                    # 4 core polymorphism operations
│   │   └── model.rs                  # Tree-structured enum hierarchy
│   └── README.md                     # Detailed project documentation
└── Cargo.toml                        # Workspace configuration
```

## Key Concepts Demonstrated

### 1. Tree-Structured Enum Hierarchy
- **Animal** (root) → **Mammal** → **Carnivore/Herbivore** → **Lion**
- Each level has specific properties and behaviors
- Maintains type safety while enabling polymorphic operations

### 2. Four Core Polymorphism Operations
1. **Upcasting**: Automatic conversion to parent types
2. **Runtime Type Identification**: Pattern matching and type checking
3. **Downcasting**: Safe extraction of specific variants
4. **Polymorphic Collections**: Uniform processing of different types

### 3. Flat JSON Serialization
- Embedded discriminator field (`type`)
- Clean, readable format for API integration
- Example: `{"type":"Lion","name":"Simba","habitat":"Grassland","pack_size":5,"mane_length":12.5,"roar_volume":110}`

## Running the Code

```bash
# Run all tests
cargo test --package enum_polymorphism

# Run specific test with output
cargo test --package enum_polymorphism test_all_types_serialization -- --nocapture

# Build the project
cargo build
```

## Speaker

**Kiril Karaatanasov**  
With 27 years in software engineering, from R&D leadership to architecting APIs at scale. At VMware (now Broadcom), modernized SOAP-to-JSON for vCenter's API and authored VMware's internal REST standard (2016). Currently obsessed with taming legacy APIs in Rust—slashing compile times by 90%.

## License

This project is for educational and presentation purposes.

## Related Resources

- [Rust Enum Documentation](https://doc.rust-lang.org/book/ch06-00-enums.html)
- [Serde Serialization Guide](https://serde.rs/)
- [Rust Pattern Matching](https://doc.rust-lang.org/book/ch18-00-patterns.html)
