# Instructions

Azara and Rui are teammates competing in a pirate-themed treasure hunt.
Azara has a list of treasures with map coordinates.
Rui has a list of locations with map coordinates.

This is part of Azara's list:

| Treasure                | Coordinate |
| ----------------------- | ---------- |
| Amethyst Octopus        | 1F         |
| Brass Spyglass          | 4B         |
| Scrimshaw Whale's Tooth | 2A         |

This is part of Rui's list:

| Location                        | Coordinate | Quadrant |
| ------------------------------- | ---------- | -------- |
| Aqua Lagoon (Island of Mystery) | 1, F       | Yellow   |
| Deserted Docks                  | 2, A       | Blue     |
| Abandoned Lighthouse            | 4, B       | Blue     |

But things are a bit disorganized.
Azara writes each coordinate as a string, such as `"2A"`, and Rui writes it as a tuple of two strings, such as `("2", "A")`.
They have come to you for some functions to bring their lists together.

An entry in Azara's list is a tuple of the treasure and its coordinate:

```rust
let tooth = ("Scrimshaw Whale's Tooth", "2A");
let spyglass = ("Brass Spyglass", "4B");
```

An entry in Rui's list is a tuple of the location, its coordinate and its quadrant:

```rust
let docks = ("Deserted Docks", ("2", "A"), "Blue");
let lighthouse = ("Abandoned Lighthouse", ("4", "B"), "Blue");
```

The examples below use these four entries.

## 1. Extract a coordinate

Complete the function `get_coordinate`.
It takes an entry from Azara's list, and returns only its coordinate, as a `String`:

```rust
get_coordinate(tooth); // => "2A"
```

## 2. Convert a coordinate

Complete the function `convert_coordinate`.
It takes a coordinate in Azara's format, which always has one digit and one letter.
It returns the coordinate in Rui's format:

```rust
convert_coordinate("2A"); // => ("2", "A")
```

## 3. Compare two entries

Complete the function `compare_entries`.
It takes an entry from Azara's list and an entry from Rui's list.
It returns `true` if they have the same coordinate, and `false` otherwise:

```rust
compare_entries(tooth, docks); // => true
compare_entries(spyglass, docks); // => false
```

## 4. Combine two entries

Complete the function `combine_entries`.
It takes an entry from Azara's list and an entry from Rui's list.
If they have the same coordinate, it returns a single tuple with the treasure, the location and the quadrant.
If the coordinates are different, it returns a tuple of three empty strings.

```rust
combine_entries(spyglass, lighthouse); // => ("Brass Spyglass", "Abandoned Lighthouse", "Blue")
combine_entries(tooth, lighthouse); // => ("", "", "")
```

The result has values of type `String`.

## 5. Follow a clue

At each location, a clue says how many steps to take from there: first to the east, then to the north.
A negative number means the opposite direction.

Complete the function `follow_clue`.
It takes the two numbers as a tuple, and returns what to do:

| Steps east | Steps north | Result               |
| ---------- | ----------- | -------------------- |
| zero       | zero        | `"Dig here"`         |
| not zero   | zero        | `"Follow the beach"` |
| zero       | not zero    | `"Follow the river"` |
| not zero   | not zero    | `"Cross the hills"`  |

```rust
follow_clue((12, 0)); // => "Follow the beach"
follow_clue((4, -2)); // => "Cross the hills"
```
