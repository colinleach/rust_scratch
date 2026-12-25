# Introduction

## Results

A function that may fail returns a `Result`.
It is an enum with two variants:

- `Ok(value)`, if all went well;
- `Err(error)`, if not, with a value that says why.

The type names both: a `Result<u32, String>` is either `Ok` with a `u32`, or `Err` with a `String`.

An `Option` says only that there is no value, while a `Result` also gives the reason.

### Returning a result

The error is often an enum of your own, with a variant for each thing that can go wrong:

```rust
#[derive(Debug, PartialEq)]
enum OrderError {
    Empty,
    TooMany,
}

fn check_order(cakes: u32) -> Result<u32, OrderError> {
    if cakes == 0 {
        return Err(OrderError::Empty);
    }
    if cakes > 100 {
        return Err(OrderError::TooMany);
    }
    Ok(cakes)
}

check_order(5); // => Ok(5)
check_order(500); // => Err(TooMany)
```

`return` leaves the function at the first problem, and `Ok` comes at the end.

### Dealing with a result

As with `Option`, you have to look inside to get at the value.
`match` deals with both cases, and patterns can be nested:

```rust
fn reply(result: &Result<u32, OrderError>) -> String {
    match result {
        Ok(cakes) => format!("{cakes} cakes are on their way"),
        Err(OrderError::Empty) => "What would you like?".to_string(),
        Err(OrderError::TooMany) => "Our oven is too small".to_string(),
    }
}

reply(&check_order(0)); // => "What would you like?"
```

`if let` and `let ... else` work as well, and so do `unwrap_or`, `is_ok` and `is_err`.

`unwrap` gives the value of an `Ok`, and panics if it is an `Err`:

```rust
check_order(5).unwrap(); // => 5
```

```rust
check_order(500).unwrap(); // Panics: called `Result::unwrap()` on an `Err` value: TooMany
```

### Turning text into numbers

`parse` turns a string into another type, which you name between `::<` and `>`.
It returns a `Result`, since the text may not be a number:

```rust
"42".parse::<u32>(); // => Ok(42)
"many".parse::<u32>().is_err(); // => true
"many".parse::<u32>().unwrap_or(1); // => 1
```

In a pattern, `Err(_)` fits any error.
