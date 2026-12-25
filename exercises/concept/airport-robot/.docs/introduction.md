# Introduction

## Traits

A *trait* is a list of methods that several types have in common.
It says what these types can do, but not how:

```rust
trait Animal {
    fn name(&self) -> String;

    fn sound(&self) -> String;
}
```

Each method ends with a semicolon instead of a body.

### Implementing a trait

`impl Animal for Dog` makes `Dog` a type with this trait.
It has to define all the methods, with the same parameters and results:

```rust
struct Dog;

impl Animal for Dog {
    fn name(&self) -> String {
        "dog".to_string()
    }

    fn sound(&self) -> String {
        "Woof!".to_string()
    }
}

Dog.sound(); // => "Woof!"
```

`struct Dog;` is a struct without fields, whose only value is written `Dog`.

A struct can also have fields without names, like a tuple.
In such a *tuple struct*, `.0` is the first field:

```rust
struct Meters(i32);

let height = Meters(3);
height.0; // => 3
```

### Functions for every type with a trait

`impl Animal` as the type of a parameter accepts every type that has the trait:

```rust
fn describe(animal: &impl Animal) -> String {
    format!("The {} says: {}", animal.name(), animal.sound())
}

describe(&Dog); // => "The dog says: Woof!"
```

The function can use the methods of the trait, and nothing else.

The longer form names the type.
`T: Animal` is called a *trait bound*, and means "any type `T` that has the trait `Animal`":

```rust
fn describe_all<T: Animal>(animals: &[T]) -> Vec<String> {
    let mut lines = Vec::new();
    for animal in animals {
        lines.push(describe(animal));
    }
    lines
}

describe_all(&[Dog, Dog]).len(); // => 2
```

### Default methods

A method in a trait can have a body.
Types that do not define it themselves get this one:

```rust
trait Greeting {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Cat;

impl Greeting for Cat {
    fn name(&self) -> String {
        "cat".to_string()
    }
}

Cat.greet(); // => "Hello, cat!"
```

An `impl` block that does define `greet` replaces the default.

### Associated types

A trait can leave a type open, and each implementation chooses it.
This is an *associated type*, and `Self::Product` stands for it here:

```rust
trait Shop {
    type Product;

    fn sell(&self) -> Self::Product;
}

struct Bakery;

impl Shop for Bakery {
    type Product = String;

    fn sell(&self) -> Self::Product {
        "bread".to_string()
    }
}

Bakery.sell(); // => "bread"
```

### Implementing a trait for a generic type

An `impl` block can have a bound, too.
This gives the trait to every `Baby<T>` whose `T` has it:

```rust
struct Baby<T> {
    parent: T,
}

impl<T: Animal> Animal for Baby<T> {
    fn name(&self) -> String {
        format!("baby {}", self.parent.name())
    }

    fn sound(&self) -> String {
        self.parent.sound().to_lowercase()
    }
}

describe(&Baby { parent: Dog }); // => "The baby dog says: woof!"
```
