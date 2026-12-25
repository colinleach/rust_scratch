# About

Rust never converts a value silently.
Apart from [`as`][concept-numbers], which works only for simple types, conversions are described by traits.

| Trait     | Method               | Can it fail? | Comes with it       |
| --------- | -------------------- | ------------ | ------------------- |
| `From`    | `T::from(value)`     | no           | `value.into()`      |
| `TryFrom` | `T::try_from(value)` | yes          | `value.try_into()`  |
| `FromStr` | `T::from_str(text)`  | yes          | `text.parse()`      |
| `Display` | `fmt`, used by `{}`  | no           | `value.to_string()` |

## `From` and `Into`

[`From`][ref-std-from] is for a conversion that always works, and loses nothing important:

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
let temperature: Kelvin = Celsius(20.0).into();
temperature; // => Kelvin(293.0)
```

`into` comes for free, so always implement `From`, and never `Into`.

`into` works only where the compiler knows the type of the result.
If it does not, `from` is the better choice anyway, since it names the type.

The standard library has many such conversions:

```rust
String::from("Rust"); // => "Rust"
f64::from(3_i32); // => 3.0
Vec::from([1, 2]); // => [1, 2]
let boxed: Box<str> = "Rust".into();
boxed; // => "Rust"
```

A function can take `impl Into<String>`, and then accepts both `&str` and `String`:

```rust
struct Guest {
    name: String,
}

impl Guest {
    fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

Guest::new("Ada").name; // => "Ada"
```

### With `?`

The operator [`?`][concept-error-propagation] calls `from` on the error.
If your type of error has a `From` for another error, `?` converts it without a `map_err`.
That concept has an example.

## `TryFrom`

[`TryFrom`][ref-std-try-from] is for conversions that may fail:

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
let result: Result<Kelvin, _> = 300.0.try_into();
result; // => Ok(Kelvin(300.0))
```

Between types of integers, it is the safe alternative to `as`:

```rust
300_i32 as u8; // => 44
u8::try_from(300_i32).is_err(); // => true
u8::try_from(300_i32).unwrap_or(u8::MAX); // => 255
```

## `FromStr`

`parse` works for every type that has [`FromStr`][ref-std-from-str]:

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

Here the associated type is called `Err`, and not `Error`.

## `Display`

[`Display`][ref-std-display] says how `{}` shows a value to a user:

```rust
use std::fmt;

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} degrees", self.0)
    }
}

format!("It is {}", Celsius(20.5)); // => "It is 20.5 degrees"
Celsius(-3.0).to_string(); // => "-3 degrees"
```

`write!` returns a `fmt::Result`, so it is the last expression, without a semicolon.
If there are several calls, put a `?` after all but the last.

`to_string` comes for free, so do not write it yourself.

Unlike `Debug`, `Display` cannot be derived, since only you know how the value should look.
A width, as in `{:>10}`, is ignored unless your code deals with it.
`f.pad(text)` does so for a piece of text.

If a type has both, it is good if `parse` can read what `Display` writes.

## Cheap references

[`AsRef`][ref-std-as-ref] is for turning one reference into another, without making a new value.
A function that takes `impl AsRef<Path>`, such as `std::fs::read_to_string`, accepts a `&str`, a `String` and a `PathBuf`.

## Which way round

Only one of `From<A> for B` and `From<B> for A` may make sense.
Implement what always works, and use `TryFrom`, or a method with a clear name, for the rest.

[concept-error-propagation]: https://exercism.org/tracks/rust/concepts/error-propagation
[concept-numbers]: https://exercism.org/tracks/rust/concepts/numbers
[ref-std-as-ref]: https://doc.rust-lang.org/std/convert/trait.AsRef.html
[ref-std-display]: https://doc.rust-lang.org/std/fmt/trait.Display.html
[ref-std-from]: https://doc.rust-lang.org/std/convert/trait.From.html
[ref-std-from-str]: https://doc.rust-lang.org/std/str/trait.FromStr.html
[ref-std-try-from]: https://doc.rust-lang.org/std/convert/trait.TryFrom.html
