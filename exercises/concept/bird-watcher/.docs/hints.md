# Hints

## General

- The [Slices concept][concept-slices] shows how to go through a slice, and how to take a part of one.
- The standard library has a page with [all the methods][ref-std-slice] of slices.

## 1. Determine the total number of birds

- Start with 0, and add the numbers one by one in a loop.

## 2. Calculate the number of birds in a specific week

- At which position does week 1 start, and at which week 2?
- A range in square brackets picks out the 7 days.
- The function from task 1 can add them up.

## 3. Check if there was a day without birds

- There is a [method][ref-std-slice-contains] that looks for a value.
  It takes a reference.

## 4. Count the busy days

- Count in a loop, with a condition inside.
- The loop gives references, and a comparison needs the value.

## 5. Look at the last week

- The last 7 days start 7 positions before the end.
- `usize` cannot be negative, so handle a short list first.

## 6. Fix a counting mistake

- You need the position of each day, so loop over a [range][concept-ranges] of positions.
- A range can go in steps of 2.

[concept-ranges]: https://exercism.org/tracks/rust/concepts/ranges
[concept-slices]: https://exercism.org/tracks/rust/concepts/slices
[ref-std-slice]: https://doc.rust-lang.org/std/primitive.slice.html
[ref-std-slice-contains]: https://doc.rust-lang.org/std/primitive.slice.html#method.contains
