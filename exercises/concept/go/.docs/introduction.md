# Introduction

## Error Propagation

A function often calls others that may fail, and has nothing better to do with an error than to return it.
With `match`, this gets long.
The operator `?`, written after a `Result`, does it in one character:

- `Ok(value)?` gives the value, and the function goes on;
- `Err(error)?` returns `Err(error)` from the function at once.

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

fn price(amount: u32) -> Result<u32, OrderError> {
    let amount = check_amount(amount)?;
    Ok(amount * 4)
}

price(5); // => Ok(20)
price(0); // => Err(Empty)
```

The function itself has to return a `Result` with the same type of error.
At its end, the value has to be wrapped in `Ok`.

If a function only checks something, it has no value to return.
Its type is then `Result<(), OrderError>`, and success is `Ok(())`.
A line such as `check(cake)?;` calls it, and stops if the check fails.

### Changing the error

An error from the standard library has another type than yours.
`map_err` changes the error, and leaves an `Ok` as it is:

```rust
fn parse_amount(text: &str) -> Result<u32, OrderError> {
    let amount = text.parse::<u32>().map_err(|_| OrderError::NoNumber)?;
    check_amount(amount)
}

parse_amount("5"); // => Ok(5)
parse_amount("five"); // => Err(NoNumber)
```

`|_| OrderError::NoNumber` is a small function without a name, which ignores its argument, the old error, and returns the new one.

`ok_or` turns an `Option` into a `Result`, with an error in place of `None`:

```rust
fn parse_order(text: &str) -> Result<(u32, &str), OrderError> {
    let (amount, cake) = text.split_once(' ').ok_or(OrderError::NoCake)?;
    Ok((parse_amount(amount)?, cake))
}

parse_order("5 brownies"); // => Ok((5, "brownies"))
parse_order("5"); // => Err(NoCake)
```

`split_once` cuts a string in two at the first place where some text occurs, and gives `None` if it does not occur.

### With options

`?` also works on an `Option`, in a function that returns an `Option`.
`None?` returns `None` at once.

For example, `last` gives a reference to the last value of a slice or vector, or `None` if it is empty:

```rust
fn last_price(prices: &[u32]) -> Option<u32> {
    let price = prices.last()?;
    Some(price * 2)
}

last_price(&[3, 4]); // => Some(8)
last_price(&[]); // => None
```
