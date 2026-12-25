# Introduction

## References

A function that takes a `String` becomes its owner.
Often it only needs to look at the value, or to change it.
For that, it can *borrow* the value, with a *reference*.

### Shared references

`&` in front of a type makes the type of a *shared reference*, which can read the value.
`&` in front of a value makes such a reference:

```rust
fn is_long(title: &String) -> bool {
    title.len() > 10
}

let title = "Dune".to_string();
is_long(&title); // => false
title; // => "Dune"
```

`title` can still be used after the call, since it has only been lent.

For text, the type `&str` is better than `&String`, since it also accepts text between quotes.
That is what the `&` in `&str` has meant all along: a reference to text that someone else owns.

### Mutable references

`&mut` makes a *mutable reference*, which can also change the value.
The variable has to be `mut`, and the caller has to write `&mut`, too:

```rust
fn add_ending(title: &mut String) {
    title.push_str(" II");
}

let mut title = "Dune".to_string();
add_ending(&mut title);
title; // => "Dune II"
```

This function returns nothing, so it has no `->`.
In its messages, the compiler writes `()` for "nothing".
`push_str` adds text to the end of a `String`.

### Getting to the value

`*` stands for the value that a reference points to.
You need it to change or replace the value, and to compare it with a number.
With a shared reference, arithmetic also works without it:

```rust
fn double(price: &mut u32) {
    *price = *price + *price;
}

let mut price = 12;
double(&mut price);
price; // => 24
```

A method call, such as `title.len()`, needs no `*`, and neither do `format!` and `println!`.

A parameter that is a reference already is passed on as it is, without another `&` or `&mut`:

```rust
fn add_two_endings(title: &mut String) {
    add_ending(title);
    add_ending(title);
}

let mut title = "Dune".to_string();
add_two_endings(&mut title);
title; // => "Dune II II"
```

### The rule

At any one time, a value can have:

- any number of shared references;
- or a single mutable reference, and no others.

So nobody can change a value while somebody else is reading it:

```rust
let mut title = "Dune".to_string();
let first = &title;
let second = &mut title; // Error: cannot borrow `title` as mutable because it is also borrowed as immutable
println!("{first} {second}");
```

The compiler checks this, and also that no reference lives longer than its value.
