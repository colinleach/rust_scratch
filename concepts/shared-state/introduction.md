# Introduction

Threads can send each other values through a channel.
Sometimes it is simpler if all of them work on the same value.

## `Mutex`

A `Mutex` protects a value, so that only one thread at a time can use it.
The name is short for "mutual exclusion".

`lock` waits until no other thread uses the value, and then lends it to you:

```rust
use std::sync::Mutex;

let tally = Mutex::new(0);
{
    let mut guard = tally.lock().unwrap();
    *guard += 35;
}
*tally.lock().unwrap(); // => 35
```

The *guard* behaves like a mutable reference.
When it is dropped, the lock is free again.

This is like a `RefCell`, but a second borrower waits, instead of causing a panic.

Threads in a scope can simply borrow the mutex:

```rust
use std::thread;

let tally = Mutex::new(0);
thread::scope(|scope| {
    for weight in [10, 20, 30] {
        let tally = &tally;
        scope.spawn(move || {
            *tally.lock().unwrap() += weight;
        });
    }
});
*tally.lock().unwrap(); // => 60
```

## `Arc`

Threads that are not in a scope have to own what they use.
`Arc` is an `Rc` for threads, and its clones all own the same value:

```rust
use std::sync::Arc;

let tally = Arc::new(Mutex::new(0));
let mut handles = Vec::new();
for weight in [10, 20, 30] {
    let tally = Arc::clone(&tally);
    handles.push(thread::spawn(move || {
        *tally.lock().unwrap() += weight;
    }));
}
for handle in handles {
    handle.join().unwrap();
}
*tally.lock().unwrap(); // => 60
```

Keep a lock only for as long as you need it, since all the others are waiting.
