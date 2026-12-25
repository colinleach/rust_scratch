# Instructions

Mary is a big fan of the TV series _Star Trek: The Next Generation_.
She often plays role-playing games with pen and paper, in which she and her friends pretend to be the crew of the _Starship Enterprise_.
Mary's character is Captain Picard, so she has to keep the captain's log.
She loves the creative part of the game, but does not like to make up random data on the spot.

Help Mary by generating the data that often appears in the log.
The crate `rand` is listed in `Cargo.toml` already, but you still have to bring in what you need from it.

## 1. Generate a registry number

The Enterprise, with the registry number `NCC-1701`, is not the only starship flying around.
When it meets another one, Mary has to log the registry number of that ship.

Complete the function `random_registry_number`.
It returns the text `NCC-`, followed by a random number from 1000 to 9999, both included.

```rust,ignore
random_registry_number(); // => "NCC-1947"
```

## 2. Generate a stardate

What is the use of a log if it does not include dates?

A stardate is a floating-point number.
The adventures of the first season take place between the stardates 41000.0 and 42000.0.

Complete the function `random_stardate`.
It returns a random number from 41000.0 up to, but not including, 42000.0.

```rust,ignore
random_stardate(); // => 41458.15721310934
```

## 3. Generate a rounded stardate

Some players have complained about the many digits.

Complete the function `random_rounded_stardate`.
It returns a random stardate in the same range as before, so never 42000.0 itself, with at most one digit after the decimal point.

```rust,ignore
random_rounded_stardate(); // => 41458.2
```

## 4. Generate a planet

The Enterprise comes across many planets in its travels.
Each belongs to one of ten classes, which are listed in the constant `PLANET_CLASSES`.
The Earth, for example, is a class M planet.

Complete the function `random_planet_class`.
It returns one of the classes at random.

```rust,ignore
random_planet_class(); // => 'K'
```

## 5. Pick some starships

In one version of the game, the players meet several other starships.

Complete the function `pick_starships`.
It takes a list of registry numbers, and how many are needed.
It returns a vector with this many starships from the list, chosen at random, and none of them twice.
The number needed is never larger than the length of the list.

```rust
let starships = ["NCC-5011".to_string(), "NCC-1228".to_string(), "NCC-7039".to_string()];
let picked = pick_starships(&starships, 2);
picked.len(); // => 2
```

`picked` could be `["NCC-7039", "NCC-5011"]`, for example.
