# Introduction

## Implementing Iterators

Every iterator has the trait `Iterator`, and you can implement it for a type of your own.
It needs only two things:

- `type Item`, the type of the values;
- the method `next`, which returns the next value in `Some`, or `None` at the end.

The struct holds what the iterator has to remember between two calls:

```rust
struct EvenNumbers {
    current: u32,
}

impl EvenNumbers {
    fn new() -> Self {
        Self { current: 0 }
    }
}

impl Iterator for EvenNumbers {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        let value = self.current;
        self.current += 2;
        Some(value)
    }
}

let mut numbers = EvenNumbers::new();
numbers.next(); // => Some(0)
numbers.next(); // => Some(2)
```

`Self::Item` stands for the type chosen above it.

`next` first keeps the value to return, and then prepares the one after it.

### The other methods come for free

The trait has a default for all its other methods, which call `next`.
So `map`, `filter`, `zip`, `sum` and the rest work for your type, and so does a `for` loop.
Here, `take(4)` gives only the first four values:

```rust
let doubled: Vec<u32> = EvenNumbers::new().map(|n| n * 2).take(4).collect();
doubled; // => [0, 4, 8, 12]
for number in EvenNumbers::new().take(2) {
    println!("{number}");
}
// => 0
// => 2
```

### Endless iterators

`EvenNumbers` never returns `None`, so it has no end.
That is fine, since a value is worked out only when it is asked for.
But `collect` or `sum` would never finish, so cut the series off first:

- `take(n)` gives only the first `n` values;
- `take_while(f)` gives the values before the first one for which the closure returns `false`.
  The closure gets a reference to the value.

```rust
let small: Vec<u32> = EvenNumbers::new().take_while(|n| *n < 7).collect();
small; // => [0, 2, 4, 6]
```

### Iterators that end

If `next` can return `None`, the series ends there:

```rust
struct Stairs {
    left: u32,
}

impl Iterator for Stairs {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        Some("step".to_string())
    }
}

Stairs { left: 3 }.count(); // => 3
```
