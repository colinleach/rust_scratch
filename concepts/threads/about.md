# About

A [*thread*][ref-std-thread] runs at the same time as the other threads of the program.
Threads are good for work that keeps the processor busy.
For waiting on many things at once, such as answers from the network, there is also [async][concept-async].

## Spawning and joining

[`thread::spawn`][ref-std-spawn] runs a [closure][concept-closures] in a new thread, and returns a handle:

```rust
use std::thread;

let handle = thread::spawn(|| (1..=10).sum::<u32>());
handle.join().unwrap(); // => 55
```

[`join`][ref-std-join] waits for the end of the thread, and returns what the closure returned.
If the thread panicked, it returns an `Err`, and the other threads go on.

When `main` ends, the program ends, and does not wait for threads that are still running.

## Ownership

The new thread may live longer than the function that started it, and so the closure cannot borrow from there:

```rust
let names = vec!["Ada", "Bob"];
let handle = thread::spawn(|| names.len()); // Error: closure may outlive the current function
```

`move` gives the values to the thread:

```rust
let names = vec!["Ada", "Bob"];
let handle = thread::spawn(move || names.len());
handle.join().unwrap(); // => 2
```

## Several threads

Start all the threads first, and join them afterwards:

```rust
let handles: Vec<_> = [3, 4, 5]
    .into_iter()
    .map(|number| thread::spawn(move || number * number))
    .collect();
let squares: Vec<i32> = handles.into_iter().map(|handle| handle.join().unwrap()).collect();
squares; // => [9, 16, 25]
```

The `collect` in the middle matters.
[Iterators][concept-iterators] are lazy, so without it each thread would be started and joined before the next one.

## Scopes

[`thread::scope`][ref-std-scope] waits for its threads, so they are allowed to borrow:

```rust
let numbers = vec![1, 2, 3, 4];
let total: i32 = thread::scope(|scope| {
    let handles: Vec<_> = numbers
        .chunks(2)
        .map(|chunk| scope.spawn(move || chunk.iter().sum::<i32>()))
        .collect();
    handles.into_iter().map(|handle| handle.join().unwrap()).sum()
});
total; // => 10
```

Here `move` moves only the reference `chunk`.

## Channels

A [channel][ref-book-channels] sends values from one thread to another, and with them their ownership:

```rust
use std::sync::mpsc;

let (sender, receiver) = mpsc::channel();
for number in 1..=3 {
    let sender = sender.clone();
    thread::spawn(move || {
        sender.send(number * 10).unwrap();
    });
}
drop(sender);
let mut results: Vec<i32> = receiver.iter().collect();
results.sort();
results; // => [10, 20, 30]
```

[`mpsc`][ref-std-mpsc] stands for "multiple producer, single consumer": there can be many senders, but only one receiver.

- `send` fails if the receiver is gone.
- `recv` waits for the next value, and fails if all the senders are gone and no values are left.
- `try_recv` does not wait.
- `sync_channel(n)` holds at most `n` values, and makes the senders wait if it is full.

The values arrive in no particular order.
If the order matters, send an index along with each value, or use handles.

Threads can also work on the same value, as the [Shared State concept][concept-shared-state] shows.

## `Send` and `Sync`

Two [traits][concept-traits] without any methods say [what threads may do with a type][ref-book-send-sync]:

- a `Send` type can be moved to another thread;
- a `Sync` type can be used by several threads at once, through shared references.

The compiler works them out by itself.
An [`Rc`][concept-reference-counting] has neither, since its count is not safe to change from two threads:

```rust
use std::rc::Rc;

let song = Rc::new("Yesterday");
thread::spawn(move || song.len()); // Error: `Rc<&str>` cannot be sent between threads safely
```

So the compiler finds *data races*, in which two threads access the same value at the same time and one of them changes it.
Other mistakes, such as threads that wait for each other for ever, are still possible.

## How many threads

Each thread needs memory and some time to start.
More threads than the computer has cores do not make a calculation faster.
`thread::available_parallelism()` tells how many make sense.

For small tasks, starting a thread takes longer than the task itself, so measure before you use them.
The crate [`rayon`][ref-crate-rayon] divides the work of an iterator among a suitable number of threads.

[concept-async]: https://exercism.org/tracks/rust/concepts/async
[concept-closures]: https://exercism.org/tracks/rust/concepts/closures
[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-reference-counting]: https://exercism.org/tracks/rust/concepts/reference-counting
[concept-shared-state]: https://exercism.org/tracks/rust/concepts/shared-state
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-channels]: https://doc.rust-lang.org/book/ch16-02-message-passing.html
[ref-book-send-sync]: https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html
[ref-crate-rayon]: https://docs.rs/rayon/latest/rayon/
[ref-std-join]: https://doc.rust-lang.org/std/thread/struct.JoinHandle.html#method.join
[ref-std-mpsc]: https://doc.rust-lang.org/std/sync/mpsc/index.html
[ref-std-scope]: https://doc.rust-lang.org/std/thread/fn.scope.html
[ref-std-spawn]: https://doc.rust-lang.org/std/thread/fn.spawn.html
[ref-std-thread]: https://doc.rust-lang.org/std/thread/index.html
