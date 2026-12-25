# About

Every [reference][concept-references] has a *lifetime*, the part of the program in which it is valid.
The compiler makes sure that no reference outlives its value:

```rust
let word;
{
    let text = "hello world".to_string();
    word = &text[..5]; // Error: `text` does not live long enough
}
println!("{word}");
```

Inside a function, it works out all the lifetimes itself.
For the signature of a function, it sometimes needs [your help][ref-book-lifetimes].

## Lifetimes in functions

The compiler checks each function by itself, and looks only at the signatures of the functions that it calls.
So a signature has to say which arguments a returned reference may come from:

```rust
fn longer(a: &str, b: &str) -> &str { // Error: missing lifetime specifier
    if b.len() > a.len() { b } else { a }
}
```

A *lifetime parameter* gives the answer.
It is announced like a type parameter, and its name starts with a single quote:

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

longer("rust", "language"); // => "language"
```

The caller may use the result while both arguments are valid, and not after that:

```rust
let first = "a long text".to_string();
let result;
{
    let second = "short".to_string();
    result = longer(&first, &second); // Error: `second` does not live long enough
}
println!("{result}");
```

In this run the result is `first`, but the compiler goes by the signature only.

The names change nothing about how long a value lives.
They describe a relation, which the compiler checks both in the function and at each call.

### Only where it is needed

If the result comes from one of the arguments only, name only that one:

```rust
fn after<'a>(text: &'a str, start: &str) -> &'a str {
    text.trim_start_matches(start)
}

let text = "--help".to_string();
let option = {
    let dashes = "-".repeat(2);
    after(&text, &dashes)
};
option; // => "help"
```

With the same name on both, this would not compile, since `dashes` is gone at the end of the block.

A function cannot return a reference to a value that it has made itself, whatever the lifetimes say.
Return the value, for instance a `String`.

## When you can leave them out

Most signatures need no names, thanks to the rules of [*elision*][ref-book-elision]:

1. Each reference among the parameters gets a lifetime of its own.
2. If there is exactly one of them, the result gets the same.
3. If there is a `&self` or `&mut self`, the result gets the lifetime of `self`.

So `fn first_word(text: &str) -> &str` is short for `fn first_word<'a>(text: &'a str) -> &'a str`.

If the rules give no answer, the compiler asks.
If they give the wrong one, write the lifetimes yourself.

## Lifetimes in structs

A struct that holds a reference needs [a lifetime parameter][ref-book-structs]:

```rust
#[derive(Debug)]
struct Quote<'a> {
    text: &'a str,
}

impl<'a> Quote<'a> {
    fn first_word(&self) -> &'a str {
        self.text.split_whitespace().next().unwrap_or("")
    }
}

let book = "Call me Ishmael.".to_string();
let word = {
    let quote = Quote { text: &book };
    quote.first_word()
};
word; // => "Call"
```

By rule 3, `fn first_word(&self) -> &str` would tie the result to the quote, which ends before the last line.
With `&'a str`, it is tied to the book.

Such structs are good for short jobs, such as looking through a text without copying it.
For values that are kept for a long time, a struct that [owns][concept-ownership] a `String` is much easier to use.

If a method does not need the name, `'_` stands for "some lifetime": `impl Quote<'_>`.

## `'static`

The lifetime `'static` is the whole time that the program runs.
Text between quotes has it, since it is a part of the program:

```rust
let greeting: &'static str = "hello";
```

The compiler sometimes suggests `'static` in an error message.
Mostly the real answer is another one: return a value instead of a reference, or name the right lifetime.

As a bound, `T: 'static` means that the type contains no references that could end earlier.
A `String` fits, although a variable with a `String` does not live for ever.
[Threads][concept-threads] ask for this.

[concept-ownership]: https://exercism.org/tracks/rust/concepts/ownership
[concept-references]: https://exercism.org/tracks/rust/concepts/references
[concept-threads]: https://exercism.org/tracks/rust/concepts/threads
[ref-book-elision]: https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html#lifetime-elision
[ref-book-lifetimes]: https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html
[ref-book-structs]: https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html#in-struct-definitions
