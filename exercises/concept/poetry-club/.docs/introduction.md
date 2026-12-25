# Introduction

## Lifetimes

A reference must never be used after its value is gone.
The part of the program in which a reference is valid is called its *lifetime*.
The compiler works out most lifetimes by itself.

### A reference from one argument

If a function takes one reference and returns another, the compiler assumes that the result comes from the argument:

```rust
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

first_word("hello world"); // => "hello"
```

`split_whitespace` is an iterator over the words of a text.
`next` gives the next value of an iterator as an `Option`, which is `None` at the end.

So the result is valid for as long as the argument is.
Nothing is copied: the result is a part of the same text.

### A reference from one of several arguments

With two references, the compiler cannot know which of them the result comes from:

```rust
fn longer(a: &str, b: &str) -> &str { // Error: missing lifetime specifier
    if b.len() > a.len() { b } else { a }
}
```

You have to say it, by giving the lifetime a name.
Such a name starts with a single quote, and is announced between `<` and `>`, like a type parameter:

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

longer("rust", "language"); // => "language"
```

This reads: the result may come from `a` or from `b`, so it is valid only while both of them are.

The name does not change how long anything lives.
It only describes how the references belong together, and the compiler checks that this is true.

If the result can only come from one of the arguments, only that one gets the name:

```rust
fn after<'a>(text: &'a str, start: &str) -> &'a str {
    text.trim_start_matches(start)
}

after("--help", "--"); // => "help"
```

`trim_start_matches` removes a text from the start, as often as it is there.

### References in a struct

A struct with a reference in it needs a named lifetime, too:

```rust
struct Quote<'a> {
    text: &'a str,
}

impl<'a> Quote<'a> {
    fn new(text: &'a str) -> Self {
        Self { text }
    }

    fn first_word(&self) -> &'a str {
        first_word(self.text)
    }
}

let book = "Call me Ishmael.".to_string();
let quote = Quote::new(&book);
quote.first_word(); // => "Call"
```

A `Quote` cannot outlive the text that it refers to.

The method returns a `&'a str`, which comes from the book.
With only `&str`, the result would count as borrowed from the quote, and could not be used after the quote is gone.

### Text that lives for ever

`'static` is a special lifetime: the whole time that the program runs.
Text between quotes in the program has the type `&'static str`.
