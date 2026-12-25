# Instructions

A new poetry club has opened in town.
There is a guard at each door, who recites a poem, and lets in only those who can answer questions about it.

A poem is a string with a line break after each line but the last.
The examples use this one:

```rust
let poem = "Rain on the roof\nUnder a silver moon\nSleep will not come\nTo me so soon";
```

The poems can be long, so your program should never copy them.
All the functions return references to parts of the poem, and their signatures say so.
Leave the signatures as they are.

## 1. Get the first line

Complete the function `first_line`.
It takes a poem, and returns its first line.
If the poem is empty, it returns an empty string.

```rust
first_line(poem); // => "Rain on the roof"
```

## 2. Find the longer line

Complete the function `longer_line`.
It takes two lines, and returns the longer one.
If they are equally long, it returns the first.
The lines contain only English letters, spaces and punctuation.

```rust
longer_line("To me so soon", "Sleep will not come"); // => "Sleep will not come"
```

## 3. Find a line with a word

The guard at the front door asks for the line with a certain word.

Complete the function `find_line`.
It takes a poem and a word, and returns the first line that contains the word, or `None` if there is no such line.
It does not matter if the word is only a part of a longer one.

```rust
find_line(poem, "silver"); // => Some("Under a silver moon")
find_line(poem, "sun"); // => None
```

## 4. Take a couplet

Two lines that belong together are called a *couplet*.
The struct `Couplet` holds references to two lines.

Complete two functions:

- `from_poem` takes a poem, and returns a couplet with its first two lines, or `None` if there are fewer;
- `last_word` returns the last word of the second line, or an empty string if this line has no words.

```rust
let couplet = Couplet::from_poem(poem).unwrap();
couplet.second; // => "Under a silver moon"
couplet.last_word(); // => "moon"
```

## 5. Enter by the back door

The guard at the back door wants to hear how the lines end.

Complete the function `back_door_words`.
It takes a poem, and returns a vector with the last word of each line.
Lines without any words are left out.

```rust
back_door_words(poem); // => ["roof", "moon", "come", "soon"]
```
