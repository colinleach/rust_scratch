# Introduction

## Basics

Rust is a compiled, statically typed language: the compiler checks the type of every value before the program runs.

In this syllabus, `// => ` after a line of code shows its value.

### Functions

`fn` defines a function:

```rust
fn area(width: i32, height: i32) -> i32 {
    width * height
}
```

Each parameter has a name, a colon and a type.
The type of the result goes after `->`.

`i32` is a type of whole number, such as `42` and `-7`.

To call a function, write its name, then its arguments in parentheses:

```rust
area(3, 4); // => 12
```

A function can call any other function in the file, whether it is defined above or below.

### The result of a function

The body of `area` has no `return` and no semicolon.
The last line of a function is an *expression*, a piece of code that has a value, and that value is the function's result.

A semicolon at the end would throw the value away, so the function would have no result.
This does not compile:

```rust
fn broken_area(width: i32, height: i32) -> i32 {
    width * height; // Error: mismatched types
}
```

If you see this message, look for a semicolon to remove.

### Arithmetic

`+`, `-` and `*` add, subtract and multiply.
Multiplication comes first, and parentheses change the order:

```rust
2 + 3 * 4; // => 14
(2 + 3) * 4; // => 20
```

### Names for values

Inside a function, `let` gives a name to a value, which is called a *binding*.
A line with `let` ends with a semicolon:

```rust
fn framed_area(width: i32, height: i32, border: i32) -> i32 {
    let outer_width = width + 2 * border;
    let outer_height = height + 2 * border;
    outer_width * outer_height
}

framed_area(3, 4, 1); // => 30
```

You do not have to write the type here, since the compiler works it out.

By convention, the names of functions and values are in lower case, with underscores between words.

### Comments

A comment starts with `//`, and goes on to the end of the line:

```rust
// The border goes all the way round.
let border = 2; // in centimeters
```

### The exercise files

You write your code in the file `src/lib.rs`.
To start with, the body of each function is a placeholder:

```rust
pub fn perimeter(width: i32, height: i32) -> i32 {
    todo!("return the perimeter of a {width} by {height} rectangle")
}
```

`todo!` stops the function with an error, and the text in quotes is the message that you see in the test results.
Replace the whole `todo!(...)`, which may take several lines, with your own code.

`pub` makes the function public, so that the tests can call it.
Leave it there.

No test runs until the whole file compiles, so fix any compiler errors first, starting with the first one.
