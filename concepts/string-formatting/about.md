# About

## Values in text

[`format!`][ref-std-format] makes a `String` from a text with values in braces:

```rust
let name = "Ferris";
let age = 11;
format!("{name} is {age} years old"); // => "Ferris is 11 years old"
```

Only a name can go in the braces.
Other expressions go after the text, and empty braces are filled in order:

```rust
let age = 11;
format!("{} now, and {} next year", age, age + 1); // => "11 now, and 12 next year"
```

```rust
let age = 11;
format!("Next year: {age + 1}"); // Error: invalid format string
```

An expression can also get a name, or be used by its number, if it is needed more than once:

```rust
let age = 11;
format!("{next}, yes, {next}", next = age + 1); // => "12, yes, 12"
format!("{0}-{1}-{0}", "a", "b"); // => "a-b-a"
```

The `!` shows that `format!` is a *macro*, not a function, as the [Macros concept][concept-macros] explains.
It is checked when the program is compiled, so a missing value is a compile error:

```rust
let text = format!("{} and {}", 1); // Error: 2 positional arguments in format string, but there is 1 argument
```

To get a brace in the text, write it twice:

```rust
format!("{{{}}}", 5); // => "{5}"
```

## Width and alignment

After the name, or in empty braces, a colon starts the [description of the format][ref-std-fmt].

A number sets the smallest [width][ref-std-fmt-width].
Without an [alignment][ref-std-fmt-fill], text goes to the left, and numbers to the right.
`<`, `^` and `>` choose the left, the middle or the right:

```rust
format!("{:6}|{:6}|", "fig", 42); // => "fig   |    42|"
format!("{:>6}|{:^6}|{:<6}|", "fig", "fig", 42); // => "   fig| fig  |42    |"
```

The width is counted in characters, and longer values are shown in full.

A character in front of the alignment is used in place of spaces:

```rust
format!("{:.<10}{:.>5}", "Tea", 2); // => "Tea...........2"
```

`0` in front of the width fills up a number with zeros, after its sign:

```rust
format!("{:05} {:05}", 42, -42); // => "00042 -0042"
```

## Precision

A dot and a number set the [number of digits][ref-std-fmt-precision] after the decimal point.
The value is rounded:

```rust
let price = 2.456;
format!("{price:.2}"); // => "2.46"
format!("{price:8.1}|"); // => "     2.5|"
```

On a string, the precision is the largest number of characters to show.

Without a precision, a floating-point number is shown with as many digits as it needs, and `1.0` becomes `1`.

The width and the precision can come from a variable, whose name is followed by `$`:

```rust
let width = 8;
format!("{:>width$}|", "fig"); // => "     fig|"
```

## Other forms

| Format  | Meaning                      | Example for 42 |
| ------- | ---------------------------- | -------------- |
| `{:+}`  | always show the sign         | `+42`          |
| `{:b}`  | binary                       | `101010`       |
| `{:x}`  | hexadecimal                  | `2a`           |
| `{:#x}` | hexadecimal, with its prefix | `0x2a`         |
| `{:?}`  | *debug* format               | `42`           |

`{:?}` shows a value the way a programmer would write it, with quotes around text.
It works on many types that `{}` cannot show, and this syllabus uses it for the results after `// =>`.

```rust
let name = "Ferris";
format!("{name} {name:?}"); // => "Ferris \"Ferris\""
```

There is no format for thousands separators.

## Printing

[`println!`][ref-std-println] shows the text in the terminal, with a line break after it, and `print!` without one.
They take the same formats:

```rust
println!("{:>5}", 42); // => 42
```

`eprintln!` does the same, but for error messages, and `dbg!` shows an expression together with its value.

When a test fails, its result also shows what your code printed, both on the Exercism website and with `cargo test`.
For tests that pass, the output is hidden.

## Panic messages

`todo!`, `panic!` and `assert!` take a text with values in the same way, which is how the `todo!` in the exercises shows its arguments.

[concept-macros]: https://exercism.org/tracks/rust/concepts/macros
[ref-std-fmt]: https://doc.rust-lang.org/std/fmt/index.html
[ref-std-fmt-fill]: https://doc.rust-lang.org/std/fmt/index.html#fillalignment
[ref-std-fmt-precision]: https://doc.rust-lang.org/std/fmt/index.html#precision
[ref-std-fmt-width]: https://doc.rust-lang.org/std/fmt/index.html#width
[ref-std-format]: https://doc.rust-lang.org/std/macro.format.html
[ref-std-println]: https://doc.rust-lang.org/std/macro.println.html
