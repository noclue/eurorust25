#![allow(dead_code)]

mod as_any;
mod boxed_types;
mod convert;
mod deserialize;
mod dyn_serialize;
mod parent_check;
mod struct_type;
mod structs;
mod traits;
mod vim_any;
mod vim_object_trait;
mod serde_helper;

#[cfg(test)]
mod tests {
    use crate::boxed_types::ValueElements;
    use crate::convert::{CastFrom, CastInto};
    use crate::parent_check::ParentCheck;
    use crate::struct_type::StructType;
    use crate::structs::*;
    use crate::traits::*;
    use crate::vim_any::VimAny;
    use crate::vim_object_trait::VimObjectTrait;
    use std::any::Any;
    use std::collections::HashMap;
    
    /// Test Cat Binary data serialization and deserialization
    #[test]
    fn test_cat_binary_data() {
        let binary_cat = Cat {
            name: "Whiskers".to_string(),
            tricolor: true,
            friend: Some(Box::new(Dog {
                name: "Rex".to_string(),
                breed: "German Shepherd".to_string(),
            })),
            data: Some(vec![0x01, 0x02, 0x03, 0x04]),
        };
        let json = serde_json::to_string(&binary_cat).unwrap();
        assert_eq!(
            json,
            r#"{"_typeName":"Cat","name":"Whiskers","tricolor":true,"friend":{"_typeName":"Dog","name":"Rex","breed":"German Shepherd"},"data":"AQIDBA=="}"#
        );
        let deser_cat: Cat =serde_json::from_str(&json).unwrap();
        assert_eq!(deser_cat.data, Some(vec![0x01, 0x02, 0x03, 0x04]));
        
    }

    /// Test that the `DataObject` is an instance of `DataObject`
    #[test]
    fn test_data_object_instance_of_data_object() {
        let data_object = DataObject {
            extra_fields_: HashMap::new(),
        };
        assert!(<dyn DataObjectTrait>::assignable_from(&data_object));
    }

    /// Test that the `DataObject` is not an instance of `Animal`
    /// because `Animal` is not a parent type of `DataObject`
    #[test]
    fn test_data_object_not_instance_of_animal() {
        let data_object = DataObject {
            extra_fields_: HashMap::new(),
        };
        assert!(!<dyn AnimalTrait>::assignable_from(&data_object));
    }

    /// Test that the `Dog` is an instance of `Animal`
    /// because `Dog` is a child type of `Animal`
    #[test]
    fn test_dog_instance_of_animal() {
        let dog = Dog {
            name: "Rex".to_string(),
            breed: "German Shepherd".to_string(),
        };
        assert!(<dyn AnimalTrait>::assignable_from(&dog));
    }

    /// Test that the `Dog` is not an instance of `Plant`
    #[test]
    fn test_dog_not_instance_of_plant() {
        let dog = Dog {
            name: "Rex".to_string(),
            breed: "German Shepherd".to_string(),
        };
        assert!(!<dyn PlantTrait>::assignable_from(&dog));
    }

    #[test]
    fn test_animal_not_assignable_to_plant() {
        let dog: Box<dyn AnimalTrait> = Box::new(Dog {
            name: "Rex".to_string(),
            breed: "German Shepherd".to_string(),
        });
        let res: Result<Box<dyn PlantTrait>, Box<dyn Any>> = dog.into_box();
        assert!(res.is_err());
        let rescued_dog = res.unwrap_err().downcast::<Dog>().unwrap();
        assert_eq!(rescued_dog.name, "Rex");
    }

    #[test]
    fn test_tree_instance_of_plant() {
        let tree: Box<dyn DataObjectTrait> = Box::new(Tree {
            color: "Green".to_string(),
            height: 10.0,
            data: None,
            type_: None,
            extra_fields_: HashMap::new(),
        });
        let res = <dyn PlantTrait>::from_box(tree);
        assert!(res.is_ok());
        let plant: Box<dyn PlantTrait> = res.unwrap();
        assert_eq!(plant.color(), "Green");
    }

    #[test]
    fn test_apple_serialization() {
        let mut extra_fields_ = HashMap::new();
        extra_fields_.insert("ripe".to_string(), serde_json::Value::from(true));
        let apple = Tree {
            color: "Red".to_string(),
            height: 10.0,
            data: None,
            type_: Some(StructType::Apple),
            extra_fields_,
        };
        let json = serde_json::to_string(&apple).unwrap();
        assert_eq!(
            json,
            r#"{"_typeName":"Apple","color":"Red","height":10.0,"ripe":true}"#
        );
    }

