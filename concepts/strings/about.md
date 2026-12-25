# About

A piece of text is called a *string*, and is written between double quotes.

## Two types

- [`&str`][ref-std-str], read "string slice", is text that is only looked at, and belongs to someone else.
  Text written between quotes has this type.
- [`String`][ref-std-string] is text that a program has built, and that it owns.
  It can grow.

The difference is about who [owns][concept-ownership] the text, and the `&` marks a [reference][concept-references].
Those concepts explain the reasons; until then, these rules are enough:

- Take a `&str` as a parameter, unless you want to keep the text.
- Return a `String` if the function makes new text.
- To pass a `String` to a function that takes a `&str`, put an `&` in front of it.
- To get a `String` from a `&str`, call `to_string()`.
  `String::from("text")` does the same.

```rust
fn greet(name: &str) -> String {
    "Hello, ".to_string() + name
}

let author = "ferris".to_uppercase();
greet(&author); // => "Hello, FERRIS"
```

```rust
let author: String = "Ferris"; // Error: expected `String`, found `&str`
```

A function that returns a part of its argument can return a `&str`, without making a copy:

```rust
fn without_brackets(text: &str) -> &str {
    &text[1..text.len() - 1]
}

without_brackets("[one]"); // => "one"
```

In a signature you may also see `&'static str`.
That is a `&str` that is there for as long as the program runs, such as text written between quotes.
The [Lifetimes concept][concept-lifetimes] covers this notation.

## Methods

These methods look at text:

```rust
let title = "The Rust Book";
title.len(); // => 13
title.is_empty(); // => false
title.contains("Rust"); // => true
title.starts_with("The"); // => true
title.ends_with("the"); // => false
```

These make a new `String`:

```rust
let title = "The Rust Book";
title.to_uppercase(); // => "THE RUST BOOK"
title.to_lowercase(); // => "the rust book"
title.replace("Rust", "Phrase"); // => "The Phrase Book"
"ab".repeat(3); // => "ababab"
```

None of them changes the original text.

`trim`, `trim_start` and `trim_end` return a part of the text, without the spaces and line breaks at the ends.
`trim_start_matches` removes some other text, as often as it occurs there:

```rust
"  hello\n".trim(); // => "hello"
"--verbose".trim_start_matches("-"); // => "verbose"
```

Some methods, such as `find` and `strip_prefix`, return an [Option][concept-options], since there may be nothing to find.

## Comparing

`==` compares the text itself, and a `String` can be compared with a `&str`:

```rust
"rust".to_uppercase() == "RUST"; // => true
"Rust" == "rust"; // => false
"apple" < "banana"; // => true
"apple" < "Banana"; // => false
```

`<` goes by the codes of the characters, in which all English capital letters come before the small ones.

## Slicing

A range in square brackets picks out a part of a string, as a `&str`:

```rust
let title = "The Rust Book";
&title[4..8]; // => "Rust"
&title[..3]; // => "The"
&title[9..]; // => "Book"
```

The positions count *bytes*.
Rust stores text as [UTF-8][wiki-utf8], in which English letters, digits and punctuation take one byte each, and other characters up to four.
`len` counts bytes, too:

```rust
"naïve".len(); // => 6
"naïve".chars().count(); // => 5
```

A slice that would cut a character in half is a panic, and so is one that goes past the end:

```rust
let word = "naïve";
&word[0..3]; // Panics: end byte index 3 is not a char boundary
```

So use slices only where you know what the text looks like, or where a position comes from a method such as `find`.
The [Chars concept][concept-chars] shows how to work with single characters.

## Joining

`+` adds a `&str` to the end of a `String`:

```rust
let name = "Ferris";
"Hello, ".to_string() + name + "!"; // => "Hello, Ferris!"
```

Two values of type `&str` cannot be added, since neither of them can grow:

```rust
let greeting = "Hello, " + "Ferris"; // Error: cannot add `&str` to `&str`
```

A `String` stored in a variable that is [`mut`][concept-loops] can grow in place:

```rust
let mut line = String::new();
line.push_str("Hello");
line += "!";
line; // => "Hello!"
```

To mix text and numbers, or more than two or three parts, use [`format!`][concept-string-formatting].

## Special characters

A backslash starts an [*escape*][ref-reference-escapes] in a string:

| Escape   | Meaning                                   |
| -------- | ----------------------------------------- |
| `\n`     | line break                                |
| `\t`     | tab                                       |
| `\"`     | double quote                              |
| `\\`     | backslash                                 |
| `\u{e9}` | the character with this Unicode number: é |

A *raw string* has no escapes, and suits text with many quotes or backslashes.
It starts with `r#"`, and ends with `"#`:

```rust
r#"a "raw" \n string"#; // => "a \"raw\" \\n string"
```

A string can go over several lines.
A backslash at the end of a line leaves out the line break, and the spaces at the start of the next line.

[concept-chars]: https://exercism.org/tracks/rust/concepts/chars
[concept-lifetimes]: https://exercism.org/tracks/rust/concepts/lifetimes
[concept-loops]: https://exercism.org/tracks/rust/concepts/loops
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[concept-references]: https://exercism.org/tracks/rust/concepts/references
[concept-string-formatting]: https://exercism.org/tracks/rust/concepts/string-formatting
[ref-reference-escapes]: https://doc.rust-lang.org/reference/tokens.html#character-and-string-literals
[ref-std-str]: https://doc.rust-lang.org/std/primitive.str.html
[ref-std-string]: https://doc.rust-lang.org/std/string/struct.String.html
[wiki-utf8]: https://en.wikipedia.org/wiki/UTF-8
