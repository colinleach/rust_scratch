# Instructions

Your nostalgia for Blorkemon™️ cards is showing no sign of slowing down.
You have even started collecting them again, and you are getting your friends to join you.

A collection is a `HashSet<String>` with the names of the cards.
Duplicates are not important when your goal is to get all the existing cards.

## 1. Start a collection

You want your friends to join your madness, so you give each of them a card to start with.

Complete the function `new_collection`.
It takes the name of a card, and returns a collection with only this card.

```rust
new_collection("Newthree"); // => {"Newthree"}
```

## 2. Grow the collection

Complete the function `add_card`.
It takes a collection and a card, and adds the card to the collection.
It returns `true` if the card is new, and `false` if it was in the collection already.

```rust
let mut collection = new_collection("Newthree");
add_card(&mut collection, "Scientuna"); // => true
add_card(&mut collection, "Scientuna"); // => false
```

## 3. Start trading

Not every trade is worth doing, or can be done at all.
You cannot give away a card that you do not have, and you should not take a card that you have already.

Complete the function `is_good_trade`.
It takes your collection, the card that you would give away, and the card that you would get.
It returns `true` if the trade is possible and worth doing.

```rust
let collection = new_collection("Scientuna");
is_good_trade(&collection, "Scientuna", "Newthree"); // => true
is_good_trade(&collection, "Newthree", "Phoeniks"); // => false
```

## 4. Keep only one of each

You find an old pile of cards at a flea market.

Complete the function `remove_duplicates`.
It takes a list of cards, and returns a vector with each card only once, in alphabetical order.

```rust
remove_duplicates(&["Shazam", "Newthree", "Shazam"]); // => ["Newthree", "Shazam"]
```

## 5. Count the cards they do not have

Time to feel good about your collection.

Complete the function `extra_cards`.
It takes your collection and someone else's, and returns the number of your cards that the other person does not have.

```rust
let mut mine = new_collection("Scientuna");
add_card(&mut mine, "Newthree");
extra_cards(&mine, &new_collection("Newthree")); // => 1
```

## 6. Count all of the cards

Do you and your friends together own all of the cards?

Complete the function `total_cards`.
It takes a list of collections, and returns the number of different cards in all of them.

```rust
total_cards(&[new_collection("Newthree"), new_collection("Shazam"), new_collection("Newthree")]); // => 2
```

## 7. Find the boring cards

A card that everybody has is boring.

Complete the function `boring_cards`.
It takes a list of collections, and returns a vector with the cards that are in every one of them, in alphabetical order.
If there are no collections, the vector is empty.

```rust
let mut mine = new_collection("Scientuna");
add_card(&mut mine, "Newthree");
boring_cards(&[mine, new_collection("Newthree")]); // => ["Newthree"]
```
