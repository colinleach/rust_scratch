# Instructions

You run the cloakroom of a theater.
Guests hand in their coats, and get a ticket with the number of the hook.
At the end of the evening, they collect their coats.

Last year was a disaster: some coats were lost, and others were promised to two guests.
This year, Rust's ownership rules are on your side.
A coat is a `String`, such as `"red coat"`, and like a real coat, it can be in only one place at a time.

The list of the coats on the rail has *entries*, tuples of a hook's number and the coat that hangs on it:

```rust
let entry = (7, "red coat".to_string());
```

The types in the function signatures show who owns a coat, so leave them as they are.

## 1. Hand in a coat

Complete the function `hand_in`.
It takes a coat and the number of a hook.
It returns a tuple of two values:

- the ticket for the guest, which is simply the number of the hook;
- the new entry for the list.

```rust
hand_in("red coat".to_string(), 7); // => (7, (7, "red coat"))
```

## 2. Collect a coat

Complete the function `collect`.
It takes an entry from the list, and returns its coat.

```rust
collect((7, "red coat".to_string())); // => "red coat"
```

## 3. Swap two coats

Two guests notice that their coats are on the wrong hooks.

Complete the function `swap_coats`.
It takes two entries, and returns them in the same order, with the same hooks, but with the coats swapped.

```rust
let left = (3, "red coat".to_string());
let right = (4, "blue parka".to_string());
swap_coats(left, right); // => ((3, "blue parka"), (4, "red coat"))
```

## 4. Put up a notice

Sometimes a coat is left behind, and you put up a notice about it.

Complete the function `write_notice`.
It takes the coat, and returns a tuple of the coat and the text of the notice.

```rust
write_notice("red coat".to_string()); // => ("red coat", "Found: red coat")
```

## 5. Make a second coat

One guest loves a coat so much that the theater's tailor makes a second one, just like it.

Complete the function `make_twin`.
It takes a coat, and returns a tuple of two coats that look the same.

```rust
make_twin("red coat".to_string()); // => ("red coat", "red coat")
```
