# Introduction

## Options

Some values may be missing.
Many languages use `null` for this, and a program that forgets to check for it crashes.
Rust has no `null`.
It has the enum `Option` instead, with two variants:

- `Some(value)`, if there is a value;
- `None`, if there is none.

The type names what may be missing: an `Option<u32>` is either `None`, or `Some` with a `u32` in it.
`Some` and `None` can be used without `Option::` in front.

```rust
fn divide(cakes: u32, people: u32) -> Option<u32> {
    if people == 0 {
        None
    } else {
        Some(cakes / people)
    }
}

divide(8, 4); // => Some(2)
divide(8, 0); // => None
```

An `Option<u32>` is not a number, so you cannot calculate with it.
You have to look inside first.

Many functions of the standard library return an `Option`.
For instance, `find` returns the position of some text in a string:

```rust
"cakes".find("k"); // => Some(2)
"cakes".find("z"); // => None
```

### Looking inside

`match` deals with both cases:

```rust
fn describe(share: Option<u32>) -> String {
    match share {
        Some(cakes) => format!("{cakes} each"),
        None => "nobody came".to_string(),
    }
}

describe(divide(8, 4)); // => "2 each"
```

`match` can also look at two options, in a tuple, with patterns such as `(Some(a), Some(b))`.

If only one case matters, `if let` is shorter:

```rust
if let Some(cakes) = divide(8, 4) {
    println!("{cakes} each"); // => 2 each
}
```

`let ... else` gets the value, or leaves the function if there is none.
`return` ends the function at once, with the value after it.
After the `let ... else`, the name can be used in the rest of the function:

```rust
fn price_tag(price: Option<u32>) -> String {
    let Some(price) = price else {
        return "not for sale".to_string();
    };
    format!("{price} euros")
}

price_tag(Some(5)); // => "5 euros"
price_tag(None); // => "not for sale"
```

### Shortcuts

`unwrap_or` gives the value, or the one in parentheses if there is none.
`is_some` and `is_none` only say which case it is:

```rust
divide(8, 0).unwrap_or(1); // => 1
divide(8, 0).is_none(); // => true
```

`unwrap` also gives the value, but stops the program with an error, called a *panic*, if there is none.
So use it only if you are sure that there is a value, or in a short example:

```rust
divide(8, 4).unwrap(); // => 2
```

```rust
divide(8, 0).unwrap(); // Panics: called `Option::unwrap()` on a `None` value
```
