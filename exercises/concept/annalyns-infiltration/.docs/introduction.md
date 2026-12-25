# Introduction

## Booleans

The type `bool` has two values, `true` and `false`, always in lower case.

Three operators work on them:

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

`!` goes directly in front of its value.

Functions can take and return booleans, like any other type:

```rust
fn is_picnic_day(is_dry: bool, is_windy: bool) -> bool {
    is_dry && !is_windy
}

is_picnic_day(true, false); // => true
```

### Order of operations

`!` comes first, then `&&`, then `||`.
Parentheses change the order:

```rust
true || true && false; // => true
(true || true) && false; // => false
!false || true; // => true
!(false || true); // => false
```

When an expression gets long, `let` can give names to its parts.
