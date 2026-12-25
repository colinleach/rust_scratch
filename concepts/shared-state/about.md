# About

[Threads][concept-threads] can send each other values, or [share them][ref-book-shared-state].
A value that is shared and changed needs protection: if two threads add to the same number at the same time, one of the additions can get lost.

Rust does not let you forget this, because the value is inside its lock.

## `Mutex`

A [`Mutex`][ref-std-mutex] lends its value to one thread at a time:

```rust
use std::sync::Mutex;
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
tally.into_inner().unwrap(); // => 60
```

`lock` waits until the lock is free, and returns a guard.
When the guard is dropped, the lock is free again.

A guard without a name is dropped at the end of its statement.
As with a [`RefCell`][concept-interior-mutability], this includes the whole block of a `match` or an `if let`.

### Poisoning

`lock` returns a `Result`.
If a thread panics while it has the lock, the value may be left half changed, and the mutex counts as *poisoned*.
From then on, `lock` returns an `Err`.
With `unwrap`, the panic spreads to the other threads, which is usually right.

## `Arc`

[`Arc`][ref-std-arc] is short for "atomically reference counted".
It is an [`Rc`][concept-reference-counting] whose count is safe to change from several threads.

`Arc<Mutex<T>>` corresponds to `Rc<RefCell<T>>`:

```rust
use std::sync::Arc;

let tally = Arc::new(Mutex::new(0));
let handles: Vec<_> = [10, 20, 30]
    .into_iter()
    .map(|weight| {
        let tally = Arc::clone(&tally);
        thread::spawn(move || *tally.lock().unwrap() += weight)
    })
    .collect();
for handle in handles {
    handle.join().unwrap();
}
let total = *tally.lock().unwrap();
total; // => 60
```

An `Arc` alone is enough for a value that nobody changes.

## `RwLock`

An [`RwLock`][ref-std-rwlock] allows many readers at once, or a single writer:

```rust
use std::sync::RwLock;

let prices = RwLock::new(vec![5, 8]);
prices.write().unwrap().push(3);
prices.read().unwrap().len(); // => 3
```

It helps if there are many readers that need some time.
For short accesses, a mutex is mostly just as fast.

## Atomic types

For a single number or flag, there are [atomic types][ref-std-atomic], which need no lock:

```rust
use std::sync::atomic::{AtomicU32, Ordering};

let visits = AtomicU32::new(0);
thread::scope(|scope| {
    for _ in 0..4 {
        scope.spawn(|| visits.fetch_add(1, Ordering::Relaxed));
    }
});
visits.load(Ordering::Relaxed); // => 4
```

The [`Ordering`][ref-std-atomic] says how this access relates to those of other values.
`Relaxed` is right for a simple counter.
`SeqCst` is the strictest, and the safest choice if you are not sure.

## Values for the whole program

A `static` is one value for the whole program, and all threads can use it.
It can be changed safely only if there is a lock or an atomic type in it:

```rust
static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

LOG.lock().unwrap().push("start".to_string());
LOG.lock().unwrap().len(); // => 1
```

[`LazyLock`][ref-std-lazy-lock] is for a `static` whose value has to be worked out when the program runs.

## Deadlock

The compiler prevents data races, but not a [*deadlock*][wiki-deadlock], in which threads wait for each other for ever.
This can happen if:

- one thread has lock A and waits for B, while another has B and waits for A;
- a thread calls `lock` on a mutex that it has locked already, which may also be a panic.

To avoid it:

- take only one lock at a time, if you can;
- if you need several, always take them in the same order;
- keep the time with a lock short, and do not wait for anything else during it.

## Channel or lock

A channel fits if values move on from one step to the next.
A lock fits if there is one value that everybody needs.
If each thread can work out a part of the result by itself, joining the threads is simpler than either.

[concept-interior-mutability]: https://exercism.org/tracks/rust/concepts/interior-mutability
[concept-reference-counting]: https://exercism.org/tracks/rust/concepts/reference-counting
[concept-threads]: https://exercism.org/tracks/rust/concepts/threads
[ref-book-shared-state]: https://doc.rust-lang.org/book/ch16-03-shared-state.html
[ref-std-arc]: https://doc.rust-lang.org/std/sync/struct.Arc.html
[ref-std-atomic]: https://doc.rust-lang.org/std/sync/atomic/index.html
[ref-std-lazy-lock]: https://doc.rust-lang.org/std/sync/struct.LazyLock.html
[ref-std-mutex]: https://doc.rust-lang.org/std/sync/struct.Mutex.html
[ref-std-rwlock]: https://doc.rust-lang.org/std/sync/struct.RwLock.html
[wiki-deadlock]: https://en.wikipedia.org/wiki/Deadlock_(computer_science)
