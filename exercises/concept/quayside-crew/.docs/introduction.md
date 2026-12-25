# Introduction

## Threads

A *thread* is a part of a program that runs at the same time as the others.
A computer with several processor cores can then finish its work sooner.

### Starting a thread, and waiting for it

`thread::spawn` takes a closure, and runs it in a new thread:

```rust
use std::thread;

let handle = thread::spawn(|| (1..=10).sum::<u32>());
handle.join().unwrap(); // => 55
```

`sum::<u32>()` names the type of the sum, as `parse::<u32>()` does for a number.

`spawn` returns at once, with a *handle*.
`join` waits until the thread has finished, and gives the result of the closure.

That comes in a `Result`, since the thread may have panicked, and `unwrap` gets the value out of it.
`panic!` causes a panic with a message, which ends only its own thread:

```rust
let handle = thread::spawn(|| panic!("something is wrong"));
handle.join().is_err(); // => true
```

### Giving values to a thread

A new thread may run longer than the function that started it.
So the closure is not allowed to borrow local variables:

```rust
let names = vec!["Ada", "Bob"];
let handle = thread::spawn(|| names.len()); // Error: closure may outlive the current function
```

With `move` in front, it takes ownership of the values that it uses:

```rust
let names = vec!["Ada", "Bob"];
let handle = thread::spawn(move || names.len());
handle.join().unwrap(); // => 2
```

For several threads, collect all the handles first, and join them afterwards.
If you join each thread right after starting it, only one of them runs at a time:

```rust
let mut handles = Vec::new();
for number in [3, 4, 5] {
    handles.push(thread::spawn(move || number * number));
}
let mut squares = Vec::new();
for handle in handles {
    squares.push(handle.join().unwrap());
}
squares; // => [9, 16, 25]
```

`for handle in handles` loops over the vector itself, and not over a reference to it.
So it gives the values away one by one, and each of them can move.

The threads may finish in any order, but the results are in the order of the handles.

### Borrowing in a scope

`thread::scope` waits for all its threads before it returns.
So these may borrow, and need no `move`:

```rust
let numbers = vec![1, 2, 3, 4];
let left = &numbers[..2];
let right = &numbers[2..];
let total: i32 = thread::scope(|scope| {
    let first = scope.spawn(|| left.iter().sum::<i32>());
    let second = scope.spawn(|| right.iter().sum::<i32>());
    first.join().unwrap() + second.join().unwrap()
});
total; // => 10
numbers.len(); // => 4
```

### Channels

A *channel* carries values from one thread to another.
It has a sender and a receiver:

```rust
use std::sync::mpsc;

let (sender, receiver) = mpsc::channel();
thread::spawn(move || {
    for number in 1..=3 {
        sender.send(number * 10).unwrap();
    }
});
receiver.iter().sum::<i32>(); // => 60
```

The receiver is an iterator over the values, in the order in which they arrive.
It ends when the sender is gone, which happens here at the end of the thread.

`sender.clone()` makes another sender for the same channel, so that several threads can send values.
Their order can then change from run to run.
The receiver goes on until *all* the senders are gone, and waits for ever if one of them is left.
