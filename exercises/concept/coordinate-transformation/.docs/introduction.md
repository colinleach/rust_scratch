# Introduction

## Closures

A *closure* is a function without a name, which can be stored in a variable.
Its parameters go between two bars, and the result after them:

```rust
let double = |x| x * 2;
double(4); // => 8

let add = |a: i32, b: i32| a + b;
add(3, 4); // => 7
```

The types can mostly be left out.
A longer body goes in braces, and `||` starts a closure without parameters.
A parameter can be a pattern, such as `(x, y)` for a tuple:

```rust
let swap = |(x, y): (i32, i32)| (y, x);
swap((1, 2)); // => (2, 1)
```

### Using variables from outside

Unlike a function that is defined with `fn`, a closure can use the variables around it.
It is said to *capture* them:

```rust
let bonus = 10;
let with_bonus = |score| score + bonus;
with_bonus(5); // => 15
```

A closure that changes a variable has to be `mut` itself:

```rust
let mut count = 0;
let mut click = || {
    count += 1;
    count
};
click(); // => 1
click(); // => 2
```

### Taking a function as an argument

`impl Fn(i32) -> i32` is the type of a parameter that can be any function or closure with this signature:

```rust
fn twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

twice(|x| x * 3, 2); // => 18
```

There are three kinds:

| Type     | The closure                                            |
| -------- | ------------------------------------------------------ |
| `Fn`     | can be called any number of times, and changes nothing |
| `FnMut`  | may change the variables that it has captured          |
| `FnOnce` | can perhaps be called only once                        |

### Returning a closure

The same type works for the result of a function.
The closure then outlives the function's variables, so it has to take them with it.
`move` in front of the bars does that:

```rust
fn multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * factor
}

let triple = multiplier(3);
triple(5); // => 15
```

With `move` and `impl FnMut`, a closure can keep a value of its own, which changes from call to call:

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
```
