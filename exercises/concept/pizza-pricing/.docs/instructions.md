# Instructions

You work at a pizza place that delivers to its customers.

You offer three types of pizza:

- Margherita: $7
- Caprese: $9
- Formaggio: $10

Customers can also ask for extras:

- Extra sauce: $1
- Extra toppings: $2

They can have as many extras as they like, even the same one several times.

## 1. Add the extras

The enum `Pizza` has a variant for each type of pizza, but none for the extras.

First, add the variants `ExtraSauce` and `ExtraToppings`.
Each of them contains the pizza that the extra is added to.
Leave the line with `#[derive(...)]` in place.

Then complete two methods, which take the pizza and return it with an extra:

- `add_sauce` puts the pizza into an `ExtraSauce`;
- `add_toppings` puts the pizza into an `ExtraToppings`.

```rust
Pizza::Caprese.add_sauce(); // => ExtraSauce(Caprese)
Pizza::Caprese.add_sauce().add_toppings(); // => ExtraToppings(ExtraSauce(Caprese))
```

## 2. Calculate the price of a pizza

Complete the method `price`.
It returns the price of the pizza in dollars, including all its extras.

```rust
Pizza::Caprese.price(); // => 9
Pizza::Caprese.add_sauce().add_toppings().price(); // => 12
```

## 3. Remove the extras

Some customers change their mind.

Complete the method `without_extras`.
It takes the pizza, and returns it without any extras.

```rust
Pizza::Caprese.add_sauce().add_toppings().without_extras(); // => Caprese
```

## 4. Calculate the price of an order

A delivery takes time, so small orders cost more:

- an order of one pizza costs $3 extra;
- an order of two pizzas costs $2 extra.

Complete the function `order_price`.
It takes the pizzas of an order, and returns the total price in dollars.
An order without any pizzas costs nothing.

```rust
order_price(&[Pizza::Margherita, Pizza::Formaggio]); // => 19
```
