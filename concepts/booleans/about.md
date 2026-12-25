# About

The type [`bool`][ref-book-bool] has two values, `true` and `false`, always in lower case.

## Operators

| Operator | Meaning | Result                                 |
| -------- | ------- | -------------------------------------- |
| `!`      | not     | the opposite value                     |
| `&&`     | and     | `true` if both sides are `true`        |
| `\|\|`   | or      | `true` if at least one side is `true`  |

```rust
!true; // => false
true && false; // => false
true || false; // => true
```

They work only on booleans.
Unlike Python and JavaScript, Rust never treats a number or a text as true or false:

```rust
!0 && true; // Error: mismatched types
```

The names `and`, `or` and `not`, as in Python, do not exist.

## Order of operations

`!` comes first, then `&&`, then `||`, and [parentheses][ref-reference-precedence] change the order:

```rust
true || true && false; // => true
(true || true) && false; // => false
!false || true; // => true
!(false || true); // => false
```

If you have to stop and think about the order, add the parentheses anyway, or give a part of the expression a name with `let`:

```rust
fn can_go_sailing(has_boat: bool, is_calm: bool, is_expert: bool) -> bool {
    let is_safe = is_calm || is_expert;
    has_boat && is_safe
}

can_go_sailing(true, false, true); // => true
```

[De Morgan's laws][wiki-de-morgan] say how to move a `!` in and out of parentheses: `!(a && b)` is the same as `!a || !b`, and `!(a || b)` is the same as `!a && !b`.

## Short-circuit evaluation

`&&` and `||` work out their right side [only if they need it][ref-reference-lazy]:

- if the left side of `&&` is `false`, the result is `false`;
- if the left side of `||` is `true`, the result is `true`.

This is called [short-circuit evaluation][wiki-short-circuit].
It shows when the right side would stop the program:

```rust
fn unfinished() -> bool {
    todo!()
}

false && unfinished(); // => false
true || unfinished(); // => true
```

```rust
true && unfinished(); // Panics: not yet implemented
```

So put a check that is quick, or that protects the other one, on the left.

## Other operators on booleans

`&`, `|` and `^` work on booleans too, though they are used mostly on [the bits of numbers][concept-bitwise-operations].
`&` and `|` always work out both sides.
`^` is *exclusive or*: it is `true` if the two sides differ.

```rust
true ^ true; // => false
true ^ false; // => true
```

## Style

A `bool` is a value like any other, so return it as it is.
There is no need to compare it with `true`, or to choose between `true` and `false` with an [`if`][concept-conditionals].

Names that read like a statement, such as `is_calm` or `has_boat`, make expressions easy to read.

The [standard library][ref-std-bool] has a few functions for `bool`, which are useful with later concepts such as [Options][concept-options].

[concept-bitwise-operations]: https://exercism.org/tracks/rust/concepts/bitwise-operations
[concept-conditionals]: https://exercism.org/tracks/rust/concepts/conditionals
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[ref-book-bool]: https://doc.rust-lang.org/book/ch03-02-data-types.html#the-boolean-type
[ref-reference-lazy]: https://doc.rust-lang.org/reference/expressions/operator-expr.html#lazy-boolean-operators
[ref-reference-precedence]: https://doc.rust-lang.org/reference/expressions.html#expression-precedence
[ref-std-bool]: https://doc.rust-lang.org/std/primitive.bool.html
[wiki-de-morgan]: https://en.wikipedia.org/wiki/De_Morgan%27s_laws
[wiki-short-circuit]: https://en.wikipedia.org/wiki/Short-circuit_evaluation
