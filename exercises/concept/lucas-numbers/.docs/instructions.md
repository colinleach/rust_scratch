# Instructions

You are a fan of videos about mathematics, and have just seen one about the [Lucas numbers][wiki-lucas].
They are similar to the better-known Fibonacci numbers.

The first two Lucas numbers are 2 and 1.
Each further number is the sum of the two before it, so the series goes on with 3, 4, 7, 11, 18 and so on, without an end.

## 1. Generate the Lucas numbers

The struct `Lucas` will be an iterator that gives all the Lucas numbers.

First, decide what the iterator has to remember, and add the fields to the struct.
The tests do not use them, so they are up to you.

Then complete two functions:

- `lucas_numbers` returns an iterator that starts with the first number;
- `next` returns the next number, and never `None`.

```rust
let mut lucas = lucas_numbers();
lucas.next(); // => Some(2)
lucas.next(); // => Some(1)
lucas.next(); // => Some(3)
```

## 2. Get the first numbers

Complete the function `first_numbers`.
It takes a count, and returns a vector with this many Lucas numbers, from the start of the series.

```rust
first_numbers(6); // => [2, 1, 3, 4, 7, 11]
```

## 3. Get the numbers up to a limit

Complete the function `numbers_up_to`.
It takes a limit, which is at least 2.
It returns a vector with all the Lucas numbers that are not larger than the limit.

```rust
numbers_up_to(20); // => [2, 1, 3, 4, 7, 11, 18]
```

## 4. Halve a number

In the next video, a number is divided by 2 again and again, and the remainders are ignored.

The struct `Halving` will be an iterator for this series.
It gives the starting number first, and ends before the number becomes 0.

Add the fields to the struct, and complete `new` and `next`.
`new` takes the starting number.
If that is 0, the series is empty.

```rust
let numbers: Vec<u64> = Halving::new(10).collect();
numbers; // => [10, 5, 2, 1]
```

[wiki-lucas]: https://en.wikipedia.org/wiki/Lucas_number
