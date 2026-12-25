# Hints

## General

- The [Strings concept][concept-strings] shows the most useful methods, and how to join strings.
- The standard library has a page with [all the methods][ref-std-str] of `&str`.
- If the compiler says "expected `String`, found `&str`", look at `to_string`.

## 1. Get the log level from a log line

- There are only three levels, so you can test for each of them in turn.
- A method can tell you whether a string [starts with][ref-std-starts-with] some text.
- Include the brackets in what you look for.

## 2. Get the message from a log line

- If the compiler says "expected `&str`, found `String`", you have made new text, for instance with `replace`.
  This function has to return a part of the line instead.
- The message is the part of the line after the level, two brackets and a colon.
- The position at which it starts depends on the length of the level, which you can find with the function from task 1.
- Another method removes the spaces and line breaks at both ends.

## 3. Reformat a log line

- Get the two parts with your first two functions.
- There is a method that changes text to [lower case][ref-std-lowercase].
- The first of the strings that you join with `+` has to be a `String`.
  The others have to be of type `&str`.

## 4. Convert to the short format

- Choose the text for the number and the colon first, depending on the level.
- `==` compares two strings.

[concept-strings]: https://exercism.org/tracks/rust/concepts/strings
[ref-std-lowercase]: https://doc.rust-lang.org/std/primitive.str.html#method.to_lowercase
[ref-std-starts-with]: https://doc.rust-lang.org/std/primitive.str.html#method.starts_with
[ref-std-str]: https://doc.rust-lang.org/std/primitive.str.html
