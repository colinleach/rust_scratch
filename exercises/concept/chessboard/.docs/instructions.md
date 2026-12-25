# Instructions

As a chess enthusiast, you would like to write your own version of the game.
Before you can let your imagination run wild, you need to take care of the basics, so you start with the board.

Each square of a chessboard is identified by a letter and a number:

- the vertical columns of squares, called *files*, are labeled `A` to `H`;
- the horizontal rows of squares, called *ranks*, are numbered 1 to 8.

## 1. Define the rank range

Complete the function `rank_range`.
It returns the range of the ranks, from 1 to 8, including both.

```rust
rank_range(); // => 1..=8
```

## 2. Define the file range

Complete the function `file_range`.
It returns the range of the files, from the upper-case letter `A` to the upper-case letter `H`, including both.

```rust
file_range(); // => 'A'..='H'
```

## 3. Check if a square is valid

Complete the function `is_valid_square`.
It takes a file and a rank, and returns `true` if the board has such a square, and `false` if not.
The file has to be in upper case.

```rust
is_valid_square('C', 5); // => true
is_valid_square('C', 9); // => false
```

## 4. Count the grains of rice

There is an old story about the inventor of chess, who asked the king for a reward in rice: one grain for the first square of the board, two for the second, four for the third, and so on.
Each square gets twice as many grains as the one before it.

Complete the function `grains_on_square`.
It takes the number of a square, from 1 to 64, and returns how many grains it gets.
The result is a `u64`, since the numbers become very large.

```rust
grains_on_square(4); // => 8
```

## 5. Count the grains on the light squares

The king is short of rice, and wants to fill only the light squares: square 1, 3, 5, and so on, along the first rank.
Each of them still gets the number of grains from task 4.

Complete the function `grains_on_light_squares`.
It takes the number of the last square to look at, from 0 to 8.
It returns the total number of grains on the light squares from square 1 up to that square, including it if it is light.

```rust
grains_on_light_squares(5); // => 21
```

That is 1 grain on square 1, 4 on square 3, and 16 on square 5.
