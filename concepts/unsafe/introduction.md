# Introduction

The compiler checks that your program never uses memory in a wrong way.
Some programs need things that it cannot check, such as calling a function that is written in C.

For these, there is the keyword `unsafe`.
It means: "I have checked this myself."

```rust
let number = 42;
let pointer = &raw const number;
unsafe { *pointer }; // => 42
```

`pointer` is a *raw pointer*, of type `*const i32`.
It is similar to a reference, but nobody makes sure that there is still a value at its end.
So reading the value needs an `unsafe` block.

The block does not turn off the other checks.
It only allows a few more things, of which these are the most common:

- to read or write through a raw pointer;
- to call a function that is marked as `unsafe`.

If your promise is wrong, anything can happen: a crash, wrong results, or a hole for attackers.

You will hardly ever need `unsafe` in your own programs, and never on this track.
But the standard library is built on it, and offers safe functions on top.
