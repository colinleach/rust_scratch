# Instructions

In this exercise you will help a developer to clean up the names in a program.
Some of them were written by people with a lot of imagination, and contain characters that cause trouble.

## 1. Find unwanted characters

Complete the function `is_unwanted`.
It takes a character, and returns `true` if it has to be removed from a name.
That goes for whitespace, such as spaces and tabs, and for digits and other characters for numbers, such as `½`.

```rust
is_unwanted(' '); // => true
is_unwanted('b'); // => false
```

## 2. Transform a character

Complete the function `transform`.
It takes a character, and returns the text that replaces it in a clean name:

| Character                                  | Replacement                             |
| ------------------------------------------ | --------------------------------------- |
| a hyphen, `-`                              | an underscore, `_`                      |
| an unwanted character, as in task 1        | nothing, which is an empty string       |
| a lower-case Greek letter, from `α` to `ω` | a question mark, `?`                    |
| an upper-case letter                       | a hyphen, then the letter in lower case |
| any other character                        | the character itself                    |

```rust
transform('-'); // => "_"
transform('7'); // => ""
transform('β'); // => "?"
transform('D'); // => "-d"
transform('b'); // => "b"
```

Upper-case letters come from any language, so `É` becomes `-é`.

## 3. Clean a name

Complete the function `clean`.
It takes a name, and returns it with each of its characters transformed.

```rust
clean("  a2b Cd-ω😀  "); // => "ab-cd_?😀"
```

## 4. Check the length of a name

There is a limit to the length of a name.

Complete the function `fits`.
It takes a name and the limit, and returns `true` if the name has no more characters than that.

```rust
fits("žába", 4); // => true
fits("frog", 3); // => false
```

## 5. Calculate a checksum

To notice if a name is changed by accident, the program stores a number with each name.
It is the sum of the codes of all the characters.

Complete the function `checksum`.
It takes a name, and returns this sum.

```rust
checksum("cat"); // => 312
```

That is 99 + 97 + 116.
