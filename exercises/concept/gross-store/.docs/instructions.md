# Instructions

A friend of yours has an old wholesale store called **Gross Store**.
The name comes from the quantity of the items that the store sells: they all come in units such as the [gross][wiki-gross].
Your friend has asked you to write a program for the bills of the store.

The program only records how many pieces of each item a customer buys.
A bill is a map from the name of an item to its quantity.

## 1. Store the units

Your friend gave you a list of the units:

| Unit                 | Quantity |
| -------------------- | -------- |
| `quarter_of_a_dozen` | 3        |
| `half_of_a_dozen`    | 6        |
| `dozen`              | 12       |
| `small_gross`        | 120      |
| `gross`              | 144      |
| `great_gross`        | 1728     |

Complete the function `units`.
It returns a map with this list.

```rust
use std::collections::HashMap;

units().get("dozen"); // => Some(12)
```

## 2. Look up an item

Complete the function `quantity`.
It takes a bill and the name of an item, and returns the quantity of the item on the bill.
If the item is not on the bill, that is 0.

```rust
let bill = HashMap::from([("carrot".to_string(), 12)]);
quantity(&bill, "carrot"); // => 12
quantity(&bill, "onion"); // => 0
```

## 3. Add an item to the bill

Complete the function `add_item`.
It takes the bill, the map of the units, the name of an item and the name of a unit.

- If the unit does not exist, it returns `false`, and the bill does not change.
- Otherwise it adds the quantity of the unit to the item on the bill, and returns `true`.
  The item may be new, or on the bill already.

```rust
let mut bill = HashMap::new();
add_item(&mut bill, &units(), "carrot", "dozen"); // => true
add_item(&mut bill, &units(), "carrot", "half_of_a_dozen"); // => true
quantity(&bill, "carrot"); // => 18
add_item(&mut bill, &units(), "carrot", "bucket"); // => false
```

## 4. Remove an item from the bill

Complete the function `remove_item`.
It takes the same arguments as `add_item`.

It returns `false`, and leaves the bill as it is, if:

- the item is not on the bill;
- the unit does not exist;
- there are fewer pieces on the bill than should be removed.

Otherwise it takes the quantity of the unit off the item, and returns `true`.
If the new quantity is 0, it removes the item from the bill completely.

```rust
let mut bill = HashMap::from([("carrot".to_string(), 12)]);
remove_item(&mut bill, &units(), "carrot", "gross"); // => false
remove_item(&mut bill, &units(), "carrot", "dozen"); // => true
bill.contains_key("carrot"); // => false
```

## 5. Print the receipt

Complete the function `receipt`.
It takes a bill, and returns a vector with a line of text for each item: the name, a colon, a space and the quantity.
The lines are in alphabetical order.

```rust
let bill = HashMap::from([("peas".to_string(), 6), ("carrot".to_string(), 12)]);
receipt(&bill); // => ["carrot: 12", "peas: 6"]
```

[wiki-gross]: https://en.wikipedia.org/wiki/Gross_(unit)
