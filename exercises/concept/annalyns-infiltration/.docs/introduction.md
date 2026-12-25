# Introduction

## Booleans

The type `bool` has two values, `true` and `false`, always in lower case.

Three operators work on them:

| Operator | Meaning | Result                                |
| -------- | ------- | ------------------------------------- |
| `!`      | not     | the opposite value                    |
| `&&`     | and     | `true` if both sides are `true`       |
| `\|\|`   | or      | `true` if at least one side is `true` |

```rust
!true; // => false
true && false; // => false
true || false; // => true
```

`!` goes directly in front of its value.

Functions can take and return booleans, like any other type:

```rust
fn is_boat_safe(is_stormy: bool, is_in_harbor: bool) -> bool {
    !is_stormy || is_in_harbor
}

is_boat_safe(true, true); // => true
is_boat_safe(true, false); // => false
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

When an expression gets long, `let` can give names to its parts:

```rust
fn can_go_sailing(is_stormy: bool, has_boat: bool, has_ticket: bool) -> bool {
    let has_own_way = has_boat && !is_stormy;
    has_own_way || has_ticket
}

can_go_sailing(true, true, false); // => false
```
