# Instructions

As a magician-to-be, Elyse needs to practice some basics.
She has a stack of cards that she wants to manipulate.

To make things a bit easier, she uses only cards with numbers on them, so a stack of cards can be a vector of numbers.
The first value is the card at the bottom of the stack, and the last value is the card at the top.

## 1. Retrieve a card from a stack

Complete the function `get_card`.
It takes a stack and a position, and returns the card at that position.
The first card has position 0, and there is always a card at the position.

```rust
get_card(&[1, 2, 4, 1], 2); // => 4
```

## 2. Exchange a card in the stack

Elyse performs some sleight of hand.

Complete the function `exchange_card`.
It takes a stack, a position and a replacement card.
It puts the replacement at that position, in place of the card that was there.

```rust
let mut stack = vec![1, 2, 4, 1];
exchange_card(&mut stack, 2, 6);
stack; // => [1, 2, 6, 1]
```

## 3. Insert a card at the top of the stack

Complete the function `insert_card_at_top`.
It takes a stack and a card, and puts the card on top of the stack.

```rust
let mut stack = vec![5, 9, 7, 1];
insert_card_at_top(&mut stack, 8);
stack; // => [5, 9, 7, 1, 8]
```

## 4. Remove a card from the stack

Complete the function `remove_card`.
It takes a stack and a position, takes the card at that position out of the stack, and returns the card.

```rust
let mut stack = vec![3, 2, 6, 4, 8];
remove_card(&mut stack, 2); // => 6
stack; // => [3, 2, 4, 8]
```

## 5. Remove the top card from the stack

Complete the function `remove_card_from_top`.
It takes a stack, and removes the card at the top.
If the stack is empty, nothing happens.

```rust
let mut stack = vec![3, 2, 6, 4, 8];
remove_card_from_top(&mut stack);
stack; // => [3, 2, 6, 4]
```

## 6. Insert a card at the bottom of the stack

Complete the function `insert_card_at_bottom`.
It takes a stack and a card, and puts the card under the stack.

```rust
let mut stack = vec![5, 9, 7, 1];
insert_card_at_bottom(&mut stack, 8);
stack; // => [8, 5, 9, 7, 1]
```

## 7. Check the size of the stack

Complete the function `has_size`.
It takes a stack and a number, and returns `true` if the stack has exactly this number of cards.

```rust
has_size(&[3, 2, 6, 4, 8], 4); // => false
```

## 8. Make a new stack

Complete the function `new_stack`.
It takes the highest number, and returns a stack with one card for each number from 1 up to it.
Card 1 is at the bottom.

```rust
new_stack(5); // => [1, 2, 3, 4, 5]
```

## 9. Move the top card to the bottom

For her last trick, Elyse moves a card without anybody noticing.

Complete the function `move_top_to_bottom`.
It takes a stack, takes the card at the top, and puts it under the stack.
If the stack is empty, nothing happens.

```rust
let mut stack = vec![5, 9, 7, 1];
move_top_to_bottom(&mut stack);
stack; // => [1, 5, 9, 7]
```
