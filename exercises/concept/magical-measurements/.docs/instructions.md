# Instructions

Astrid, an adventurous alchemist, collects magical ingredients from different realms.
Each realm has its own way to measure things, so she needs help with converting them.

She works with two substances:

- an `Essence` is a raw ingredient with a potency;
- an `Elixir` is brewed from an essence, and has a strength.

Both types are defined for you, and so is `MeasurementError`, with the things that can go wrong.

## 1. Convert between signed and unsigned numbers

Some realms use signed numbers of type `i32`, and others use unsigned numbers of type `u16`.

Complete two functions:

- `to_unsigned` takes an `i32`, and returns the same number as a `u16`, or `None` if it does not fit;
- `to_signed` takes a `u16`, and returns the same number as an `i32`, which always works.

```rust
to_unsigned(42); // => Some(42)
to_unsigned(-42); // => None
to_signed(42); // => 42
```

## 2. Turn an essence into an elixir

Brewing makes a substance three times as strong.

Complete the implementation of `From`, so that an `Essence` can be turned into an `Elixir` with three times its potency.

```rust
Elixir::from(Essence { potency: 100 }); // => Elixir { strength: 300 }
let elixir: Elixir = Essence { potency: 5 }.into();
elixir; // => Elixir { strength: 15 }
```

## 3. Turn a number into an essence

Complete the implementation of `TryFrom`, so that an `i32` can be turned into an `Essence` with this potency.
If the number is negative, the error is `Negative`.
If it is too large for the potency, the error is `TooStrong`.

```rust
Essence::try_from(250); // => Ok(Essence { potency: 250 })
Essence::try_from(-1); // => Err(Negative)
Essence::try_from(70_000); // => Err(TooStrong)
```

## 4. Read a label

The bottles have labels such as `250 drops`.

Complete the implementation of `FromStr`, so that a label can be parsed as an `Essence`.
If the label does not end with a space and `drops`, or if there is no whole number in front of that, the error is `BadLabel`.
If the number itself is not allowed, the error is the one from task 3.

```rust
"250 drops".parse::<Essence>(); // => Ok(Essence { potency: 250 })
"a pinch".parse::<Essence>(); // => Err(BadLabel)
"-5 drops".parse::<Essence>(); // => Err(Negative)
```

No label has a number that is too large for an `i32`.

## 5. Show an elixir

Complete the implementation of `Display`, so that an elixir is shown as `elixir of strength <STRENGTH>`.

```rust
Elixir { strength: 300 }.to_string(); // => "elixir of strength 300"
```

## 6. Brew an elixir

Complete the function `brew`.
It takes the label of an essence, turns the essence into an elixir, and returns the text `You have brewed an <ELIXIR>.`, with the elixir shown as in task 5.
If something is wrong with the label, it returns the error.

```rust
brew("100 drops"); // => Ok("You have brewed an elixir of strength 300.")
```
