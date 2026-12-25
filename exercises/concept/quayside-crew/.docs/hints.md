# Hints

## General

- The [Threads concept][concept-threads] has an example for each task.
- The Rust book has a chapter about [threads][ref-book-threads].
- A test that never ends is reported as one that timed out.

## 1. Weigh a crate

- [Iterators][concept-iterators] can add up their values.

## 2. Weigh all the crates at once

- Each thread needs to own its crate.
- Start all the threads before you join the first one.
- The handles are in the same order as the crates.

## 3. Survive an accident

- [`join`][ref-std-join] returns a `Result`.
- [`ok`][ref-std-ok] turns a `Result` into an `Option`, and a `match` works as well.

## 4. Weigh the cargo of two ships

- Only threads in a [scope][ref-std-scope] can borrow.

## 5. Load the cargo

- Each thread needs a sender of its own, so clone it.
- The receiver waits until all the senders are gone, and that includes the original one, from which you made the clones.
- If the tests time out, look for a sender that is still there when you start to receive.

[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-threads]: https://exercism.org/tracks/rust/concepts/threads
[ref-book-threads]: https://doc.rust-lang.org/book/ch16-01-threads.html
[ref-std-join]: https://doc.rust-lang.org/std/thread/struct.JoinHandle.html#method.join
[ref-std-ok]: https://doc.rust-lang.org/std/result/enum.Result.html#method.ok
[ref-std-scope]: https://doc.rust-lang.org/std/thread/fn.scope.html