    #[test]
    fn test_tree_deserialization() {
        let json = r#"{"color":"Green","height":10.0}"#;
        let tree: Tree = serde_json::from_str(json).unwrap();
        assert_eq!(tree.color, "Green");
        assert_eq!(tree.height, 10.0);
        assert_eq!(tree.type_, None);
        assert!(tree.extra_fields_.is_empty());
    }

    #[test]
    fn test_apple_deserialization() {
        let json = r#"{"_typeName":"Apple","color":"Red","height":10.0,"ripe":true}"#;
        let apple: Tree = serde_json::from_str(json).unwrap();
        assert_eq!(apple.color, "Red");
        assert_eq!(apple.height, 10.0);
        assert_eq!(apple.extra_fields_["ripe"].as_bool(), Some(true));
        assert_eq!(apple.type_, Some(StructType::Apple));
    }
    
    #[test]
    fn test_apple_deserialize_with_dog_field() {
        let json = r#"{"_typeName":"Apple","color":"Red","height":10.0,"simbiot":{"_typeName":"Dog","name":"Rex","breed":"German Shepherd"}}"#;
        let apple: Tree = serde_json::from_str(json).unwrap();
        assert_eq!(apple.color, "Red");
        assert_eq!(apple.height, 10.0);
        // Deserialize Dog from the simbiot extra field
        let dog: Dog =  serde_json::from_value(apple.extra_fields_["simbiot"].clone()).unwrap();
        assert_eq!(dog.name, "Rex");
        assert_eq!(dog.breed, "German Shepherd");
    }

    #[test]
    fn test_apple_deserialization_into_any() {
        let json = r#"{"color":"Red","height":10.0,"_typeName":"Apple","ripe":true}"#;
        let any: VimAny = serde_json::from_str(json).unwrap();
        let VimAny::Object(ref apple) = any else {
            panic!("Expected an object!");
        };
        let apple = apple.as_any_ref().downcast_ref::<Tree>().unwrap();
        assert_eq!(apple.color, "Red");
        assert_eq!(apple.height, 10.0);
        assert_eq!(apple.extra_fields_["ripe"].as_bool(), Some(true));
        assert_eq!(apple.extra_fields_.len(), 1);

        assert_eq!(apple.type_, Some(StructType::Apple));
    }

    /// Test that Cat can be rendered into JSON with _typeName
    /// discriminator field and other fields intact
    #[test]
    fn test_cat_to_json() {
        let cat = Cat {
            name: "Whiskers".to_string(),
            tricolor: true,
            friend: Some(Box::new(Dog {
                name: "Rex".to_string(),
                breed: "German Shepherd".to_string(),
            })),
            data: None,
        };
        let json = serde_json::to_string(&cat).unwrap();
        assert_eq!(
            json,
            r#"{"_typeName":"Cat","name":"Whiskers","tricolor":true,"friend":{"_typeName":"Dog","name":"Rex","breed":"German Shepherd"}}"#
        );
    }

    #[test]
    fn test_serialize_polymorphic() {
        let cat = Cat {
            name: "Whiskers".to_string(),
            tricolor: true,
            friend: Some(Box::new(Dog {
                name: "Rex".to_string(),
                breed: "German Shepherd".to_string(),
            })),
            data: None,
        };
        let polymorphic: &dyn VimObjectTrait = &cat;
        let json = serde_json::to_string(polymorphic).unwrap();
        assert_eq!(
            json,
            r#"{"_typeName":"Cat","name":"Whiskers","tricolor":true,"friend":{"_typeName":"Dog","name":"Rex","breed":"German Shepherd"}}"#
        );
    }

    // Test ArrayOfCat deserialization
    #[test]
    fn test_array_of_cat_from_json() {
        let json = r#"{"_typeName":"ArrayOfCat","_value":[{"_typeName":"Cat","name":"Whiskers","tricolor":true}]}"#;
        let value: ValueElements = serde_json::from_str(json).unwrap();
        match value {
            ValueElements::ArrayOfCat(cats) => {
                assert_eq!(cats.len(), 1);
                let cat = &cats[0];
                assert_eq!(cat.name, "Whiskers");
                assert_eq!(cat.tricolor, true);
            }
            _ => panic!("Expected ArrayOfCat"),
        }
    }

