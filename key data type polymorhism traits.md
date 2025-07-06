# Core Data Object Polymorphism Operations

Java has a sophisticated Object Oriented modelling system that covers both data and behaviour. When interacting wiht APIs we are olny interested in the the data modelling traits.

## 1. **Upcasting (Implicit & infallible)**
```java
// Use descendant in place of parent - automatic
Animal animal = new Lion("Simba", Habitat.GRASSLAND, 5, 12.5f, 110);
Mammal mammal = new Carnivore("Wolf", Habitat.FOREST, 8);
```

## 2. **Runtime Type Identification**
```java
// Check exact type
Class<?> clazz = animal.getClass();
if (clazz == Lion.class) {
    // Handle Lion specifically
}

// Check inheritance hierarchy
boolean isCarnivore = animal instanceof Carnivore;
boolean isMammal = animal instanceof Mammal;
```

## 3. **Downcasting (Explicit with Runtime Check)**
```java
// Test type and cast to more concrete class
if (animal instanceof Lion) {
    Lion lion = (Lion) animal;
    System.out.println("Mane length: " + lion.getManeLength());
}

// Modern Java with pattern matching
if (animal instanceof Lion lion) {
    System.out.println("Roar volume: " + lion.getRoarVolume());
}
```

## 4. **Polymorphic Collections**
```java
List<Animal> zoo = Arrays.asList(
    new Lion("Simba", ...),
    new Elephant("Dumbo", ...),
    new Wolf("Grey", ...)
);
```

These operations are fundamental to Java's object-oriented design and represent the challenges we will need to address when translating to Rust's modern type system.