# Instructions

The airport in Berlin has hired you for its robots lab.
A robot at the self-check-in counter should greet people in their own language, after they have scanned their passports.

Other developers will add more languages later, so the robot works with a trait, `Greeter`.
Each language is a type with this trait.

The robot is proud of its abilities, so it always says first which language it can speak.
For a German passport, it says:

```text
I can speak German: Hallo Dietrich!
```

## 1. Say hello in any language

Complete the function `say_hello`.
It takes the name of a visitor and a reference to any greeter.
It returns the text `I can speak <LANGUAGE>: <GREETING>`, with the results of the two methods of the greeter.

For instance, a colleague has written this greeter:

```rust
struct German;

impl Greeter for German {
    fn language_name(&self) -> String {
        "German".to_string()
    }

    fn greet(&self, name: &str) -> String {
        format!("Hallo {name}!")
    }
}

say_hello("Dietrich", &German); // => "I can speak German: Hallo Dietrich!"
```

## 2. Speak Italian

Complete the two methods of `Greeter` for the type `Italian`.
The greeting is `Ciao <NAME>!`.

```rust
say_hello("Flora", &Italian); // => "I can speak Italian: Ciao Flora!"
```

## 3. Speak Portuguese

The type `Portuguese` does not have the trait `Greeter` yet.

First, write the whole `impl` block for it.
The greeting is `Olá <NAME>!`.

Then complete the function `welcome_from_lisbon`.
It takes the name of a visitor, and lets the robot say hello in Portuguese.

```rust
welcome_from_lisbon("Manuela"); // => "I can speak Portuguese: Olá Manuela!"
```

## 4. Say goodbye

The robot should also say goodbye, but not every colleague has the time to add this to their language.

Do three things:

1. Complete the default method `farewell` in the trait.
   It returns `Goodbye, <NAME>!`.
2. Define `farewell` for `Italian`, so that it returns `Arrivederci, <NAME>!`.
3. Complete the function `say_goodbye`.
   It takes a list of names and a reference to any greeter, and returns a farewell for each name.

```rust
say_goodbye(&["Dietrich", "Jutta"], &German); // => ["Goodbye, Dietrich!", "Goodbye, Jutta!"]
say_goodbye(&["Flora"], &Italian); // => ["Arrivederci, Flora!"]
```

## 5. Speak louder

An airport can be noisy.

The struct `Loud` contains another greeter, of any type.
It needs three methods of `Greeter`:

- the name of the language is that of the greeter inside;
- the greeting is that of the greeter inside, in upper case;
- the farewell is that of the greeter inside, in upper case.

The stub has only the first two, and compiles without the third.
So be careful: until you add it, everybody gets the default farewell.

```rust
say_hello("Flora", &Loud { greeter: Italian }); // => "I can speak Italian: CIAO FLORA!"
say_goodbye(&["Flora"], &Loud { greeter: Italian }); // => ["ARRIVEDERCI, FLORA!"]
```
