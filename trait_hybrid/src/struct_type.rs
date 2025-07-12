/// List of all VIM structure types used in serialization and type casts.
///
/// Values are sorted such that a parent type and all its children always form a contiguous sequence.
///
/// The enum has several advantages over using Rust [`std::any::TypeId`]:
///
/// 1. Enum is available at compile time and can be used in match statements.
/// 1. Values are sorted in way that allows match statements over branch in the hierarchy to be
/// implemented using jump tables i.e. O(1) complexity.  
/// 1. Parent child relationship can be checked with range check.
/// 1. Values are 32-bit integers that can be efficiently compared.
#[derive(Debug, Copy, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize, Hash, PartialOrd)]
#[repr(u32)]
pub enum StructType {
    DataObject,
    Animal,
    Dog,
    Cat,
    Plant,
    Tree,
    Apple,
}

impl StructType {
    /// Check that `self` is between `other` and `other.last_child`.
    pub fn child_of(self, other: StructType) -> bool {
        if self < other {
            false // Not equals and not a child - false
        } else if other == self {
            true // Equals
        } else {
            match other {
                // Check if the item is at or before the last child of the parent types
                // TODO Benchmark if a full list of the ~3500 types producing jump table works better
                StructType::DataObject => self <= StructType::Tree,
                StructType::Animal => self <= StructType::Cat,
                StructType::Plant => self <= StructType::Tree,
                _ => false, // Others
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    // Test the `child_of` method for various types
    #[test]
    fn test_is_cat_an_animal() {
        assert!(StructType::Cat.child_of(StructType::Animal));
        assert!(!StructType::Animal.child_of(StructType::Dog));
        assert!(!StructType::Cat.child_of(StructType::Tree));
        assert!(!StructType::Cat.child_of(StructType::Dog));
        assert!(StructType::Cat.child_of(StructType::DataObject));
        assert!(!StructType::Tree.child_of(StructType::Cat));
        assert!(!StructType::Plant.child_of(StructType::Animal));
    }
}