    // Test ArrayOfAnimal with Cat and Dog deserialization
    #[test]
    fn test_array_of_animal_from_json() {
        let json = r#"{"_typeName":"ArrayOfAnimal","_value":[{"_typeName":"Cat","name":"Whiskers","tricolor":true},{"_typeName":"Dog","name":"Rex","breed":"German Shepherd"}]}"#;
        let value: ValueElements = serde_json::from_str(json).unwrap();
        match value {
            ValueElements::ArrayOfAnimal(animals) => {
                assert_eq!(animals.len(), 2);

                let cat = &animals[0];
                assert_eq!(cat.data_type(), StructType::Cat);
                let cat = cat.as_any_ref().downcast_ref::<Cat>().unwrap();
                assert_eq!(cat.name, "Whiskers");
                assert_eq!(cat.tricolor, true);
                let dog = &animals[1];
                assert_eq!(dog.data_type(), StructType::Dog);
                let dog = dog.as_any_ref().downcast_ref::<Dog>().unwrap();
                assert_eq!(dog.name, "Rex");
                assert_eq!(dog.breed, "German Shepherd");
            }
            _ => panic!("Expected ArrayOfAnimal"),
        }
    }

    #[test]
    fn test_array_of_animal_unknown_type_from_json() {
        let json = r#"{"_typeName":"ArrayOfAnimal","_value":[{"_typeName":"Cat","name":"Whiskers","tricolor":true},{"_typeName":"Whale","name":"Mobby Dick","displacement":9999}]}"#;
        let value: ValueElements = serde_json::from_str(json).unwrap();
        match value {
            ValueElements::ArrayOfAnimal(animals) => {
                assert_eq!(animals.len(), 2);

                let cat = &animals[0];
                assert_eq!(cat.data_type(), StructType::Cat);
                let cat = cat.as_any_ref().downcast_ref::<Cat>().unwrap();
                assert_eq!(cat.name, "Whiskers");
                assert_eq!(cat.tricolor, true);
                let whale = &animals[1];
                assert_eq!(whale.data_type(), StructType::Animal);
                let whale_animal = whale.as_any_ref().downcast_ref::<Animal>().unwrap();
                assert_eq!(whale_animal.name, "Mobby Dick");
                assert_eq!(
                    whale_animal.extra_fields_["displacement"].as_u64(),
                    Some(9999)
                );
            }
            _ => panic!("Expected ArrayOfAnimal"),
        }
    }

    #[test]
    fn test_array_of_animal_unknown_type_fileds_order() {
        let json = r#"{"_typeName":"ArrayOfAnimal","_value":[{"_typeName":"Cat","name":"Whiskers","tricolor":true},{"name":"Mobby Dick","_typeName":"Whale","displacement":9999}]}"#;
        let value: ValueElements = serde_json::from_str(json).unwrap();
        match value {
            ValueElements::ArrayOfAnimal(animals) => {
                assert_eq!(animals.len(), 2);

                let cat = &animals[0];
                assert_eq!(cat.data_type(), StructType::Cat);
                let cat = cat.as_any_ref().downcast_ref::<Cat>().unwrap();
                assert_eq!(cat.name, "Whiskers");
                assert_eq!(cat.tricolor, true);
                let whale = &animals[1];
                assert_eq!(whale.data_type(), StructType::Animal);
                let whale_animal = whale.as_any_ref().downcast_ref::<Animal>().unwrap();
                assert_eq!(whale_animal.name, "Mobby Dick");
                assert_eq!(
                    whale_animal.extra_fields_["displacement"].as_u64(),
                    Some(9999)
                );
            }
            _ => panic!("Expected ArrayOfAnimal"),
        }
    }

    // Test Cat deserialization from JSON
    #[test]
    fn test_cat_from_json() {
        let json = r#"{"_typeName":"Cat","name":"Whiskers","tricolor":true}"#;
        let cat: Cat = serde_json::from_str(json).unwrap();
        assert_eq!(cat.name, "Whiskers");
        assert_eq!(cat.tricolor, true);
    }

    //Deserialize into 'Box<dyn AnimalTrait>' and cast into Cat
    #[test]
    fn test_boxed_cat_from_json() {
        let json: &'static str = r#"{"_typeName":"Cat","name":"Whiskers","tricolor":true}"#;
        let cat: Box<dyn AnimalTrait> = serde_json::from_str(json).unwrap();
        let cat: &Cat = cat.as_any_ref().downcast_ref().unwrap();
        assert_eq!(cat.name, "Whiskers");
        assert_eq!(cat.tricolor, true);
    }

