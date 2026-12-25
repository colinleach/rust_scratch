# About

## The stack and the heap

A program keeps its data in two parts of [memory][ref-book-heap]:

- The *stack* holds the variables of the functions that are running.
  It is very fast, but the size of each value has to be known when the program is compiled.
- The *heap* holds everything else.
  A program asks for a piece of memory of any size, and gets a pointer to it.

A `String` and a `Vec` keep their contents on the heap, so that they can grow.
A [`Box`][ref-book-box] does the same for any single value.

```rust
let on_the_stack = 5;
let on_the_heap = Box::new(5);
on_the_stack + *on_the_heap; // => 10
```

A box owns its value.
It moves like any value that is not [`Copy`][concept-ownership], and when it is dropped, its value is dropped, too.
There is no cost apart from reserving and freeing the memory.

A single number does not need a box.
There are three good reasons for one.

## Recursive types

A type that contains a value of the same type has [no fixed size][ref-book-recursive]:

```rust
enum Doll { // Error: recursive type `Doll` has infinite size
    Solid,
    Hollow(Doll),
}
```

A box always has the size of a pointer, whatever is in it:

```rust
#[derive(Debug, Clone, PartialEq)]
enum Doll {
    Solid,
    Hollow(Box<Doll>),
}

let large = Doll::Hollow(Box::new(Doll::Hollow(Box::new(Doll::Solid))));
large; // => Hollow(Hollow(Solid))
```

A `Vec<Doll>` inside the type works as well, since a vector keeps its values on the heap.

Functions for such types often [call themselves][wiki-recursion]:

```rust
impl Doll {
    fn count(&self) -> u32 {
        match self {
            Doll::Solid => 1,
            Doll::Hollow(inner) => 1 + inner.count(),
        }
    }
}

large.count(); // => 3
```

Each call needs some space on the stack, so with hundreds of thousands of dolls the program would crash.
A loop that counts them has no such limit, but dropping so long a chain is recursive, too, and can crash in the same way:

```rust
fn count_with_loop(doll: &Doll) -> u32 {
    let mut count = 1;
    let mut current = doll;
    while let Doll::Hollow(inner) = current {
        count += 1;
        current = inner;
    }
    count
}

count_with_loop(&large); // => 3
```

### Structs and trees

In a struct, the box goes into an [`Option`][concept-options], since the chain has to end somewhere:

```rust
struct Tree {
    value: i32,
    left: Option<Box<Tree>>,
    right: Option<Box<Tree>>,
}

fn total(tree: &Option<Box<Tree>>) -> i32 {
    match tree {
        Some(node) => node.value + total(&node.left) + total(&node.right),
        None => 0,
    }
}

let leaf = Tree { value: 3, left: None, right: None };
let root = Tree { value: 4, left: Some(Box::new(leaf)), right: None };
total(&Some(Box::new(root))); // => 7
```

## Large values

Moving a value copies its bytes to the new place.
For a very large struct or array this takes time, while a box moves only its pointer.
Measure first: this is rarely worth it.

## Trait objects

A `Box<dyn Shape>` can hold values of different types that share a trait.
The [Trait Objects concept][concept-trait-objects] covers this.

## Getting to the value

The dot goes through a box, as it does through a reference, so methods and fields need nothing special.
`*` stands for the value itself, and can also move it out of a box that you own:

```rust
let boxed = Box::new("coat".to_string());
let coat: String = *boxed;
coat; // => "coat"
```

Patterns cannot look inside a box, so `Doll::Hollow(Doll::Solid)` does not compile.
Match on the box's value in a second step:

```rust
fn has_one_inside(doll: &Doll) -> bool {
    match doll {
        Doll::Hollow(inner) => **inner == Doll::Solid,
        Doll::Solid => false,
    }
}

has_one_inside(&Doll::Hollow(Box::new(Doll::Solid))); // => true
```

Here `inner` is a `&Box<Doll>`: one `*` is for the reference, and the other for the box.

A `&Box<Doll>` is turned into a `&Doll` where a function needs one, just as `&String` is turned into `&str`.
So take a `&Doll` as a parameter, never a `&Box<Doll>`.

A box has exactly one owner.
For a value with several owners, there is [`Rc`][concept-reference-counting].

[concept-options]: https://exercism.org/tracks/rust/concepts/options
[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[concept-reference-counting]: https://exercism.org/tracks/rust/concepts/reference-counting
[concept-trait-objects]: https://exercism.org/tracks/rust/concepts/trait-objects
[ref-book-box]: https://doc.rust-lang.org/book/ch15-01-box.html
[ref-book-heap]: https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#the-stack-and-the-heap
[ref-book-recursive]: https://doc.rust-lang.org/book/ch15-01-box.html#enabling-recursive-types-with-boxes
[wiki-recursion]: https://en.wikipedia.org/wiki/Recursion_(computer_science)
