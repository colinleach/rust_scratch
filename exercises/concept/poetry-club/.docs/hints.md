# Hints

## General

- The [Lifetimes concept][concept-lifetimes] explains the names that start with a single quote.
- `String` and `to_string` are not needed anywhere in this exercise.
- If the compiler complains about a lifetime, look at what your function returns: is it a part of the right argument?

## 1. Get the first line

- [`lines`][ref-std-lines] is an iterator over the lines of a text.
- `next` gives the first value of an iterator, if there is one.

## 2. Find the longer line

- Both arguments have the same lifetime `'a`, so either can be returned.

## 3. Find a line with a word

- Only the poem has the lifetime `'a`.
- Go through the lines, and return the first that contains the word.

## 4. Take a couplet

- Call `next` twice on the same iterator.
- [`split_whitespace`][ref-std-split-whitespace] gives the words of a line, and iterators have a method for the last value, [`last`][ref-std-last].
- `last_word` returns a part of the poem, and not of the couplet.

## 5. Enter by the back door

- The types of the function's result and of the words in the vector are the same kind of reference.
- An empty line has no last word.

[concept-lifetimes]: https://exercism.org/tracks/rust/concepts/lifetimes
[ref-std-last]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.last
[ref-std-lines]: https://doc.rust-lang.org/std/primitive.str.html#method.lines
[ref-std-split-whitespace]: https://doc.rust-lang.org/std/primitive.str.html#method.split_whitespace
