# About

## `Ordering`

[`cmp`][ref-std-ord] compares two values, and returns an [`Ordering`][ref-std-ordering], an enum with the variants `Less`, `Equal` and `Greater`:

```rust
3.cmp(&5); // => Less
"pear".cmp("apple"); // => Greater
```

It says how the left value relates to the right one, so `3.cmp(&5)` reads "3 is less than 5".

An ordering has methods of its own:

```rust
use std::cmp::Ordering;

Ordering::Less.reverse(); // => Greater
Ordering::Less.is_lt(); // => true
Ordering::Equal.then(Ordering::Greater); // => Greater
```

`then` and [`then_with`][ref-std-then-with] add a second comparison for the case that the first gives `Equal`.
`then_with` takes a [closure][concept-closures], and works out the second one only if it is needed.

## Sorting

All of these sort a mutable [slice][concept-slices] or vector in place, and return nothing:

```rust
let mut words = vec!["fig", "banana", "kiwi"];
words.sort();
words; // => ["banana", "fig", "kiwi"]
words.sort_by_key(|word| word.len());
words; // => ["fig", "kiwi", "banana"]
words.sort_by(|a, b| b.cmp(a));
words; // => ["kiwi", "fig", "banana"]
```

- `sort` uses the order of the type itself.
- [`sort_by_key`][ref-std-sort-by-key] sorts by a value that a closure works out for each element.
- [`sort_by`][ref-std-sort-by] sorts by any comparison of two elements.

To sort from high to low, exchange `a` and `b`, or put the key into [`Reverse`][ref-std-reverse].
A tuple as the key sorts by several values:

```rust
use std::cmp::Reverse;

let mut people = vec![("Bob", 36), ("Cyd", 41), ("Ada", 36)];
people.sort_by_key(|&(name, age)| (Reverse(age), name));
people; // => [("Cyd", 41), ("Ada", 36), ("Bob", 36)]
```

The key cannot be a reference into the element, so this does not work with a `String` field:

```rust
struct Person {
    name: String,
}

let mut people = vec![Person { name: "Ada".to_string() }];
people.sort_by_key(|person| &person.name); // Error: lifetime may not live long enough
```

Use `sort_by(|a, b| a.name.cmp(&b.name))`, or clone the name.

These methods are *stable*: values that are equal keep the order that they had.
The versions `sort_unstable`, `sort_unstable_by` and `sort_unstable_by_key` do not promise this, and are a little faster.

[Iterators][concept-iterators] have similar methods for the largest and smallest values: `max`, `max_by_key`, `max_by`, `min` and so on.
If several values are the largest, `max` gives the last of them, and `min` gives the first of the smallest.

## The four traits

| Trait        | Allows                                                   |
| ------------ | -------------------------------------------------------- |
| `PartialEq`  | `==` and `!=`                                            |
| `Eq`         | nothing new, but promises that every value equals itself |
| `PartialOrd` | `<`, `<=`, `>`, `>=` and `partial_cmp`                   |
| `Ord`        | `cmp`, `max`, `min`, `clamp` and `sort`                  |

`Ord` needs the three others.

### Deriving them

All four can be [derived][ref-std-ord-derive]:

```rust
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Size {
    Small,
    Medium,
    Large,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
}

Size::Small < Size::Large; // => true
Version { major: 1, minor: 9 } < Version { major: 2, minor: 0 }; // => true
```

- The variants of an enum are ordered as they are written, the smallest first.
- The fields of a struct are compared from top to bottom, until two of them differ.

So the order of the lines in the definition matters.

### Implementing them

If the derived order is not the right one, implement `Ord` by hand, and let `PartialOrd` use it:

```rust
#[derive(Debug, PartialEq, Eq)]
struct Task {
    name: String,
    priority: u32,
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority.cmp(&other.priority).then_with(|| other.name.cmp(&self.name))
    }
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

let tidy = Task { name: "tidy up".to_string(), priority: 1 };
let cook = Task { name: "cook".to_string(), priority: 5 };
tidy < cook; // => true
```

`cmp` should give `Equal` exactly when `==` gives `true`.
Otherwise a sorted collection such as `BTreeMap` behaves in strange ways.
If a type can be sorted in several ways, none of them more natural than the others, do not implement `Ord`, and use `sort_by`.

## Floating-point numbers

`f64` has only [`PartialOrd`][ref-std-partial-ord], because the special value `NaN` is neither less than, equal to, nor greater than any number:

```rust
1.5_f64.partial_cmp(&2.5); // => Some(Less)
f64::NAN.partial_cmp(&1.0); // => None
```

```rust
let mut prices = vec![2.5, 0.5];
prices.sort(); // Error: the trait bound `{float}: Ord` is not satisfied
```

[`total_cmp`][ref-std-total-cmp] is an ordering of all the values, with `NaN` at the ends:

```rust
let mut prices = vec![2.5, 0.5, 1.75];
prices.sort_by(f64::total_cmp);
prices; // => [0.5, 1.75, 2.5]
[2.5, 0.5].into_iter().max_by(f64::total_cmp); // => Some(2.5)
```

[concept-closures]: https://exercism.org/tracks/rust/concepts/closures
[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-slices]: https://exercism.org/tracks/rust/concepts/slices
[ref-std-ord]: https://doc.rust-lang.org/std/cmp/trait.Ord.html
[ref-std-ord-derive]: https://doc.rust-lang.org/std/cmp/trait.Ord.html#derivable
[ref-std-ordering]: https://doc.rust-lang.org/std/cmp/enum.Ordering.html
[ref-std-partial-ord]: https://doc.rust-lang.org/std/cmp/trait.PartialOrd.html
[ref-std-reverse]: https://doc.rust-lang.org/std/cmp/struct.Reverse.html
[ref-std-sort-by]: https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by
[ref-std-sort-by-key]: https://doc.rust-lang.org/std/primitive.slice.html#method.sort_by_key
[ref-std-then-with]: https://doc.rust-lang.org/std/cmp/enum.Ordering.html#method.then_with
[ref-std-total-cmp]: https://doc.rust-lang.org/std/primitive.f64.html#method.total_cmp
