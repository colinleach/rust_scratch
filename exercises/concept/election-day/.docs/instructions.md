# Instructions

A school near you has a very active students' association.
Every two years, the students elect a new president.

This year, a digital system will count the votes, and the school needs your help to build it.
A *counter* is a number of type `u32`, and belongs to the school's program.
Your functions borrow it.

## 1. Read a counter

Complete the function `vote_count`.
It takes a reference to a counter, and returns its number of votes.

```rust
let votes = 3;
vote_count(&votes); // => 3
```

## 2. Add votes to a counter

Complete the function `add_votes`.
It takes a mutable reference to a counter, and a number of votes.
It adds the votes to the counter, and returns nothing.

```rust
let mut votes = 3;
add_votes(&mut votes, 2);
votes; // => 5
```

## 3. Count a ballot

If there is only one candidate, the students vote yes or no.

Complete the function `count_ballot`.
It takes three arguments:

- the text on a ballot;
- a mutable reference to the counter for "yes";
- a mutable reference to the counter for "no".

If the text is `"yes"` or `"no"`, it adds one vote to that counter.
A ballot with any other text is invalid, and changes nothing.

```rust
let mut yes = 4;
let mut no = 6;
count_ballot("yes", &mut yes, &mut no);
count_ballot("banana", &mut yes, &mut no);
(yes, no); // => (5, 6)
```

## 4. Transfer votes

One candidate withdraws, and asks for their votes to go to another candidate.

Complete the function `transfer_votes`.
It takes mutable references to two counters.
It moves all the votes from the first counter to the second, so that the first one ends up with 0.

```rust
let mut peter = 12;
let mut mary = 30;
transfer_votes(&mut peter, &mut mary);
(peter, mary); // => (0, 42)
```

## 5. Display a result

Complete the function `display_result`.
It takes a candidate's name and a reference to the counter, and returns the text for the message board.

```rust
let votes = 32;
display_result("John", &votes); // => "John (32)"
```

## 6. Announce the president

Complete the function `announce_president`.
It takes a mutable reference to the name of the winner, and adds `", president"` to the end of the name.
It returns nothing.

```rust
let mut name = "Mary".to_string();
announce_president(&mut name);
name; // => "Mary, president"
```
