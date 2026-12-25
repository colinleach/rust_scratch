# Introduction

## Strings

A piece of text is called a *string*, and is written between double quotes.

Rust has two types for strings:

- `&str`, read "string slice", is text that is only looked at.
  Text written between quotes has this type.
- `String` is text that was built while the program runs.

For now, treat `&str` as the name of the type, `&` included.
Most functions take a `&str`, and return a `String` if they make new text.

### Methods

Both types have the same methods for looking at text:

```rust
let title = "The Rust Book";
title.len(); // => 13
title.contains("Rust"); // => true
title.starts_with("The"); // => true
```

`len` returns a `usize`, the type of whole number that Rust uses for lengths and positions.

`==` compares two strings, and upper and lower case count as different.

Other methods make new text, as a `String`:

```rust
let title = "The Rust Book";
title.to_uppercase(); // => "THE RUST BOOK"
title.to_lowercase(); // => "the rust book"
title.replace("Rust", "Phrase"); // => "The Phrase Book"
```

`trim` returns a part of the text, as a `&str`, without the spaces and line breaks at both ends:

```rust
"  hello ".trim(); // => "hello"
```

### A part of a string

A range in square brackets picks out a part of a string.
The first character is at position 0, and the end of the range is left out:

```rust
let title = "The Rust Book";
&title[4..8]; // => "Rust"
&title[9..]; // => "Book"
```

The `&` is needed, and the result is again a `&str`.
Only if a method call follows, leave it out, as in `title[4..].to_uppercase()`.
`9..` is a range without an end, which goes on to the end of the text.

The positions count bytes, not characters.
For English letters, digits and punctuation there is no difference.

### Joining strings

`to_string` turns a `&str` into a `String`.
`+` adds a `&str` to the end of a `String`:

```rust
let name = "Ferris";
"Hello, ".to_string() + name + "!"; // => "Hello, Ferris!"
```

The value on the left has to be a `String`, and those that are added must be of type `&str`.
Put an `&` in front of a `String` to add it:

```rust
let loud_name = "Ferris".to_uppercase();
"Hello, ".to_string() + &loud_name; // => "Hello, FERRIS"
```
