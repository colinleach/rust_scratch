# About

Testing is [built into Rust][ref-book-testing]: the attribute `#[test]` marks a test, and `cargo test` runs them all.

```rust,ignore
#[test]
fn doubles_a_number() {
    assert_eq!(double(4), 8);
}
```

A test passes, unless it panics.

## Assertions

[`assert_eq!`][ref-std-assert-eq] and `assert_ne!` compare two values, and show both if the test fails.
So the values need the [traits][concept-traits] `PartialEq` and `Debug`.
`assert!` checks a condition.

All three take a message as well, with the same arguments as `format!`:

```rust
let total = 7;
assert!(total > 10, "the total is only {total}"); // Panics: the total is only 7
```

Floating-point numbers are rarely equal, so check that the difference is small:

```rust
let sum = 0.1 + 0.2;
sum == 0.3; // => false
assert!((sum - 0.3_f64).abs() < 1e-9);
```

### Panics and errors

A test with `#[should_panic]` passes only if the code panics.
With `expected`, the message has to contain some text:

```rust,ignore
#[test]
#[should_panic(expected = "divide by zero")]
fn division_by_zero() {
    divide(1, 0);
}
```

A test can return a [`Result`][concept-results], and then use [`?`][concept-error-propagation] in place of `unwrap`:

```rust,ignore
#[test]
fn parses_a_number() -> Result<(), std::num::ParseIntError> {
    let number: i32 = "42".parse()?;
    assert_eq!(number, 42);
    Ok(())
}
```

## Unit tests

*Unit tests* check small parts, and are in the same file as the code, in a [module][concept-modules] of their own:

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_zero() {
        assert_eq!(double(0), 0);
    }
}
```

`#[cfg(test)]` leaves the module out of the finished program.
As an inner module, it can also test private functions.

## Integration tests

[*Integration tests*][ref-book-test-organization] are files in the directory `tests/`, next to `src/`.
Each of them is a crate of its own, which uses yours from the outside, and so sees only what is public.
The tests of the exercises on this track are of this kind.

They can use your functions only if there is a library, with a `src/lib.rs`.
This is a good reason to keep `src/main.rs` short.

## Documentation tests

Three slashes start a *doc comment*, which describes the item below it.
The examples in it are [compiled and run][web-rustdoc-tests] by `cargo test`, so they are always up to date:

````rust,ignore
/// Doubles a number.
///
/// ```
/// assert_eq!(my_crate::double(4), 8);
/// ```
pub fn double(number: i32) -> i32 {
    number * 2
}
````

`cargo doc --open` shows the documentation in your browser.

## Running tests

| Command                           | What it does                            |
| --------------------------------- | --------------------------------------- |
| `cargo test`                      | runs all the tests that are not ignored |
| `cargo test double`               | only those with `double` in the name    |
| `cargo test -- --include-ignored` | the ignored ones, too                   |
| `cargo test -- --show-output`     | shows what the tests print              |
| `cargo test -- --test-threads=1`  | one test at a time                      |

What comes after `--` goes to the tests, and not to Cargo.

The tests [run in several threads][ref-book-running-tests], in no fixed order.
So they must not depend on each other, or use the same file.

## Good tests

- Give each test a name that says what should happen.
- Test the edges: an empty list, zero, the largest value, and text with other characters than English letters.
- When you find a mistake, write a test that shows it before you correct it.
- Crates such as [`proptest`][ref-crate-proptest] try many random values, and look for the smallest one that fails.

[concept-error-propagation]: https://exercism.org/tracks/rust/concepts/error-propagation
[concept-modules]: https://exercism.org/tracks/rust/concepts/modules
[concept-results]: https://exercism.org/tracks/rust/concepts/results
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-running-tests]: https://doc.rust-lang.org/book/ch11-02-running-tests.html
[ref-book-test-organization]: https://doc.rust-lang.org/book/ch11-03-test-organization.html
[ref-book-testing]: https://doc.rust-lang.org/book/ch11-00-testing.html
[ref-crate-proptest]: https://docs.rs/proptest/latest/proptest/
[ref-std-assert-eq]: https://doc.rust-lang.org/std/macro.assert_eq.html
[web-rustdoc-tests]: https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html
