# Instructions

It is Valentine's Day, and you and your partner are planning to do something nice together.
Your partner has lots of ideas, and is now asking you to rate them.

The ideas are values of the enum `Activity`, which is defined for you:

- `BoardGame`: play a board game;
- `Chill`: chill out;
- `Movie`: watch a movie, with its genre, which is `Crime`, `Horror`, `Romance` or `Thriller`;
- `Restaurant`: go to a restaurant, with its cuisine, which is `Korean` or `Turkish`;
- `Walk`: take a walk, with its length in kilometers.

## 1. Understand the answers

You can answer an idea with yes, no or maybe.

First, complete the enum `Approval`, which has only the variant `Yes` so far.
Add the variants `No` and `Maybe`, and leave the line with `#[derive(...)]` in place.

Then complete the function `read_answer`.
It takes an answer as text, and returns the approval.
Any text except `"yes"` and `"no"` means maybe.

```rust
read_answer("no"); // => No
read_answer("let me think"); // => Maybe
```

## 2. Rate an activity

This is how you feel about the ideas:

- a board game: no;
- chilling out: no;
- a movie: yes if it is a romantic one, and no otherwise;
- a restaurant: yes if it is Korean, and maybe if it is Turkish;
- a walk: yes if it is shorter than 3 kilometers, maybe if it is shorter than 5 kilometers, and no otherwise.

Complete the function `rate_activity`.
It takes a reference to an activity, and returns your approval.

```rust
rate_activity(&Activity::Restaurant(Cuisine::Turkish)); // => Maybe
rate_activity(&Activity::Walk(2)); // => Yes
```

## 3. Write an invitation

Now it is your turn to invite your partner.

Complete the function `write_invitation`.
It takes a reference to an activity, and returns the text of the invitation:

| Activity            | Text                                  |
| ------------------- | ------------------------------------- |
| a board game        | `Shall we play a board game?`         |
| chilling out        | `Shall we chill out?`                 |
| a crime movie       | `Shall we watch a movie (Crime)?`     |
| a Korean restaurant | `Shall we go to a Korean restaurant?` |
| a walk of 7 km      | `Shall we walk 7 km?`                 |

```rust
write_invitation(&Activity::Movie(Genre::Thriller)); // => "Shall we watch a movie (Thriller)?"
```

## 4. Make it easier

If an idea is too demanding, you can suggest an easier version:

- a walk of half the length, rounded down to whole kilometers;
- a crime movie instead of a horror movie.

All other activities stay the same.

Complete the function `make_easier`.
It takes an activity, and returns the easier version.

```rust
make_easier(Activity::Walk(5)); // => Walk(2)
make_easier(Activity::Movie(Genre::Horror)); // => Movie(Crime)
make_easier(Activity::Chill); // => Chill
```
