# About

A [*closure*][ref-book-closures] is a function without a name, also known as a *lambda* or *anonymous function*.
It is a value, which can be stored in a variable, passed to a function, or returned:

```rust
let double = |x| x * 2;
double(4); // => 8

let describe = |name: &str| {
    let length = name.len();
    format!("{name} has {length} letters")
};
describe("Ada"); // => "Ada has 3 letters"
```

The compiler works out the types from the first use, and then they are fixed:

```rust
let same = |x| x;
same(5);
same("five"); // Error: mismatched types
```

## Capturing

A closure can use the variables around it, which a function defined with `fn` cannot.
It [captures][ref-book-capture] each of them in the least demanding way that works:

- by shared reference, if it only reads the variable;
- by mutable reference, if it changes the variable;
- by value, if it moves the variable somewhere else.

The usual rules of [borrowing][concept-references] apply for as long as the closure is in use:

```rust
let mut count = 0;
let mut click = || count += 1;
click();
println!("{count}"); // Error: cannot borrow `count` as immutable because it is also borrowed as mutable
click();
```

After the last call of `click`, `count` can be used again.

### `move`

`move` makes the closure take all its variables by value.
It then owns them, or a copy of them if they are [`Copy`][concept-ownership]:

```rust
let name = "Ada".to_string();
let greet = move || format!("Hello, {name}!");
greet(); // => "Hello, Ada!"
println!("{name}"); // Error: borrow of moved value: `name`
```

This is needed when the closure lives longer than the variables around it, as when it is returned, or run in another [thread][concept-threads].

## Closures as arguments

Every closure has a type of its own, which cannot be written down.
A parameter names a [trait][concept-traits] instead, which says how the closure can be called:

```rust
fn twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

twice(|x| x * 3, 2); // => 18
```

An ordinary function can be passed as well, by its name:

```rust
fn triple(x: i32) -> i32 {
    x * 3
}

twice(triple, 2); // => 18
```

Many methods of the standard library take closures, such as those of [options][concept-options] and [iterators][concept-iterators]:

```rust
let mut words = vec!["banana", "fig", "apple"];
words.sort_by_key(|word| word.len());
words; // => ["fig", "apple", "banana"]
words.retain(|word| word.contains('a'));
words; // => ["apple", "banana"]
```

### `Fn`, `FnMut` and `FnOnce`

| Trait                      | The closure                        | It can be called    |
| -------------------------- | ---------------------------------- | ------------------- |
| [`Fn`][ref-std-fn]         | only reads what it has captured    | any number of times |
| [`FnMut`][ref-std-fnmut]   | may change what it has captured    | any number of times |
| [`FnOnce`][ref-std-fnonce] | may give away what it has captured | once                |

Every `Fn` is also an `FnMut`, and every `FnMut` is also an `FnOnce`.
So for a parameter, ask for as little as you need: `FnOnce` if you call it once, `FnMut` if you call it several times, and `Fn` if it must not change anything.

A parameter of type `impl FnMut` has to be `mut`:

```rust
fn repeat(times: u32, mut action: impl FnMut()) {
    for _ in 0..times {
        action();
    }
}

let mut total = 0;
repeat(3, || total += 5);
total; // => 15
```

## Returning a closure

[`impl Fn`][ref-example-output] also works for the result of a function, and the closure nearly always needs `move`:

```rust
fn multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor
}

multiplier(3)(5); // => 15
```

```rust
fn wrong_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    |x| x * factor // Error: closure may outlive the current function, but it borrows `factor`
}
```

A closure with a state of its own is an `impl FnMut`:

```rust
fn counter() -> impl FnMut() -> i32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

let mut next = counter();
next(); // => 1
next(); // => 2
let mut other = counter();
other(); // => 1
```

`impl Fn` stands for a single type, but each closure that captures variables has a type of its own.
So a function cannot return one of two such closures, and a vector cannot hold different ones.
Both are possible with `Box<dyn Fn(i32) -> i32>`, as the [Trait Objects concept][concept-trait-objects] explains.

Closures that capture nothing, and ordinary functions, also fit the simpler type `fn(i32) -> i32`, with a small `f`.
So they can be mixed without a box.

[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[concept-references]: https://exercism.org/tracks/rust/concepts/references
[concept-threads]: https://exercism.org/tracks/rust/concepts/threads
[concept-trait-objects]: https://exercism.org/tracks/rust/concepts/trait-objects
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-capture]: https://doc.rust-lang.org/book/ch13-01-closures.html#capturing-references-or-moving-ownership
[ref-book-closures]: https://doc.rust-lang.org/book/ch13-01-closures.html
[ref-example-output]: https://doc.rust-lang.org/rust-by-example/fn/closures/output_parameters.html
[ref-std-fn]: https://doc.rust-lang.org/std/ops/trait.Fn.html
[ref-std-fnmut]: https://doc.rust-lang.org/std/ops/trait.FnMut.html
[ref-std-fnonce]: https://doc.rust-lang.org/std/ops/trait.FnOnce.html
