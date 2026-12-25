# Instructions

Mecha Munch™, a company that automates grocery shopping, has just hired you to work on its app.
You will write some functions for the shopping cart.

A cart is a map from the name of an item to its quantity.

## 1. Add items to the cart

Complete the function `add_items`.
It takes the cart and a list of items, and adds one of each item to the cart.
An item that occurs several times in the list is added several times.
Items may be in the cart already, or be new.

```rust
use std::collections::HashMap;

let mut cart = HashMap::from([("apple".to_string(), 2)]);
add_items(&mut cart, &["apple", "banana", "apple"]);
cart.get("apple"); // => Some(4)
cart.get("banana"); // => Some(1)
```

## 2. Add the basics

The app can remind users of the things that everybody needs.

Complete the function `add_basics`.
It takes the cart and a list of basic items.
Each item that is not in the cart is added, with a quantity of 1.
The quantities of the items that are in the cart already do not change.

```rust
let mut cart = HashMap::from([("milk".to_string(), 4)]);
add_basics(&mut cart, &["milk", "bread"]);
cart.get("milk"); // => Some(4)
cart.get("bread"); // => Some(1)
```

## 3. Apply a special offer

Every day there is an item on offer.
Those who have it in their cart get twice as much of it, and all others get one for free.

Complete the function `apply_offer`.
It takes the cart and the name of the item.
If the item is in the cart, its quantity is doubled.
If not, it is added with a quantity of 1.

```rust
let mut cart = HashMap::from([("banana".to_string(), 3)]);
apply_offer(&mut cart, "banana");
apply_offer(&mut cart, "kiwi");
cart.get("banana"); // => Some(6)
cart.get("kiwi"); // => Some(1)
```

## 4. Group the products by aisle

In the store, someone has to collect the items, and should not have to visit an aisle twice.

Complete the function `group_by_aisle`.
It takes a list of products, each of them a tuple of its name and the number of its aisle.
It returns a map from the number of each aisle to the names of its products.
The names are in the same order as in the list.

```rust
let aisles = group_by_aisle(&[("apple", 2), ("milk", 5), ("banana", 2)]);
aisles.get(&2); // => Some(["apple", "banana"])
aisles.get(&5); // => Some(["milk"])
```

## 5. Prepare a picking list

At busy times, one person collects the items for several customers in a single round.

Complete the function `picking_list`.
It takes a list of orders, each of them a tuple of the name of a product, the number of its aisle, and a quantity.
Several customers may order the same product.
It returns a map from the number of each aisle to another map, which has the total quantity of each product in this aisle.

```rust
let list = picking_list(&[("apple", 2, 3), ("milk", 5, 1), ("apple", 2, 4)]);
list[&2].get("apple"); // => Some(7)
list[&5].get("milk"); // => Some(1)
```
