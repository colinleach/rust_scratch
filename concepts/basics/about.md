# About

[Rust][wiki-rust] is a compiled, statically typed language, whose version 1.0 was released in 2015.
It is known for programs that are fast and use little memory, and for a compiler that finds many mistakes before a program runs.

In this syllabus, `// => ` after a line of code shows its value.

## Functions

[`fn`][ref-book-functions] defines a function:

```rust
fn area(width: i32, height: i32) -> i32 {
    width * height
}
```

- Each parameter has a name, a colon and a type.
  Unlike in Python and JavaScript, the types are compulsory.
- The type of the result goes after `->`.
- The body goes between braces.

To call a function, write its name, then its arguments in parentheses.
Every argument must be there, in the right order:

```rust
area(3, 4); // => 12
```

```rust
area(3); // Error: this function takes 2 arguments but 1 argument was supplied
```

The order of the definitions in a file does not matter: a function can call another one that is defined further down.

## Expressions and statements

An [*expression*][ref-book-expressions] is a piece of code that has a value, such as `42`, `width * height` or `area(3, 4)`.
A *statement* does something, but has no value: a line with `let` is one, and so is an expression with a semicolon after it.

The body of a function is a series of statements, and may end with an expression, without a semicolon.
The value of that expression is the function's result.

A semicolon there is a common mistake:

```rust
fn broken_area(width: i32, height: i32) -> i32 {
    width * height; // Error: mismatched types
}
```

The rest of the compiler's message helps:

```text
error[E0308]: mismatched types
 |
 | fn broken_area(width: i32, height: i32) -> i32 {
 |    -----------                             ^^^ expected `i32`, found `()`
 |    |
 |    implicitly returns `()` as its body has no tail or `return` expression
 |     width * height; // Error: mismatched types
 |                   - help: remove this semicolon to return this value
```

`()`, called *unit*, is the value of a function that has nothing to return.
The [Tuples concept][concept-tuples] says more about it.

`return` exists too, and leaves the function at once.
Rust programmers use it only to leave a function early, not on the last line.

## Names for values

[`let`][ref-book-variables] gives a name to a value, which is called a *binding*:

```rust
fn framed_area(width: i32, height: i32, border: i32) -> i32 {
    let outer_width = width + 2 * border;
    let outer_height = height + 2 * border;
    outer_width * outer_height
}

framed_area(3, 4, 1); // => 30
```

The name exists from there to the end of the block, the code between the nearest pair of braces.

A binding cannot be changed:

```rust
let border = 2;
border = 3; // Error: cannot assign twice to immutable variable `border`
```

The [Loops concept][concept-loops] introduces `let mut`, for values that have to change.

A second `let` with the same name is allowed.
It makes a new binding, which hides the first one:

```rust
let border = 2;
let border = border + 1;
border; // => 3
```

This is called *shadowing*.

The compiler warns about a name that is never used, since that is often a mistake.
A warning does not stop the program from running.

### Constants

A value that is fixed for the whole program can be a [constant][ref-book-constants], defined outside any function:

```rust
const TILES_PER_BOX: i32 = 12;

fn tiles(boxes: i32) -> i32 {
    boxes * TILES_PER_BOX
}

tiles(3); // => 36
```

The type of a constant is compulsory, and by convention its name is in capital letters.

## Types

The types of parameters, results and constants have to be written.
Inside a function they rarely do, thanks to [type inference][wiki-type-inference]: the compiler works out the type of a binding from its value and from how it is used.

You can write the type if you want to:

```rust
let border: i32 = 2;
```

This never converts a value.
If the types differ, the program does not compile:

```rust
let border: i32 = 2.5; // Error: mismatched types
```

## Integers

`i32` is a type of whole numbers: the `i` stands for *integer*, and it takes up 32 bits.
It is what the compiler chooses for a whole number when nothing else settles the type.
Underscores make long numbers easier to read, as in `1_000_000`.

