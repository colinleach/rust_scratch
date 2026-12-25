# Introduction

## Trait Objects

All the values in a vector have the same type.
So a `Vec<Dog>` cannot hold a `Cat`, even if both types have the same trait.

A *trait object* solves this.
Its type is written `dyn Animal`, for "some type with the trait `Animal`", which is known only when the program runs:

```rust
trait Animal {
    fn sound(&self) -> String;

    fn feed(&mut self);
}

struct Dog {
    meals: u32,
}

struct Cat;

impl Animal for Dog {
    fn sound(&self) -> String {
        format!("Woof after {} meals", self.meals)
    }

    fn feed(&mut self) {
        self.meals += 1;
    }
}

impl Animal for Cat {
    fn sound(&self) -> String {
        "Meow".to_string()
    }

    fn feed(&mut self) {}
}

let mut animals: Vec<Box<dyn Animal>> = vec![Box::new(Dog { meals: 0 }), Box::new(Cat)];
animals[1].sound(); // => "Meow"
```

The types have different sizes, so a `dyn Animal` is always behind a pointer.
This is mostly a `Box`, which owns the value.

### Using trait objects

You can call the methods of the trait, and nothing else:

```rust
for animal in &mut animals {
    animal.feed();
}
animals[0].sound(); // => "Woof after 1 meals"
```

A function that only needs to borrow a value takes `&dyn Animal` or `&mut dyn Animal`:

```rust
fn feed_twice(animal: &mut dyn Animal) {
    animal.feed();
    animal.feed();
}

let mut rex = Dog { meals: 0 };
feed_twice(&mut rex);
rex.sound(); // => "Woof after 2 meals"
```

From a box, you get such a reference with `as_ref()` or `as_mut()`.

### Returning different types

A function can choose the type when it runs, and return a box:

```rust
fn adopt(kind: &str) -> Option<Box<dyn Animal>> {
    match kind {
        "dog" => Some(Box::new(Dog { meals: 0 })),
        "cat" => Some(Box::new(Cat)),
        _ => None,
    }
}

adopt("cat").is_some(); // => true
```

With `impl Animal` as the result, all the branches would need to have the same type.
