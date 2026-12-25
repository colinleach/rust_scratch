# About

A type becomes an [iterator][concept-iterators] by implementing the trait [`Iterator`][ref-std-iterator].
It needs the [method `next`][ref-book-next], and the associated type `Item`, the type of the values:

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

The struct holds the state between two calls, which is why `next` takes `&mut self`.

More than seventy other methods have a [default][concept-traits] that is built on `next`:

```rust
let doubled: Vec<u32> = EvenNumbers::new().map(|n| n * 2).take(4).collect();
doubled; // => [0, 4, 8, 12]
let pairs: Vec<(char, u32)> = "abc".chars().zip(EvenNumbers::new()).collect();
pairs; // => [('a', 0), ('b', 2), ('c', 4)]
```

A `for` loop works, too:

```rust
for number in EvenNumbers::new() {
    if number > 4 {
        break;
    }
    println!("{number}");
}
// => 0
// => 2
// => 4
```

## Endless iterators

An iterator that never returns `None` has no end, which is no problem as long as something else stops.
[`take`][ref-std-take], [`take_while`][ref-std-take-while], `find`, `any` and `zip` with a shorter series all do.
`collect`, `sum`, `count`, `max` and `last` need an end, and so run until the program crashes or is stopped.

With numbers, there is an end after all: a calculation that [overflows][concept-numbers] is a panic while you test.
An iterator can stop there instead, with `checked_add` and `?`:

```rust
struct Doubles {
    current: Option<u8>,
}

impl Iterator for Doubles {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        let value = self.current?;
        self.current = value.checked_mul(2);
        Some(value)
    }
}

Doubles { current: Some(1) }.last(); // => Some(128)
```

## Without a type of your own

For small cases, two functions make an iterator from a [closure][concept-closures].

[`successors`][ref-std-successors] takes the first value, and a closure that works out each value from the one before it:

```rust
use std::iter;

let powers: Vec<u32> = iter::successors(Some(1), |n| Some(n * 3)).take(5).collect();
powers; // => [1, 3, 9, 27, 81]
```

[`from_fn`][ref-std-from-fn] takes a closure that does the job of `next`:

```rust
use std::iter;

let mut count = 3;
let countdown: Vec<u32> = iter::from_fn(|| {
    count -= 1;
    if count > 0 { Some(count) } else { None }
})
.collect();
countdown; // => [2, 1]
```

## Making a collection work with `for`

A collection is not an iterator itself, but can make one.
The trait [`IntoIterator`][ref-std-into-iterator] says how, and a `for` loop calls its method `into_iter`:

```rust
struct Playlist {
    songs: Vec<String>,
}

impl IntoIterator for Playlist {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.songs.into_iter()
    }
}

let playlist = Playlist { songs: vec!["Waterloo".to_string(), "Yesterday".to_string()] };
for song in playlist {
    println!("{song}");
}
// => Waterloo
// => Yesterday
```

To loop over a reference as well, implement it for `&Playlist`, too.

## More speed

`size_hint` tells how many values are left, so that `collect` can reserve the right amount of memory.
Its default says "no idea", which is always correct.

`DoubleEndedIterator` adds `next_back`, and with it the method `rev`.

[concept-closures]: https://exercism.org/tracks/rust/concepts/closures
[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-numbers]: https://exercism.org/tracks/rust/concepts/numbers
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-next]: https://doc.rust-lang.org/book/ch13-02-iterators.html#the-iterator-trait-and-the-next-method
[ref-std-from-fn]: https://doc.rust-lang.org/std/iter/fn.from_fn.html
[ref-std-into-iterator]: https://doc.rust-lang.org/std/iter/trait.IntoIterator.html
[ref-std-iterator]: https://doc.rust-lang.org/std/iter/trait.Iterator.html
[ref-std-successors]: https://doc.rust-lang.org/std/iter/fn.successors.html
[ref-std-take]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.take
[ref-std-take-while]: https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.take_while
