# Instructions

There are a number of pizza shops in your town.
You want to write a web app that compares their pizzas, to find out who gives you the bigger slice.
The shops do not always tell you everything, so some of the values may be missing.

## 1. Find the number of slices

Customers can say into how many slices their pizza should be cut.
If they do not, the pizza is cut into 8 slices.

Complete the function `number_of_slices`.
It takes the number that a customer has chosen, which may be missing, and returns the number of slices.

```rust
number_of_slices(Some(6)); // => 6
number_of_slices(None); // => 8
```

## 2. Calculate the size of a slice

Complete the function `slice_size`.
It takes the diameter of a pizza and its number of slices, each of which may be missing.
It returns the area of one slice: the area of the pizza, divided by the number of slices.

The area of a circle is π times the radius times the radius, and the radius is half the diameter.
The standard library has π as the constant [`std::f64::consts::PI`][ref-std-pi].

The result is `None` if:

- one of the values is missing;
- the diameter is negative;
- the number of slices is 0.

```rust
slice_size(Some(16.0), Some(12)); // => Some(16.755160819145562)
slice_size(None, Some(8)); // => None
slice_size(Some(16.0), Some(0)); // => None
```

## 3. Describe a slice

Complete the function `describe_slice`.
It takes the size of a slice, which may be missing, and returns a text about it.
The size is shown with 1 digit after the decimal point.

```rust
describe_slice(Some(16.7551)); // => "a slice of 16.8 square centimeters"
describe_slice(None); // => "no slice"
```

## 4. Find the bigger slice

Complete the function `bigger_slice`.
It takes the sizes of two slices, A and B, each of which may be missing, and returns one of these texts:

- `"Slice A is bigger"`;
- `"Slice B is bigger"`;
- `"Neither slice is bigger"`, if they are equal, or if both are missing.

Any slice is bigger than a missing one, even if its size is 0.

```rust
bigger_slice(Some(13.1), Some(14.1)); // => "Slice B is bigger"
bigger_slice(Some(0.0), None); // => "Slice A is bigger"
```

## 5. Find the coupon code

An order can end with a coupon code, which comes after the character `#`.

Complete the function `coupon_code`.
It takes the text of an order, and returns the code without the `#`.
If there is no `#`, or nothing after it, the result is `None`.

```rust
coupon_code("one margherita #SAVE10"); // => Some("SAVE10")
coupon_code("two marinara, extra garlic"); // => None
coupon_code("one calzone #"); // => None
```

[ref-std-pi]: https://doc.rust-lang.org/std/f64/consts/constant.PI.html
