# About

[Async code][ref-book-async] lets a few [threads][concept-threads] take care of a large number of tasks that mostly wait.
A web server is the typical example.

## Futures

An `async fn` returns a *future*, a value with the [trait][concept-traits] [`Future`][ref-std-future].
`async fn double(n: i32) -> i32` is short for a function that returns `impl Future<Output = i32>`.

Futures are lazy: they do nothing until they are awaited or handed to a runtime.
Nothing is printed here, and the compiler warns about it:

```rust
async fn greet() {
    println!("hello");
}

greet();
```

This differs from JavaScript, where a promise starts at once.

`.await` runs a future inside another one.
It is allowed only in `async` functions, blocks and closures:

```rust
async fn double(number: i32) -> i32 {
    number * 2
}

let result = double(4).await; // Error: `await` is only allowed inside `async` functions and blocks
```

## What a runtime does

The only method of a future is `poll`.
It works until the future has to wait, and then returns `Pending`, or at the end `Ready` with the result.
The compiler turns each `async fn` into such a type, with a place to continue after each `.await`.

A *runtime*, or *executor*, calls `poll` again when there is something to do.
For a future that never really waits, this very simple one is enough:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(result) = future.as_mut().poll(&mut context) {
            return result;
        }
    }
}

async fn double(number: i32) -> i32 {
    number * 2
}

async fn double_twice(number: i32) -> i32 {
    let once = double(number).await;
    double(once).await
}

run(double_twice(4)); // => 16
```

A real runtime does not ask again and again.
It gets a message from the *waker* when a future can go on.
`Pin` makes sure that a future does not move in memory after it has started.
You rarely need to deal with either of them.

## Tokio

The standard library defines futures, but has no runtime, no timers and no async network functions.
Nearly everybody uses the crate [`tokio`][ref-crate-tokio] for these.
The [Crates concept][concept-crates] shows how to add it to a project.
This is an example:

```rust,ignore
use std::time::Duration;
use tokio::time::sleep;

async fn brew(drink: &str) -> String {
    sleep(Duration::from_millis(100)).await;
    format!("one {drink}")
}

#[tokio::main]
async fn main() {
    let (tea, coffee) = tokio::join!(brew("tea"), brew("coffee"));
    println!("{tea}, {coffee}");
}
```

Both drinks are ready after 100 milliseconds, and not 200.

- `join!` waits for all of several futures.
- `select!` waits for the first of them, and drops the others.
- `tokio::spawn` starts a task that runs by itself, perhaps on another thread.
  So it needs a future that is `Send`, and that borrows nothing.
- `timeout` gives up after some time.

The crate [`futures`][ref-crate-futures] has more tools, among them *streams*, which are async iterators.

## Traps

- A future that is never awaited does nothing.
- Never block the thread in async code, since all the other tasks on it have to wait.
  Use `tokio::time::sleep` and not `std::thread::sleep`, and move long calculations to `tokio::task::spawn_blocking`.
- Do not keep a [lock][concept-shared-state] of the standard library over an `.await`.
- A future can be dropped at any `.await`, for instance by `select!`, and then never goes on.
- Libraries are often made for one runtime, and mostly for Tokio.

## Threads or async

| Threads                             | Async                                       |
| ----------------------------------- | ------------------------------------------- |
| for calculations                    | for waiting                                 |
| dozens of them                      | many thousands                              |
| ordinary functions, no crate needed | needs a runtime, and `async` all the way up |

If a program does only a few things at once, threads are simpler.

[concept-crates]: https://exercism.org/tracks/rust/concepts/crates
[concept-shared-state]: https://exercism.org/tracks/rust/concepts/shared-state
[concept-threads]: https://exercism.org/tracks/rust/concepts/threads
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-book-async]: https://doc.rust-lang.org/book/ch17-00-async-await.html
[ref-crate-futures]: https://docs.rs/futures/latest/futures/
[ref-crate-tokio]: https://docs.rs/tokio/latest/tokio/
[ref-std-future]: https://doc.rust-lang.org/std/future/trait.Future.html
