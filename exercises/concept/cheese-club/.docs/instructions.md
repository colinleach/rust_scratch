# Instructions

You are starting a cheese club, which will recommend cheeses to its members, based on how they have rated others.

Members rate each cheese with a whole number, from 1 (terrible) to 5 (wonderful).
In the first survey, you found that some members know no nuances: every cheese gets either a 1 or a 5.
You call them *emphatic*, and want to treat them separately.

You can solve each task without a loop.

## 1. Find out if ratings are emphatic

Complete the function `is_emphatic`.
It takes the ratings of a member, and returns `true` if all of them are either 1 or 5, and `false` otherwise.
For a member without ratings, it returns `true`.

```rust
is_emphatic(&[1, 5, 5, 1, 5]); // => true
is_emphatic(&[2, 3, 4, 4, 1]); // => false
```

## 2. Change ratings to binary

As emphatic members use only two ratings, 0 and 1 are enough to store them.

Complete the function `to_binary`.
It takes emphatic ratings, and returns them with each 1 changed to 0, and each 5 changed to 1.

```rust
to_binary(&[1, 1, 5, 5, 1]); // => [0, 0, 1, 1, 0]
```

## 3. Calculate the average rating

Complete the function `average_rating`.
It takes some ratings, and returns their average.
If there are no ratings, it returns 0.

```rust
average_rating(&[2, 3, 5, 4]); // => 3.5
```

## 4. Find the emphatic customers

Complete the function `emphatic_customers`.
It takes a list of customers, each of them a tuple of the name and the ratings.
It returns the names of the emphatic ones, in the same order.

```rust
let customers = [("Ada", vec![2, 3, 5]), ("Bob", vec![1, 1, 5]), ("Cyd", vec![5, 5, 5])];
emphatic_customers(&customers); // => ["Bob", "Cyd"]
```

## 5. Publish the ranking

Complete the function `ranking`.
It takes the names of the cheeses, starting with the most popular one, and returns them with their numbers in front.

```rust
ranking(&["Gouda", "Brie", "Feta"]); // => ["1. Gouda", "2. Brie", "3. Feta"]
```

## 6. Send out the cheeses

Complete the function `deliveries`.
It takes a list of customers and a list of cheeses.
The first customer gets the first cheese, the second customer gets the second one, and so on.
Customers or cheeses that are left over are ignored.

```rust
deliveries(&["Ada", "Bob"], &["Gouda", "Brie", "Feta"]); // => ["Ada gets Gouda", "Bob gets Brie"]
```