    #[test]
    fn test_boxed_cat_from_unordered_json() {
        let json = r#"{"name":"Whiskers","_typeName":"Cat","tricolor":true}"#;
        let cat: Box<dyn AnimalTrait> = serde_json::from_str(json).unwrap();
        let cat: &Cat = cat.as_any_ref().downcast_ref().unwrap();
        assert_eq!(cat.name, "Whiskers");
        assert_eq!(cat.tricolor, true);
    }

    // Test Whale deserialization from JSON and subsequent serialization
    #[test]
    fn test_whale_from_json() {
        let json = r#"{"_typeName":"Whale","name":"Mobby Dick","displacement":9999}"#;
        let animal: Box<dyn AnimalTrait> = serde_json::from_str(json).unwrap();
        assert_eq!(animal.data_type(), StructType::Animal);
        let whale_animal = animal.as_any_ref().downcast_ref::<Animal>().unwrap();
        assert_eq!(whale_animal.name, "Mobby Dick");
        assert_eq!(
            whale_animal.extra_fields_["displacement"].as_u64(),
            Some(9999)
        );
        // TODO Fix double serialization of the discriminator
        // assertion `left == right` failed
        //      left: "{"_typeName":"Animal","name":"Mobby Dick","displacement":9999,"_typeName":"Whale"}"
        //      right: "{"_typeName":"Whale","name":"Mobby Dick","displacement":9999}"

        // For now any unknown types if re-serialized will loose their extra fields and will be coerced to the parent type
        let json2 = serde_json::to_string(whale_animal).unwrap();
        assert_eq!(json2, r#"{"_typeName":"Animal","name":"Mobby Dick"}"#);
    }

    #[test]
    fn test_any_whale_from_json() {
        // Possibly flaky test. We have no guarantee about the ordering.
        let json = r#"{"_typeName":"Whale","displacement":9999}"#;
        let any: VimAny = serde_json::from_str(json).unwrap();
        let VimAny::Unknown(ref whale) = any else {
            panic!("Expected whale of unknown type!");
        };
        assert_eq!(whale["displacement"].as_u64(), Some(9999));
        // assert_eq!(animal.obj_type_id(), DataType::Animal);
        // let whale_animal = animal.as_any_ref().downcast_ref::<Animal>().unwrap();
        // assert_eq!(whale_animal.name, "Mobby Dick");
        // assert_eq!(whale_animal.extra_fields_["displacement"].as_u64(), Some(9999));
        // TODO Fix double serialization of the discriminator
        // assertion `left == right` failed
        //      left: "{"_typeName":"Animal","name":"Mobby Dick","displacement":9999,"_typeName":"Whale"}"
        //      right: "{"_typeName":"Whale","name":"Mobby Dick","displacement":9999}"
        let json2 = serde_json::to_string(&any).unwrap();
        assert_eq!(json2, json);
    }

    // === Conference Demo Tests ===
    
    fn new_dog() -> Dog {
        Dog { name: "Rex".into(), breed: "Labrador".into() }
    }

    fn new_plant() -> Plant {
        Plant { color: "Green".to_string() }
    }

    fn new_cat() -> Cat {
        Cat { name: "Whiskers".into(), tricolor: true, friend: None, data: None }
    }

    #[test]
    fn test_infallible_assignment_to_parent_refs() {
        let animal: &dyn AnimalTrait = &new_dog(); // Always works
        assert_eq!(animal.name(), "Rex");
    }
    
    #[test]
    fn test_runtime_type_tests_instance_of_assignable_from() {
        assert!(<dyn AnimalTrait>::assignable_from(&new_dog())); // Dog is Animal
        assert!(!<dyn AnimalTrait>::assignable_from(&new_plant())); // Plant is not Animal
    }

    #[test]
    fn test_fallible_narrowing_to_descendant_type() {
        let data_object: &dyn DataObjectTrait = &new_dog();
        let animal: Option<&dyn AnimalTrait> = data_object.into_ref();
        assert!(animal.is_some());
        
        let object: Option<&dyn DataObjectTrait> = animal.unwrap().into_ref();
        assert!(object.is_some());
        
        let plant: Option<&dyn PlantTrait> = data_object.into_ref();
        assert!(plant.is_none());    
    }

    #[test]
    fn test_assign_child_objects_in_parent_vecs() {
        let animals: Vec<Box<dyn AnimalTrait>> = vec![
            Box::new(new_dog()),
            Box::new(new_cat()),
        ];    
        assert_eq!(animals.len(), 2);
        assert_eq!(animals[0].name(), "Rex");
        assert_eq!(animals[1].name(), "Whiskers");
    }

}
