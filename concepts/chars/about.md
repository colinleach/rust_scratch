# About

A [`char`][ref-book-char] is a single character, written between single quotes.
It can be any character of [Unicode][wiki-unicode], which covers nearly all the writing systems of the world, and emojis too.

```rust
let letter = 'é';
let smile = '😀';
let line_break = '\n';
let heart = '\u{2764}';
```

Double quotes make a string, even with one character in it: `'a'` and `"a"` have different types.

## Why strings have no positions

A `char` by itself always takes four bytes, but a string stores its text as [UTF-8][wiki-utf8], in which a character takes from one to four.
So the character at position 3 could only be found by reading all those before it.
Rust does not hide this cost behind square brackets:

```rust
let word = "café";
word[3]; // Error: the type `str` cannot be indexed by `{integer}`
```

[`chars`][ref-std-chars] gives the characters one after the other:

```rust
for c in "café".chars() {
    print!("{c}.");
}
println!();
// => c.a.f.é.
```

`nth` goes to a certain character, and returns an [Option][concept-options], since there may be none:

```rust
"café".chars().nth(3); // => Some('é')
"café".chars().next(); // => Some('c')
"café".chars().count(); // => 4
"café".len(); // => 5
```

If you need to go back and forth, collect the characters into a vector first:

```rust
let letters: Vec<char> = "café".chars().collect();
letters[3]; // => 'é'
```

`char_indices` gives each character together with its position in bytes, which fits the [slices][concept-strings] of a string.
`bytes` gives the bytes, as numbers of type `u8`.

### Characters that people see

What looks like one character may consist of several `char` values, such as a letter and an accent, or a flag:

```rust
"🇨🇭".chars().count(); // => 2
```

The standard library does not deal with this, but the crate [`unicode-segmentation`][ref-crate-graphemes] does.

## Testing characters

These are the most common of [the methods of `char`][ref-std-char]:

| Method              | `true` for                              |
| ------------------- | --------------------------------------- |
| `is_alphabetic()`   | letters of any language                 |
| `is_uppercase()`    | upper-case letters                      |
| `is_lowercase()`    | lower-case letters                      |
| `is_numeric()`      | digits and other characters for numbers |
| `is_alphanumeric()` | alphabetic or numeric characters        |
| `is_whitespace()`   | spaces, tabs and line breaks            |
| `is_ascii_digit()`  | `0` to `9` only                         |

For most of them there is a version for ASCII only, such as `is_ascii_uppercase`, which accepts just `A` to `Z`.

```rust
'½'.is_numeric(); // => true
'½'.is_ascii_digit(); // => false
```

A `char` can also be used in the patterns of [`match`][concept-pattern-matching], alone or as a range such as `'a'..='z'`.
A range goes by the codes, so `'a'..='z'` does not include `'é'`.

## Upper and lower case

`to_uppercase` and [`to_lowercase`][ref-std-char-lowercase] may give more than one character, so their result is not a `char`.
`to_string` and `format!` turn it into a `String`:

```rust
'q'.to_uppercase().to_string(); // => "Q"
'ß'.to_uppercase().to_string(); // => "SS"
```

For English letters, `to_ascii_uppercase` is simpler, since it returns a `char`, and leaves all others as they are:

```rust
'q'.to_ascii_uppercase(); // => 'Q'
'é'.to_ascii_uppercase(); // => 'é'
```

## Building a string

[`push`][ref-std-push] adds a `char` to the end of a `String`, and `push_str` adds a `&str`:

```rust
let mut reversed = String::new();
for c in "Rust".chars().rev() {
    reversed.push(c);
}
reversed; // => "tsuR"
```

`collect` can do the same without a loop, as [Iterators][concept-iterators] shows:

```rust
"Rust".chars().rev().collect::<String>(); // => "tsuR"
```

## Characters and numbers

Every character has a number, its code, and `as` gives it:

```rust
'a' as u32; // => 97
'c' as u32 - 'a' as u32; // => 2
```

The other direction works with `as` only for `u8`, since not every larger number is the code of a character:

```rust
(b'a' + 2) as char; // => 'c'
char::from_u32(0x1F600); // => Some('😀')
```

`b'a'` is a byte, the `u8` with the code of that letter.

For digits, there are methods that go by the value instead of the code:

```rust
'7'.to_digit(10); // => Some(7)
char::from_digit(7, 10); // => Some('7')
```

The `10` is the base.

[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-pattern-matching]: https://exercism.org/tracks/rust/concepts/pattern-matching
[concept-strings]: https://exercism.org/tracks/rust/concepts/strings
[ref-book-char]: https://doc.rust-lang.org/book/ch03-02-data-types.html#the-character-type
[ref-crate-graphemes]: https://docs.rs/unicode-segmentation/
[ref-std-char]: https://doc.rust-lang.org/std/primitive.char.html
[ref-std-char-lowercase]: https://doc.rust-lang.org/std/primitive.char.html#method.to_lowercase
[ref-std-chars]: https://doc.rust-lang.org/std/primitive.str.html#method.chars
[ref-std-push]: https://doc.rust-lang.org/std/string/struct.String.html#method.push
[wiki-unicode]: https://en.wikipedia.org/wiki/Unicode
[wiki-utf8]: https://en.wikipedia.org/wiki/UTF-8
