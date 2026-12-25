# Introduction

Every exercise on this track comes with tests, and you can write your own.

A test is a function without parameters, marked with `#[test]`.
It passes, unless it panics:

```rust,ignore
#[test]
fn doubles_a_number() {
    assert_eq!(double(4), 8);
}
```

The command `cargo test` runs all the tests.

## Assertions

Three macros check something, and panic if it is wrong:

- `assert_eq!(a, b)` checks that two values are equal, and shows both if they are not;
- `assert_ne!(a, b)` checks that they differ;
- `assert!(condition)` checks that something is true.

```rust
assert_eq!(2 + 2, 5); // Panics: assertion `left == right` failed
```

## Tests that are skipped

On this track, all tests but the first have the line `#[ignore]`.
`cargo test` skips them, so that you can solve one after the other: delete the line to turn on the next test.
The command `cargo test -- --include-ignored` runs them all.

## Where to put them

Small tests go into the same file as the code, in a module of their own:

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

`#[cfg(test)]` means that the module is compiled only for testing.
`use super::*;` brings in everything from the module around it.
