# About

Passing an error on to the caller is called *propagating* it.
Without help, each step that may fail needs a `match`:

```rust
#[derive(Debug, PartialEq)]
enum OrderError {
    Empty,
    NoNumber,
    NoCake,
}

fn check_amount(amount: u32) -> Result<u32, OrderError> {
    if amount == 0 {
        Err(OrderError::Empty)
    } else {
        Ok(amount)
    }
}

fn long_price(amount: u32) -> Result<u32, OrderError> {
    let amount = match check_amount(amount) {
        Ok(amount) => amount,
        Err(error) => return Err(error),
    };
    Ok(amount * 4)
}

long_price(0); // => Err(Empty)
```

The [operator `?`][ref-book-question] does the same:

```rust
fn price(amount: u32) -> Result<u32, OrderError> {
    let amount = check_amount(amount)?;
    Ok(amount * 4)
}

price(5); // => Ok(20)
price(0); // => Err(Empty)
```

Each `?` marks a place where the function may end early, so it is easier to see than an exception.
Since `?` is written after the value, calls can be chained: `open()?.read()?`.

## Where it can be used

`?` needs a function that returns a matching type:

```rust
fn total(amount: u32) -> u32 {
    check_amount(amount)? // Error: the `?` operator can only be used in a function that returns `Result` or `Option`
}
```

The function `main` can return a `Result` as well, such as `Result<(), String>`.
If it returns an `Err`, the program shows the error, and ends with an exit code that signals failure.

## Different types of errors

The error must be of the type that the function returns, or a type that can be converted to it.

### `map_err`

[`map_err`][ref-std-map-err] converts an error by hand, with a [closure][concept-closures]:

```rust
fn parse_amount(text: &str) -> Result<u32, OrderError> {
    let amount = text.parse::<u32>().map_err(|_| OrderError::NoNumber)?;
    check_amount(amount)
}

parse_amount("five"); // => Err(NoNumber)
```

### `From`

`?` converts the error by itself if the new type has an implementation of `From` for the old one:

```rust
use std::num::ParseIntError;

impl From<ParseIntError> for OrderError {
    fn from(_: ParseIntError) -> Self {
        OrderError::NoNumber
    }
}

fn double(text: &str) -> Result<u32, OrderError> {
    Ok(text.parse::<u32>()? * 2)
}

double("4"); // => Ok(8)
double("four"); // => Err(NoNumber)
```

The [Conversions concept][concept-conversions] covers `From`.

### `Box<dyn Error>`

In a program where the errors are only shown to a person, [`Box<dyn Error>`][ref-example-boxed] takes nearly any error, and even a text:

```rust
use std::error::Error;

fn half(text: &str) -> Result<u32, Box<dyn Error>> {
    let number: u32 = text.parse()?;
    if number % 2 == 1 {
        return Err("the number is odd".into());
    }
    Ok(number / 2)
}

half("8").unwrap(); // => 4
println!("{}", half("7").unwrap_err()); // => the number is odd
```

The [Trait Objects concept][concept-trait-objects] explains `dyn`.
The crates `anyhow` and `thiserror` are popular for making errors easier to handle.

## With options

In a function that returns an [`Option`][concept-options], `?` works on an `Option`, and returns `None` at once:

```rust
fn last_price(prices: &[u32]) -> Option<u32> {
    let price = prices.last()?;
    Some(price * 2)
}

last_price(&[]); // => None
```

The two types cannot be mixed, but they can be converted:

- [`ok_or`][ref-std-ok-or] turns an `Option` into a `Result`, with an error in place of `None`;
- `ok` turns a `Result` into an `Option`, and drops the error.

```rust
fn parse_order(text: &str) -> Result<(u32, &str), OrderError> {
    let (amount, cake) = text.split_once(' ').ok_or(OrderError::NoCake)?;
    Ok((parse_amount(amount)?, cake))
}

parse_order("5 brownies"); // => Ok((5, "brownies"))
parse_order("5"); // => Err(NoCake)
```

## Changes made before an error

`?` ends the function, but does not undo anything.
If a function changes something through a [`&mut`][concept-references], do all the checks first, and make the changes at the end.
Then a failure leaves everything as it was.

[concept-closures]: https://exercism.org/tracks/rust/concepts/closures
[concept-conversions]: https://exercism.org/tracks/rust/concepts/conversions
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-references]: https://exercism.org/tracks/rust/concepts/references
[concept-trait-objects]: https://exercism.org/tracks/rust/concepts/trait-objects
[ref-book-question]: https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#a-shortcut-for-propagating-errors-the--operator
[ref-example-boxed]: https://doc.rust-lang.org/rust-by-example/error/multiple_error_types/boxing_errors.html
[ref-std-map-err]: https://doc.rust-lang.org/std/result/enum.Result.html#method.map_err
[ref-std-ok-or]: https://doc.rust-lang.org/std/option/enum.Option.html#method.ok_or
