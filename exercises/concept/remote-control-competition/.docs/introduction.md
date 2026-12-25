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
        format!("Woof! Meals: {}", self.meals)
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
animals[0].sound(); // => "Woof! Meals: 1"
```

A function that only needs to borrow a value takes `&dyn Animal` or `&mut dyn Animal`:

```rust
fn feed_twice(animal: &mut dyn Animal) {
    animal.feed();
    animal.feed();
}

let mut rex = Dog { meals: 0 };
feed_twice(&mut rex);
rex.sound(); // => "Woof! Meals: 2"
```

### Returning different types

A function can choose the type when it runs, and return a box:

```rust
fn adopt(has_garden: bool) -> Box<dyn Animal> {
    if has_garden {
        Box::new(Dog { meals: 0 })
    } else {
        Box::new(Cat)
    }
}

adopt(false).sound(); // => "Meow"
```

With `impl Animal` as the result, all the branches would need to have the same type.
