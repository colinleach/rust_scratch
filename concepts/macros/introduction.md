# Introduction

Names that end with `!`, such as `println!`, `vec!` and `todo!`, are not functions but *macros*.
A macro is replaced by other code when the program is compiled.

So it can do what a function cannot:

- take any number of arguments, as `vec![1, 2, 3]` does;
- check its arguments when the program is compiled, as `println!` does with the braces;
- work with a piece of code, and not only with its value.

You can define one with `macro_rules!`.
It looks like a `match`, but the patterns are for code:

```rust
macro_rules! double {
    ($number:expr) => {
        2 * $number
    };
}

double!(7); // => 14
```

`$number` is a variable for a piece of code, and `expr` says that this has to be an expression.

`$( ... ),*` matches something any number of times, with commas in between:

```rust
macro_rules! total {
    ($($number:expr),*) => {
        0 $(+ $number)*
    };
}

total!(1, 2, 3); // => 6
total!(); // => 0
```

The call `total!(1, 2, 3)` is replaced by `0 + 1 + 2 + 3`.
In the result, `$(+ $number)*` writes a `+` and the number once for each argument.

You will use macros much more often than write them.
If a function can do the job, write a function.
