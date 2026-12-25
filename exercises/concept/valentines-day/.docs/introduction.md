# Introduction

## Enums

An `enum` is a type whose value is exactly one of several *variants*:

```rust
#[derive(Debug, Clone, PartialEq)]
enum Size {
    Small,
    Large,
}
```

A struct has all of its fields; an enum is one of its variants.

The name of a variant goes after the name of the type and `::`:

```rust
let size = Size::Large;
size == Size::Small; // => false
```

`derive` works as for structs.

### Variants with data

Each variant can hold values of its own, which go in parentheses:

```rust
#[derive(Debug, Clone, PartialEq)]
enum Drink {
    Water,
    Tea(String),
    Coffee(Size, u32),
}

let drink = Drink::Coffee(Size::Large, 2);
```

A water has no data, a tea has the name of its flavor, and a coffee has a size and a number of sugars.
All of them are of type `Drink`, so a function can take or return any of them.

### Finding out which variant it is

`match` has an arm for each variant, and its patterns name the data:

```rust
fn describe(drink: &Drink) -> String {
    match drink {
        Drink::Water => "water".to_string(),
        Drink::Tea(flavor) => format!("{flavor} tea"),
        Drink::Coffee(Size::Small, _) => "a small coffee".to_string(),
        Drink::Coffee(Size::Large, sugars) => format!("a large coffee with {sugars} sugars"),
    }
}

describe(&Drink::Tea("mint".to_string())); // => "mint tea"
describe(&Drink::Coffee(Size::Large, 2)); // => "a large coffee with 2 sugars"
```

- Patterns can be nested, as in the last two arms.
- If you match on a reference, the names in the patterns are references, too.
  `sugars` is a `&u32`, so a comparison needs `*sugars > 1`.
- The compiler checks that no variant has been forgotten.
  If you list them all, instead of using `_`, it will remind you when another one is added.
