# About

Many languages use `null` for a value that is missing.
Its inventor called it a [billion-dollar mistake][wiki-null], because of all the crashes that it has caused.
Rust has no `null`.
It has an [enum][ref-book-option], which is defined in the standard library like this:

```rust,ignore
enum Option<T> {
    Some(T),
    None,
}
```

`T` stands for any type, as [Generics][concept-generics] explains.
An `Option<u32>` is either `None`, or `Some` with a `u32` in it.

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

A type without `Option` can never be missing, so there is nothing to check.
With `Option`, the compiler makes sure that you do check:

```rust
let total = divide(8, 4) + 1; // Error: cannot add `{integer}` to `Option<u32>`
```

## Looking inside

### `match`

[`match`][concept-pattern-matching] deals with both cases, and can look at two options at the same time:

```rust
fn add(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a + b),
        _ => None,
    }
}

add(Some(1), Some(2)); // => Some(3)
add(Some(1), None); // => None
```

### `if let`

[`if let`][ref-book-if-let] is shorter if only one case matters.
It can have an `else`, and more conditions after `&&`:

```rust
if let Some(cakes) = divide(8, 4) && cakes > 1 {
    println!("{cakes} each"); // => 2 each
} else {
    println!("not enough");
}
```

`while let` repeats a block for as long as the pattern fits:

```rust
let mut scores = vec![7, 2, 9];
while let Some(score) = scores.pop() {
    println!("{score}");
}
// => 9
// => 2
// => 7
```

### `let ... else`

`let ... else` gets the value, or leaves the function or the loop.
It keeps the main path of the code free of nesting:

```rust
fn total_price(price: Option<u32>) -> Option<u32> {
    let Some(price) = price else {
        return None;
    };
    Some(price * 3)
}

total_price(Some(5)); // => Some(15)
```

If a function returns an `Option`, `price?` does the same in one character.
The [Error Propagation concept][concept-error-propagation] covers `?`.

## Methods

The [many methods of `Option`][ref-std-option] save a `match` in common cases.

These get the value out:

```rust
let nothing: Option<u32> = None;
Some(3).unwrap_or(1); // => 3
nothing.unwrap_or(1); // => 1
nothing.unwrap_or_default(); // => 0
```

These turn one option into another:

```rust
let nothing: Option<u32> = None;
Some(3).or(Some(1)); // => Some(3)
nothing.or(Some(1)); // => Some(1)
Some(3).xor(nothing); // => Some(3)
Some(3).zip(Some('a')); // => Some((3, 'a'))
```

These take a function, here a [closure][concept-closures], and call it only if there is a value:

```rust
Some(3).map(|cakes| cakes * 2); // => Some(6)
Some(3).filter(|cakes| *cakes > 5); // => None
Some(3).and_then(|people| divide(12, people)); // => Some(4)
```

`and_then` is for functions that return an `Option` themselves.

`==` compares options, and `None` is less than any `Some`.

## `unwrap` and `expect`

`unwrap` gives the value, and panics if there is none:

```rust
divide(8, 0).unwrap(); // Panics: called `Option::unwrap()` on a `None` value
```

`expect` does the same with a message of your own.
They are fine in tests and quick experiments, or where you know that there is a value.
Say in the message why you know it.

## Options and references

A method that looks at an option inside a struct must not move the value out of it.
`as_ref` turns a `&Option<T>` into an `Option<&T>`, and `as_deref` turns a `&Option<String>` into an `Option<&str>`:

```rust
struct Guest {
    name: String,
    title: Option<String>,
}

fn greeting(guest: &Guest) -> String {
    let title = guest.title.as_deref().unwrap_or("Dear");
    format!("{title} {}", guest.name)
}

let guest = Guest { name: "Ada".to_string(), title: None };
greeting(&guest); // => "Dear Ada"
```

`take` moves the value out of a mutable option, and leaves `None` in its place:

```rust
let mut slot = Some("coat".to_string());
slot.take(); // => Some("coat")
slot; // => None
```

## `Option` or `Result`

`None` does not say why there is no value.
If the caller should know the reason, return a [`Result`][concept-results].

[concept-closures]: https://exercism.org/tracks/rust/concepts/closures
[concept-error-propagation]: https://exercism.org/tracks/rust/concepts/error-propagation
[concept-generics]: https://exercism.org/tracks/rust/concepts/generics
[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[concept-results]: https://exercism.org/tracks/rust/concepts/results
[ref-book-if-let]: https://doc.rust-lang.org/book/ch06-03-if-let.html
[ref-book-option]: https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html#the-option-enum-and-its-advantages-over-null-values
[ref-std-option]: https://doc.rust-lang.org/std/option/enum.Option.html
[wiki-null]: https://en.wikipedia.org/wiki/Null_pointer#History
