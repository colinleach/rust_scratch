# Instructions

You suddenly feel a burst of nostalgia, and a strong urge to dust off your old Blorkemon™️ cards.

Each card has a Blorkemon™️ monster on it, along with the power of its attack, and if you are lucky, the card might even be shiny.
The struct `Card` is defined for you.

## 1. Compare the power

Complete the function `compare_power`.
It takes references to two cards, and returns the `Ordering` of their power.

```rust
let newthree = Card { monster: "Newthree".to_string(), power: 120, shiny: false };
let scientuna = Card { monster: "Scientuna".to_string(), power: 6, shiny: true };
compare_power(&newthree, &scientuna); // => Greater
```

## 2. Sort the cards by monster

You want to compare your cards to the official list, which is sorted by name.

Complete the function `sort_by_monster`.
It takes a mutable slice of cards, and sorts it by the names of the monsters.

```rust
let newthree = Card { monster: "Newthree".to_string(), power: 120, shiny: false };
let scientuna = Card { monster: "Scientuna".to_string(), power: 6, shiny: true };
let mut cards = [scientuna, newthree];
sort_by_monster(&mut cards);
cards[0].monster; // => "Newthree"
```

## 3. Put the coolest cards first

You have a scientific method to say how cool a card is:

- a shiny card is always cooler than one that is not;
- otherwise, the card with more power is cooler.

Complete the function `sort_by_coolness`.
It takes a mutable slice of cards, and sorts it so that the coolest card comes first.
Cards that are equally cool stay in the same order.

```rust
let newthree = Card { monster: "Newthree".to_string(), power: 120, shiny: false };
let scientuna = Card { monster: "Scientuna".to_string(), power: 6, shiny: true };
let mut cards = [newthree, scientuna];
sort_by_coolness(&mut cards);
cards[0].monster; // => "Scientuna"
```

## 4. Place your bets

In a battle, the card with more power is expected to win.
If both have the same power, a shiny card beats one that is not.

Complete the function `expected_winner`.
It takes references to two cards, and returns the name of the monster that is expected to win.
If the cards are equal in both respects, it returns `"too close to call"`.

```rust
let shazam = Card { monster: "Shazam".to_string(), power: 50, shiny: false };
let bleakachu = Card { monster: "Bleakachu".to_string(), power: 50, shiny: true };
expected_winner(&shazam, &bleakachu); // => "Bleakachu"
```

## 5. Find the rarest card

Some cards are harder to find than others.
The enum `Rarity` lists the four levels, starting with the lowest, but its values cannot be compared yet.

First, add the traits that are missing to the line with `#[derive(...)]`.

Then complete the function `rarest`.
It takes a list of rarities, and returns the highest of them, or `None` if the list is empty.

```rust
rarest(&[Rarity::Common, Rarity::Rare, Rarity::Uncommon]); // => Some(Rare)
```

## 6. Sort the prices

Complete the function `sort_prices`.
It takes a mutable slice of prices, and sorts them from low to high.

```rust
let mut prices = [2.5, 0.25, 9.99];
sort_prices(&mut prices);
prices; // => [0.25, 2.5, 9.99]
```
