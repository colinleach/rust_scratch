# Instructions

You have found a workshop that makes magical treasure chests.
Each chest has a password, and can hold any kind of treasure: a number of coins, a list of jewels, or a crown.

The generic struct `TreasureChest` is defined for you.

## 1. Make a chest, and look inside

Complete two functions:

- `new` takes a password and a treasure, and returns a chest;
- `peek` takes a password.
  If it is the password of the chest, it returns a reference to the treasure, and otherwise `None`.

```rust
let chest = TreasureChest::new("sesame", 100);
chest.peek("sesame"); // => Some(100)
chest.peek("poppy"); // => None
```

## 2. Open a chest

Complete the method `open`.
It takes the chest itself, and a password.
If the password is right, it returns the treasure, and otherwise `None`.
The chest is gone in either case, as it is magical.

```rust
let chest = TreasureChest::new("sesame", "gold");
chest.open("sesame"); // => Some("gold")
```

## 3. Add another treasure

Complete the method `add_treasure`.
It takes the chest and an extra treasure, which can be of another kind.
It returns a chest with the same password.
Its treasure is a tuple of the old treasure and the extra one.

```rust
let chest = TreasureChest::new("sesame", "gold").add_treasure(7);
chest.peek("sesame"); // => Some(("gold", 7))
```

## 4. Try a password

You have found a password on a piece of paper, and a room full of chests.

Complete the function `count_opened`.
It takes a list of chests and a password, and returns the number of chests that have this password.

```rust
let chests = [TreasureChest::new("sesame", 1), TreasureChest::new("poppy", 2)];
count_opened(&chests, "sesame"); // => 1
```

## 5. Swap two treasures

Complete the function `swap_treasures`.
It takes two chests, whose treasures can be of different kinds.
It returns the two chests in the same order and with the same passwords, but with their treasures swapped.

```rust
let gold = TreasureChest::new("sesame", "gold");
let coins = TreasureChest::new("poppy", 250);
let (first, second) = swap_treasures(gold, coins);
first.peek("sesame"); // => Some(250)
second.peek("poppy"); // => Some("gold")
```
