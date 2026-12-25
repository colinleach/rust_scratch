# Introduction

## String Formatting

`format!` makes a `String` from a text with values in it.
The name of a value in braces stands for the value:

```rust
let name = "Ferris";
let age = 11;
format!("{name} is {age} years old"); // => "Ferris is 11 years old"
```

Only a name can go in the braces.
Any other expression goes after the text, and empty braces show its place:

```rust
let age = 11;
format!("Next year: {}", age + 1); // => "Next year: 12"
```

The `!` shows that `format!` is a *macro*, which can take any number of arguments.

`\n` in the text starts a new line.

### Choosing the format

After the name, a colon starts the description of the format:

| Format   | Meaning                                    |
| -------- | ------------------------------------------ |
| `{x:6}`  | at least 6 characters wide                 |
| `{x:<6}` | the same, with the value on the left       |
| `{x:>6}` | the same, with the value on the right      |
| `{x:06}` | a number, filled up with zeros on the left |
| `{x:.2}` | 2 digits after the decimal point           |
| `{x:?}`  | as in a program, so text has its quotes    |

```rust
let fruit = "fig";
let price = 2.5;
let code = 42;
format!("{fruit:<6}|"); // => "fig   |"
format!("{fruit:>6}|"); // => "   fig|"
format!("{code:06}"); // => "000042"
format!("{price:.2}"); // => "2.50"
println!("{fruit:?}"); // => "fig"
```

`{x:?}` also works for values that `{x}` cannot show, such as tuples and lists.

A value that is wider than the width is shown in full.

With empty braces it works in the same way, as in `{:06}`.

### Printing

`println!` works like `format!`, but shows the text in the terminal, and returns nothing.
It is useful to find mistakes, since the result of a failed test also shows what your code printed.
