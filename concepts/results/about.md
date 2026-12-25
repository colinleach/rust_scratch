# About

Many languages throw exceptions when something goes wrong.
Rust does not have them: a function that may fail says so in its type, and returns a [`Result`][ref-book-result]:

```rust,ignore
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`T` stands for the type of the value, and `E` for the type of the error.

## Returning a result

The error can have any type.
A `String` is enough for a message to a person, but an [enum][concept-enums] lets the caller tell one problem from another:

```rust
#[derive(Debug, PartialEq)]
enum OrderError {
    Empty,
    TooMany { limit: u32 },
}

fn check_order(cakes: u32) -> Result<u32, OrderError> {
    if cakes == 0 {
        return Err(OrderError::Empty);
    }
    if cakes > 100 {
        return Err(OrderError::TooMany { limit: 100 });
    }
    Ok(cakes)
}

check_order(5); // => Ok(5)
check_order(500); // => Err(TooMany { limit: 100 })
```

If there is nothing to return but success, use the empty tuple: the type is `Result<(), OrderError>`, and the value `Ok(())`.

## Dealing with a result

[`match`][concept-pattern-matching] covers all the cases:

```rust
fn reply(result: &Result<u32, OrderError>) -> String {
    match result {
        Ok(cakes) => format!("{cakes} cakes are on their way"),
        Err(OrderError::Empty) => "What would you like?".to_string(),
        Err(OrderError::TooMany { limit }) => format!("We bake at most {limit}"),
    }
}

reply(&check_order(500)); // => "We bake at most 100"
```

The compiler warns if you ignore a result, so that no error gets lost by accident:

```rust
fn save() -> Result<(), String> {
    Err("disk full".to_string())
}

let _ = save();
```

`let _ =` says that ignoring it is on purpose.

### Methods

[`Result` has many methods][ref-std-result-module], most of which it shares with [`Option`][concept-options]:

```rust
let good: Result<u32, String> = Ok(3);
let bad: Result<u32, String> = Err("no eggs".to_string());
good.is_ok(); // => true
bad.clone().unwrap_or(0); // => 0
bad.clone().ok(); // => None
bad.err(); // => Some("no eggs")
```

`ok` turns a result into an `Option`, and forgets the reason for the failure.
`map`, `map_err` and `and_then` take a [closure][concept-closures]:

```rust
let good: Result<u32, String> = Ok(3);
let bad: Result<u32, String> = Err("no eggs".to_string());
good.map(|cakes| cakes * 2); // => Ok(6)
bad.map_err(|reason| reason.len()); // => Err(7)
```

To pass an error on to the caller, there is a short form, [`?`][concept-error-propagation].

## Parsing

[`parse`][ref-std-parse] turns a string into another type.
The compiler has to know which one, from an annotation or from `::<...>`:

```rust
"42".parse::<u32>(); // => Ok(42)
let price: Result<f64, _> = "2.5".parse();
price; // => Ok(2.5)
"true".parse::<bool>(); // => Ok(true)
```

The `_` lets the compiler work out the type of the error.

`parse` accepts no spaces, so call `trim` first if there may be some:

```rust
" 42".parse::<u32>().is_err(); // => true
" 42".trim().parse::<u32>(); // => Ok(42)
"-1".parse::<u32>().is_err(); // => true
```

You can make your own types work with `parse`, as the [Conversions concept][concept-conversions] shows.

## Results and panics

A [panic][ref-book-panic] stops the program.
It is for mistakes in the program itself, such as a position past the end of a vector, after which going on makes no sense.

A `Result` is for problems that can happen in a correct program: wrong input, a missing file, a network that is down.
The caller decides what to do about them.

`unwrap` and `expect` turn an `Err` into a panic:

```rust
"many".parse::<u32>().expect("a number of cakes"); // Panics: a number of cakes: ParseIntError
```

They have their place in tests, and in small programs where stopping is all you could do.

## Several errors

A function with a `Result` can report only one error.
To report all of them, return a vector of errors, as in `Result<String, Vec<OrderError>>`.

[concept-closures]: https://exercism.org/tracks/rust/concepts/closures
[concept-conversions]: https://exercism.org/tracks/rust/concepts/conversions
[concept-enums]: https://exercism.org/tracks/rust/concepts/enums
[concept-error-propagation]: https://exercism.org/tracks/rust/concepts/error-propagation
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[ref-book-panic]: https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html
[ref-book-result]: https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html
[ref-std-parse]: https://doc.rust-lang.org/std/primitive.str.html#method.parse
[ref-std-result-module]: https://doc.rust-lang.org/std/result/index.html
