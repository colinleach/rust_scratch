# Introduction

## Modules

A *module* is a part of a program with a name, which contains functions, types and other modules:

```rust
mod kitchen {
    pub fn cook(dish: &str) -> String {
        format!("{dish} with {}", side_dish())
    }

    fn side_dish() -> String {
        "rice".to_string()
    }
}

kitchen::cook("curry"); // => "curry with rice"
```

From outside, you write the name of the module, `::`, and the name of the item.
Two modules can use the same names without a conflict.

### Private and public

Everything in a module is *private*, unless it is marked with `pub`.
Code outside cannot use what is private:

```rust
kitchen::side_dish(); // Error: function `side_dish` is private
```

The fields of a struct are private as well, unless each has its own `pub`.
Then only the module can create or change such a value, and can make sure that it is always valid:

```rust
mod bank {
    pub struct Account {
        balance: u32,
    }

    impl Account {
        pub fn new() -> Self {
            Self { balance: 0 }
        }

        pub fn deposit(&mut self, amount: u32) {
            self.balance += amount;
        }

        pub fn balance(&self) -> u32 {
            self.balance
        }
    }
}

let mut account = bank::Account::new();
account.deposit(50);
account.balance(); // => 50
```

```rust
account.balance = 1_000_000; // Error: field `balance` of struct `Account` is private
```

The variants of a public enum are always public.

### Paths and `use`

`use` brings a name into the current module, so that you can leave out the path.
With `as`, it gets another name:

```rust
use bank::Account;
use kitchen::cook as prepare;

Account::new().balance(); // => 0
prepare("fish"); // => "fish with rice"
```

Inside a module, the names from outside are not known.
Two special words lead there:

- `super` is the module around this one;
- `crate` is the outermost module of the program.

```rust
mod shop {
    pub fn price() -> u32 {
        20
    }

    const DELIVERY: u32 = 5;

    pub mod online {
        pub fn price() -> u32 {
            super::price() + super::DELIVERY
        }
    }
}

shop::online::price(); // => 25
```

An inner module can use everything of the modules around it, even what is private.
So `online` can use the constant `DELIVERY`, which has no `pub`.
It does not work the other way round.

`use` also accepts these words.
Each module needs its own `use`, even if the module around it has the same one:

```rust
mod bakery {
    pub enum Size {
        Small,
        Large,
    }

    pub mod orders {
        use super::Size;

        pub fn price(size: Size) -> u32 {
            match size {
                Size::Small => 3,
                Size::Large => 5,
            }
        }
    }
}

bakery::orders::price(bakery::Size::Large); // => 5
```
