# Introduction

## Methods

Functions that belong to a type go into an `impl` block for this type:

```rust
struct Jar {
    cookies: u32,
}

impl Jar {
    fn new(cookies: u32) -> Self {
        Self { cookies }
    }

    fn is_empty(&self) -> bool {
        self.cookies == 0
    }

    fn eat(&mut self) {
        if !self.is_empty() {
            self.cookies -= 1;
        }
    }
}
```

`Self`, with a capital letter, is short for the name of the type, here `Jar`.

### Methods

A function whose first parameter is `self` is a *method*, and is called with a dot:

```rust
let mut jar = Jar::new(2);
jar.eat();
jar.is_empty(); // => false
jar.cookies; // => 1
```

`self` stands for the value in front of the dot, and has three forms:

| Parameter   | The method can                              |
| ----------- | ------------------------------------------- |
| `&self`     | read the value                              |
| `&mut self` | also change it                              |
| `self`      | take the value, which moves into the method |

These are the same choices as for any other parameter.
The call looks the same for all of them, since Rust adds the `&` or `&mut`.
For a method with `&mut self`, the variable has to be `mut`.

A method with `self` often returns the value, changed in some way.
`mut` in front of `self` lets the method change the value, which it now owns:

```rust
impl Jar {
    fn refill(mut self) -> Self {
        self.cookies = 20;
        self
    }
}

let jar = Jar::new(0).refill();
jar.cookies; // => 20
```

A type can have several `impl` blocks.

### Associated functions

All the functions in an `impl` block are known as *associated functions*.
One without `self`, such as `new`, is called with the name of the type and `::`, as in `Jar::new(2)`.
It mostly creates a value.

The name `new` has no special meaning, but it is what everybody expects.

### Hiding the fields

The fields of `Jar` are not `pub`, so code in other files could use only those methods that are marked with `pub`.
You can then change the fields later, without breaking that code.
