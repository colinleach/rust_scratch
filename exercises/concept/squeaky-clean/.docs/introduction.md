# Introduction

## Chars

A `char` is a single character, written between single quotes: `'a'`, `'7'`, `'?'`, `'é'` or `'😀'`.

### From a string to its characters

A string has no positions for single characters, so `text[0]` does not compile.
The reason is that characters take from one to four bytes, and a position counts bytes.

Instead, `chars` gives all the characters, one after the other:

```rust
fn count_a(text: &str) -> u32 {
    let mut count = 0;
    for c in text.chars() {
        if c == 'a' {
            count += 1;
        }
    }
    count
}

count_a("banana"); // => 3
```

`chars().count()` gives the number of characters, while `len` gives the number of bytes:

```rust
"café".chars().count(); // => 4
"café".len(); // => 5
```

### Testing characters

A `char` has methods to find out what kind of character it is:

| Method            | `true` for                              |
| ----------------- | --------------------------------------- |
| `is_alphabetic()` | letters of any language                 |
| `is_uppercase()`  | upper-case letters                      |
| `is_lowercase()`  | lower-case letters                      |
| `is_numeric()`    | digits and other characters for numbers |
| `is_whitespace()` | spaces, tabs and line breaks            |

```rust
'é'.is_alphabetic(); // => true
'é'.is_uppercase(); // => false
```

Characters can also be used in patterns, alone or as a range:

```rust
fn kind(c: char) -> &'static str {
    match c {
        '.' | ',' => "punctuation",
        '0'..='9' => "digit",
        c if c.is_alphabetic() => "letter",
        _ => "something else",
    }
}

kind('7'); // => "digit"
kind('é'); // => "letter"
```

### Building a string

`push` adds a `char` to the end of a `String`, and `push_str` adds a `&str`:

```rust
let mut word = String::new();
word.push('R');
word.push_str("ust");
word; // => "Rust"
```

`to_string` turns a single `char` into a `String`.

`to_uppercase` and `to_lowercase` may give more than one character: the German `'ß'` becomes `SS`.
So their result is not a `char`, but `to_string` and `format!` turn it into a `String`:

```rust
'q'.to_uppercase().to_string(); // => "Q"
format!("<{}>", 'Q'.to_lowercase()); // => "<q>"
```

### Characters and numbers

Every character has a number, its code, and `as u32` gives it:

```rust
'a' as u32; // => 97
```
