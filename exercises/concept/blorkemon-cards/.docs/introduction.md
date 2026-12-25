# Introduction

## Ordering

### Comparing two values

The method `cmp` compares two values, and returns an `Ordering`.
It takes a reference to the other value, which text in quotes is already.
This is an enum with three variants:

```rust
3.cmp(&5); // => Less
5.cmp(&5); // => Equal
"pear".cmp("apple"); // => Greater
```

To use their names, bring in the type:

```rust
use std::cmp::Ordering;

fn compare_ages(a: u32, b: u32) -> &'static str {
    match a.cmp(&b) {
        Ordering::Less => "younger",
        Ordering::Equal => "the same age",
        Ordering::Greater => "older",
    }
}

compare_ages(30, 40); // => "younger"
```

`reverse` turns an ordering around.
`then_with` takes a closure with a second comparison, which decides if the first gave `Equal`:

```rust
let first = ("Ada", 36);
let second = ("Ada", 41);
first.0.cmp(second.0).then_with(|| first.1.cmp(&second.1)); // => Less
```

`false` is less than `true`.

### Sorting by a rule

`sort` puts the values of a mutable slice or a vector in order.
`sort_by` takes a closure that compares two of the values:

```rust
let mut words = vec!["fig", "banana", "kiwi"];
words.sort_by(|a, b| b.len().cmp(&a.len()));
words; // => ["banana", "kiwi", "fig"]
```

`b` comes first in this comparison, so the longest word comes first.

`sort_by_key` takes a closure that gives a value to sort by:

```rust
let mut words = vec!["fig", "banana", "kiwi"];
words.sort_by_key(|word| word.len());
words; // => ["fig", "kiwi", "banana"]
```

If the key is a `String` in a struct, use `sort_by`, since the key cannot be a reference into the value.

Values that are equal stay in the order in which they were.

### The order of your own types

Four traits are about comparing:

| Trait        | Allows                                                   |
| ------------ | -------------------------------------------------------- |
| `PartialEq`  | `==` and `!=`                                            |
| `Eq`         | nothing new, but promises that every value equals itself |
| `PartialOrd` | `<`, `<=`, `>` and `>=`                                  |
| `Ord`        | `cmp`, `max`, `min` and `sort`                           |

`Ord` needs the three others, so derive all four:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Size {
    Small,
    Medium,
    Large,
}

Size::Small < Size::Large; // => true
[Size::Medium, Size::Large, Size::Small].iter().max(); // => Some(Large)
```

The variants of an enum are ordered as they are written, the smallest first.
The fields of a struct are compared from top to bottom.

### Floating-point numbers

`f64` has `PartialOrd`, but not `Ord`, because of the special value `NaN`, "not a number", which cannot be compared.
So `sort` does not work, but `f64::total_cmp` does the comparison:

```rust
let mut prices: Vec<f64> = vec![2.5, 0.5, 1.75];
prices.sort_by(|a, b| a.total_cmp(b));
prices; // => [0.5, 1.75, 2.5]
```
