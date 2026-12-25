# Instructions

You are an avid bird watcher who keeps track of how many birds have visited your garden.
Usually you use a tally in a notebook, but to work better with your data, you have put the counts of the past weeks into a list with one number for each day.

## 1. Determine the total number of birds

Complete the function `total_bird_count`.
It takes the counts, and returns the total number of birds.

```rust
total_bird_count(&[2, 5, 0, 7, 4, 1, 3, 0, 2, 5, 0, 1, 3, 1]); // => 34
```

## 2. Calculate the number of birds in a specific week

Complete the function `birds_in_week`.
It takes the counts and the number of a week, and returns the total number of birds in that week.
The first week has the number 1, and has the first 7 counts.
The counts always include the whole of the week.

```rust
birds_in_week(&[2, 5, 0, 7, 4, 1, 3, 0, 2, 5, 0, 1, 3, 1], 2); // => 12
```

## 3. Check if there was a day without birds

Complete the function `has_day_without_birds`.
It takes the counts, and returns `true` if there was a day with 0 birds, and `false` if not.

```rust
has_day_without_birds(&[5, 3, 0, 7]); // => true
```

## 4. Count the busy days

Some days are busier than others.

Complete the function `busy_days`.
It takes the counts and a minimum, and returns the number of days with at least this many birds.

```rust
busy_days(&[4, 9, 5, 7, 8, 8, 2], 5); // => 5
```

## 5. Look at the last week

Complete the function `last_week`.
It takes the counts, and returns those of the last 7 days.
If there are fewer than 7 days, it returns all of them.

```rust
last_week(&[2, 5, 0, 7, 4, 1, 3, 0, 2, 5, 0, 1, 3, 1]); // => [0, 2, 5, 0, 1, 3, 1]
last_week(&[4, 0, 6]); // => [4, 0, 6]
```

## 6. Fix a counting mistake

You have found out that all the time, one bird was hiding in a far corner of the garden.
It came every second day, starting with the first day of your list.

Complete the function `fix_bird_count_log`.
It takes the counts, and adds the missing bird to the first day, the third day, the fifth day, and so on.
It returns nothing.

```rust
let mut birds_per_day = vec![2, 5, 0, 7, 4, 1];
fix_bird_count_log(&mut birds_per_day);
birds_per_day; // => [3, 5, 1, 7, 5, 1]
```
