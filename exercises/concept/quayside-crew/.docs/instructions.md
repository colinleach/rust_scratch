# Instructions

It is the night shift on the quayside of Hull.
The freighter _Olwen_ lies alongside, and has to be loaded before the morning.
A crew of dockhands works on the crates at the same time.

A crate is a list with the weights of the items in it, in kilograms.

The tests can only check the results, and not whether you use threads.
Do use them, since that is what this exercise is about.

## 1. Weigh a crate

Complete the function `weigh_crate`.
It takes the items of a crate, and returns their total weight.
This is plain work for one dockhand, so it needs no thread.

```rust
weigh_crate(&[12, 8, 15]); // => 35
```

## 2. Weigh all the crates at once

Complete the function `weigh_all`.
It takes a vector of crates, and weighs each of them in a thread of its own.
All the threads should run at the same time.
It returns the weights in the order of the crates.

A variable cannot have the name `crate`, since this word has a special meaning in Rust.
Use another one, such as `items`.

```rust
weigh_all(vec![vec![5, 5], vec![11], vec![3, 4, 5]]); // => [10, 11, 12]
```

## 3. Survive an accident

The rope of the crane is old.
The function `hoist`, which is given, returns the weight that it gets, but panics if this is more than 1000.

Complete the function `try_hoist`.
It takes a weight, and calls `hoist` in a new thread, so that an accident does not stop the whole program.
It returns the result, or `None` if the thread has panicked.

```rust
try_hoist(35); // => Some(35)
try_hoist(1001); // => None
```

The message about the panic is still printed, which is fine.

## 4. Weigh the cargo of two ships

Another ship has arrived.
The lists with the weights of both cargoes belong to the harbour master, so you can only borrow them.

Complete the function `weigh_ships`.
It takes references to two lists of weights, and adds up each of them in a thread of its own.
It returns a tuple of the two sums.

```rust
weigh_ships(&[10, 20, 30], &[5, 6]); // => (60, 11)
```

## 5. Load the cargo

The harbour master sits in an office, and wants to know the total weight.
As soon as a dockhand has weighed a crate, they shout the result through the window.

Complete the function `load_cargo`.
It takes a vector of crates, and weighs each of them in a thread of its own.
Each thread sends its result through a channel.
The function receives the weights, and returns their sum.

```rust
load_cargo(vec![vec![5, 5], vec![10], vec![3, 4, 5]]); // => 32
```
