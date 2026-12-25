# Introduction

## Operator Overloading

`a + b` is a short way to call a method: `a.add(b)`.
The method belongs to the trait `Add`, so a type of your own can have a `+`, too:

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(i32);

impl Add for Meters {
    type Output = Meters;

    fn add(self, other: Meters) -> Meters {
        Meters(self.0 + other.0)
    }
}

Meters(3) + Meters(4); // => Meters(7)
```

`Meters` is a *tuple struct*, whose fields have positions instead of names.
`self.0` is the first of them.

`type Output` is an *associated type*: the trait leaves open what type a sum has, and each implementation says it.

These are the most common operator traits, all of them in `std::ops`:

| Operator | Trait | Method             |
| -------- | ----- | ------------------ |
| `a + b`  | `Add` | `add(self, other)` |
| `a - b`  | `Sub` | `sub(self, other)` |
| `a * b`  | `Mul` | `mul(self, other)` |
| `a / b`  | `Div` | `div(self, other)` |
| `-a`     | `Neg` | `neg(self)`        |

The methods take `self` by value.
Deriving `Copy` lets you use a value again afterwards.
If you have a reference, such as from a loop, put a `*` in front of it.

`+=` has a trait of its own, `AddAssign`.
With `Add` alone, write `total = total + amount`.

### Two different types

The right side can have another type, which goes between `<` and `>`:

```rust
use std::ops::Div;

impl Div<i32> for Meters {
    type Output = Meters;

    fn div(self, parts: i32) -> Meters {
        Meters(self.0 / parts)
    }
}

Meters(15) / 5; // => Meters(3)
```

The result can be of a third type.
Each pair of types needs a block of its own, so `15 / Meters(5)` still does not compile.
