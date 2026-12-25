# Instructions

You have found a workshop that makes magical treasure chests.
Each chest has a password, and can hold any kind of treasure: a number of coins, a list of jewels, or a crown.

The generic struct `TreasureChest` is defined for you.

## 1. Make a chest, and look inside

Complete the function `new` and the method `peek`:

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

First, write a generic function `swap_treasures`, all of it by yourself.
It takes two chests, whose treasures can be of different kinds.
It returns a tuple of two chests in the same order and with the same passwords, but with their treasures swapped.

Then complete the function `trade_jewel`, with the help of `swap_treasures`.
It takes a chest with the name of a jewel, and a chest with a number of coins, and returns them with their treasures swapped.

```rust
let jewel = TreasureChest::new("sesame", "ruby".to_string());
let coins = TreasureChest::new("poppy", 250);
let (first, second) = trade_jewel(jewel, coins);
first.peek("sesame"); // => Some(250)
second.peek("poppy"); // => Some("ruby")
```
