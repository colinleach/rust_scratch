# Introduction

## Boxes

### A type that contains itself

Imagine a set of dolls, each of which is either solid, or has a smaller doll inside.
This looks like a type for them:

```rust
enum Doll { // Error: recursive type `Doll` has infinite size
    Solid,
    Hollow(Doll),
}
```

It does not compile.
Rust has to know how much memory a value needs, and a `Doll` with a `Doll` in it, with a `Doll` in it, has no limit.

A `Box` solves this:

```rust
#[derive(Debug, Clone, PartialEq)]
enum Doll {
    Solid,
    Hollow(Box<Doll>),
}
```

A `Box<Doll>` is a pointer: it stores only where the doll is, and always needs the same amount of memory.
The doll itself is in another part of memory, called the *heap*.

A box owns its value, unlike a reference.
When the box is dropped, so is the value.

### Making a box

`Box::new` puts a value in a box:

```rust
let small = Doll::Solid;
let medium = Doll::Hollow(Box::new(small));
let large = Doll::Hollow(Box::new(medium));
large; // => Hollow(Hollow(Solid))
```

`{:?}` shows the value without the box around it.

### Working with the value

A function for such a type often calls itself, which is known as *recursion*.
A method call goes through the box, without any special notation:

```rust
impl Doll {
    fn count(&self) -> u32 {
        match self {
            Doll::Solid => 1,
            Doll::Hollow(inner) => 1 + inner.count(),
        }
    }
}

large.count(); // => 3
```

Each call deals with one doll, and leaves the rest to the next call.
The solid doll ends it.

A method that takes `self` can also be called on a box, and moves the value out of it:

```rust
impl Doll {
    fn paint(self) -> String {
        format!("{self:?}, painted")
    }
}

let boxed = Box::new(Doll::Solid);
boxed.paint(); // => "Solid, painted"
```

`*` takes the value out of a box that you own:

```rust
fn open(doll: Doll) -> Doll {
    match doll {
        Doll::Solid => Doll::Solid,
        Doll::Hollow(inner) => *inner,
    }
}

open(Doll::Hollow(Box::new(Doll::Solid))); // => Solid
```