| Operator | Meaning        | Example | Result |
| -------- | -------------- | ------- | ------ |
| `+`      | addition       | `2 + 3` | 5      |
| `-`      | subtraction    | `2 - 3` | -1     |
| `*`      | multiplication | `2 * 3` | 6      |

Multiplication comes before addition and subtraction, and parentheses change the [order][ref-reference-precedence]:

```rust
2 + 3 * 4; // => 14
(2 + 3) * 4; // => 20
```

The [Numbers concept][concept-numbers] covers division, the other integer types, and numbers with a fractional part.

## Comments

A [comment][ref-book-comments] starts with `//`, and goes on to the end of the line:

```rust
// The number of tiles along
// the longer wall.
let tiles = 12; // tiles, not meters
```

`/*` and `*/` go around a longer comment, but most Rust code uses `//` on every line instead.

A comment that starts with `///` is a *documentation comment*.
It describes the item below it, and tools turn it into web pages, such as those of the [standard library][ref-std-index]:

```rust
/// Returns the area of a rectangle.
fn rectangle_area(width: i32, height: i32) -> i32 {
    width * height
}
```

## Names and layout

By convention, functions and bindings are named in [snake_case][wiki-snake-case], as in `framed_area`.
The compiler warns about names that break the convention.

It ignores indentation and line breaks.
Most Rust programmers indent by four spaces, and let the tool [`rustfmt`][ref-book-rustfmt] lay out their code, with the command `cargo fmt`.

## The exercise files

Your solution goes in `src/lib.rs`, and the tests are in a file in the directory `tests`.
The tests are separate code, so they can use only what your file marks with `pub`, which is short for *public*.
Your file may define other functions as well, without `pub`, and they stay private to it.
The [Testing concept][concept-testing] explains how tests are written, and how to write your own.

The file `Cargo.toml` describes the project to Cargo, Rust's build tool.
Few exercises need any change there.

The body of each function in an exercise is a placeholder:

```rust
pub fn perimeter(width: i32, height: i32) -> i32 {
    todo!("return the perimeter of a {width} by {height} rectangle")
}

perimeter(3, 4); // Panics: not yet implemented: return the perimeter of a 3 by 4 rectangle
```

[`todo!`][ref-std-todo] stops the program with an error, which is called a *panic*.
It fits any result type, so the file compiles before you have written every function.

The `!` shows that `todo!` is a *macro*, not a function.
Macros are called in much the same way, but can do things that functions cannot, such as filling in the `{width}` in the text.
The [Macros concept][concept-macros] shows how they work.

[concept-loops]: https://exercism.org/tracks/rust/concepts/loops
[concept-macros]: https://exercism.org/tracks/rust/concepts/macros
[concept-numbers]: https://exercism.org/tracks/rust/concepts/numbers
[concept-testing]: https://exercism.org/tracks/rust/concepts/testing
[concept-tuples]: https://exercism.org/tracks/rust/concepts/tuples
[ref-book-comments]: https://doc.rust-lang.org/book/ch03-04-comments.html
[ref-book-constants]: https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html#declaring-constants
[ref-book-expressions]: https://doc.rust-lang.org/book/ch03-03-how-functions-work.html#statements-and-expressions
[ref-book-functions]: https://doc.rust-lang.org/book/ch03-03-how-functions-work.html
[ref-book-rustfmt]: https://doc.rust-lang.org/book/appendix-04-useful-development-tools.html
[ref-book-variables]: https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html
[ref-reference-precedence]: https://doc.rust-lang.org/reference/expressions.html#expression-precedence
[ref-std-index]: https://doc.rust-lang.org/std/
[ref-std-todo]: https://doc.rust-lang.org/std/macro.todo.html
[wiki-rust]: https://en.wikipedia.org/wiki/Rust_(programming_language)
[wiki-snake-case]: https://en.wikipedia.org/wiki/Snake_case
[wiki-type-inference]: https://en.wikipedia.org/wiki/Type_inference
