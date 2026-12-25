# Instructions

[Go][wiki-go] is a very old board game, in which two players take turns to place stones on the points of a board.
You are writing a program that checks whether the moves follow the rules.

The types are defined for you:

- `Point` is a point on the board, with the numbers of its column and row, both starting with 1;
- `MoveError` has a variant for each thing that can be wrong with a move;
- `Game` has the number of columns and rows, the points that have a stone, and sometimes a point that is forbidden for the moment, which is called a *ko*.

Capturing stones is left for a later version.

## 1. Read a point

Players type a move as two numbers with a comma between them.

Complete the function `parse_point`.
It takes the text, and returns the point with this column and row.
If there is no comma, the error is `BadFormat`.
If the text before or after the comma is not a number, the error is `NotANumber`.

```rust
parse_point("4,7"); // => Ok(Point { column: 4, row: 7 })
parse_point("47"); // => Err(BadFormat)
parse_point("D,7"); // => Err(NotANumber)
```

## 2. Check a point

Complete two methods.
Each takes a reference to a point, and returns `Ok(())` if all is well.

- `check_on_board` returns the error `OffTheBoard` if the column or the row is less than 1, or more than the size of the board.
- `check_free` returns the error `Occupied` if there is a stone on the point, and the error `Ko` if the point is the forbidden one.
  The field `ko` holds a `Point`, while the parameter is a reference to one.

```rust
let game = Game {
    size: 9,
    stones: vec![Point { column: 4, row: 7 }],
    ko: Some(Point { column: 5, row: 5 }),
};
game.check_on_board(&Point { column: 4, row: 10 }); // => Err(OffTheBoard)
game.check_free(&Point { column: 4, row: 7 }); // => Err(Occupied)
game.check_free(&Point { column: 5, row: 5 }); // => Err(Ko)
game.check_free(&Point { column: 1, row: 1 }); // => Ok(())
```

## 3. Play a move

Complete the method `play`.
It takes the text of a move, and does these steps:

1. read the point;
2. check that it is on the board;
3. check that it is free;
4. add the point to the end of `stones`, and set `ko` to `None`.

If one of the first three steps fails, `play` returns its error, and the game does not change.
Otherwise it returns `Ok(())`.

```rust
let mut game = Game {
    size: 9,
    stones: Vec::new(),
    ko: None,
};
game.play("4,7"); // => Ok(())
game.play("4,7"); // => Err(Occupied)
game.stones; // => [Point { column: 4, row: 7 }]
```

## 4. Play several moves

Complete the method `play_all`.
It takes the texts of several moves, and plays them in order.
If all of them follow the rules, it returns the number of stones on the board.
At the first bad move, it stops and returns the error.
The moves before that one stay on the board.

```rust
let mut game = Game {
    size: 9,
    stones: Vec::new(),
    ko: None,
};
game.play_all(&["4,7", "5,5"]); // => Ok(2)
game.play_all(&["1,1", "0,0", "2,2"]); // => Err(OffTheBoard)
game.stones.len(); // => 3
```

## 5. Look at the last stone

Complete the method `last_row`.
It returns the row of the last stone that was placed, or `None` if there are no stones.

```rust
let game = Game {
    size: 9,
    stones: vec![Point { column: 4, row: 7 }, Point { column: 5, row: 2 }],
    ko: None,
};
game.last_row(); // => Some(2)
```

[wiki-go]: https://en.wikipedia.org/wiki/Go_(game)
