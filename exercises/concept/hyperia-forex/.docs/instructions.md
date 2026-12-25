# Instructions

You have been tempted back to Hyperia, a country with very high inflation, for an eye-watering daily rate.

The Central Bank wants to use the US dollar as a second currency.
So all its programs have to deal with two kinds of money, and nobody should ever add one to the other by mistake.

Each currency is a type of its own, with a whole number of dollars in it: `HyperiaDollars` and `UsDollars`.
An amount can be negative, which means a debt.

## 1. Add amounts, and change their sign

Complete two methods, so that Hyperia dollars can be added with `+`, and get the opposite sign with `-`.

```rust
HyperiaDollars(55) + HyperiaDollars(100); // => HyperiaDollars(155)
-HyperiaDollars(55); // => HyperiaDollars(-55)
```

## 2. Work out the change

First, implement the trait `Sub` for `HyperiaDollars`, so that one amount can be subtracted from another with `-`.
This time, write the whole `impl` block yourself.

Then complete the function `change`.
It takes the amount that a customer has paid, and the price.
It returns the amount that the customer gets back.

```rust
change(HyperiaDollars(100), HyperiaDollars(55)); // => HyperiaDollars(45)
```

## 3. Multiply an amount

Complete the method that multiplies an amount in Hyperia dollars by a number.

```rust
HyperiaDollars(10) * 3; // => HyperiaDollars(30)
```

## 4. Exchange money

An `ExchangeRate` has the number of Hyperia dollars that you get for one US dollar.

Complete the method that multiplies an amount in US dollars by an exchange rate.
The result is an amount in Hyperia dollars.

```rust
UsDollars(5) * ExchangeRate(1200); // => HyperiaDollars(6000)
```

## 5. Calculate a total

Complete the function `total`.
It takes a list of amounts in Hyperia dollars, and returns their sum.

```rust
total(&[HyperiaDollars(10), HyperiaDollars(25), HyperiaDollars(-5)]); // => HyperiaDollars(30)
```
