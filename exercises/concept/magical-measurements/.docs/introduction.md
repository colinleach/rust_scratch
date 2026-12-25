# Introduction

## Conversions

Rust uses traits to describe how a value of one type becomes a value of another.

### `From`: a conversion that always works

`T::from(value)` makes a `T` from a value of another type:

```rust
String::from("Rust"); // => "Rust"
i64::from(5_u32); // => 5
```

For numbers, this exists only where nothing can be lost, unlike `as`.

Implement the trait for your own types, with the old type between `<` and `>`:

```rust
#[derive(Debug, PartialEq)]
struct Celsius(f64);

#[derive(Debug, PartialEq)]
struct Kelvin(f64);

impl From<Celsius> for Kelvin {
    fn from(temperature: Celsius) -> Self {
        Kelvin(temperature.0 + 273.0)
    }
}

Kelvin::from(Celsius(20.0)); // => Kelvin(293.0)
```

This also gives you the method `into`, which does the same from the other side.
The compiler has to know the type of the result:

```rust
let temperature: Kelvin = Celsius(20.0).into();
temperature; // => Kelvin(293.0)
```

### `TryFrom`: a conversion that may fail

`try_from` returns a `Result`:

```rust
u8::try_from(200_i32).is_ok(); // => true
u8::try_from(300_i32).is_ok(); // => false
```

To implement it, choose a type for the error as well:

```rust
#[derive(Debug, PartialEq)]
struct TooCold;

impl TryFrom<f64> for Kelvin {
    type Error = TooCold;

    fn try_from(degrees: f64) -> Result<Self, Self::Error> {
        if degrees < 0.0 {
            Err(TooCold)
        } else {
            Ok(Kelvin(degrees))
        }
    }
}

Kelvin::try_from(-1.0); // => Err(TooCold)
```

### `FromStr`: from text

`parse` works for every type that has the trait `FromStr`:

```rust
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct BadTemperature;

impl FromStr for Celsius {
    type Err = BadTemperature;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let number = text.strip_suffix("°C").ok_or(BadTemperature)?;
        let degrees = number.parse().map_err(|_| BadTemperature)?;
        Ok(Celsius(degrees))
    }
}

"20.5°C".parse::<Celsius>(); // => Ok(Celsius(20.5))
"warm".parse::<Celsius>(); // => Err(BadTemperature)
```

`strip_suffix` removes some text from the end of a string, and returns `None` if it is not there.
`parse()` needs no `::<f64>` here, since the compiler knows the type of the field in `Celsius(degrees)`.

### `Display`: to text

`Display` says how `{}` shows a value.
`write!` works like `format!`, but writes into the *formatter* `f`:

```rust
use std::fmt;

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} degrees", self.0)
    }
}

format!("It is {}", Celsius(20.5)); // => "It is 20.5 degrees"
```

This also gives the type a method `to_string`.
