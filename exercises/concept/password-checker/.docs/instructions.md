# Instructions

Your task is to write a password checker.
It makes sure that the passwords people choose follow the rules of your organization.

The two enums with the things that can go wrong are defined for you.

## 1. Check a password

These are the rules, each with the error for a password that breaks it:

| A password must have                   | Error                    |
| -------------------------------------- | ------------------------ |
| 12 or more characters                  | `TooShort`               |
| at least one upper-case letter         | `MissingUppercaseLetter` |
| at least one lower-case letter         | `MissingLowercaseLetter` |
| at least one digit, from 0 to 9        | `MissingDigit`           |
| at least one of the symbols `!@#$%^&*` | `MissingSymbol`          |

Complete the function `check_password`.
It takes a password.
If the password follows all the rules, the result is `Ok` with the password.
Otherwise it is `Err` with the error for the first rule in the table that is broken.

```rust
check_password("Abcdefghij5#"); // => Ok("Abcdefghij5#")
check_password("abcdefghij5#"); // => Err(MissingUppercaseLetter)
```

## 2. Show a message

Complete the function `status_message`.
It takes a reference to the result of `check_password`, and returns a message for the user:

| Result                   | Message                                 |
| ------------------------ | --------------------------------------- |
| a good password          | `"OK"`                                  |
| `TooShort`               | `"Error: has fewer than 12 characters"` |
| `MissingUppercaseLetter` | `"Error: has no upper-case letter"`     |
| `MissingLowercaseLetter` | `"Error: has no lower-case letter"`     |
| `MissingDigit`           | `"Error: has no digit"`                 |
| `MissingSymbol`          | `"Error: has no symbol"`                |

```rust
status_message(&check_password("Abcdefghijk#")); // => "Error: has no digit"
```

## 3. Read the expiry time

Users can choose after how many days their password expires, from 1 to 365.
They type the number into a text field.

Complete the function `parse_expiry`.
It takes the text, and returns the number of days.
If the text cannot be turned into a `u32`, the error is `NotANumber`.
If the number is less than 1 or more than 365, the error is `OutOfRange`.

```rust
parse_expiry("30"); // => Ok(30)
parse_expiry("400"); // => Err(OutOfRange)
parse_expiry("a month"); // => Err(NotANumber)
```

## 4. Use a default

Complete the function `expiry_or_default`.
It takes the same text, and returns the number of days.
If the text is not valid for any reason, it returns 90.

```rust
expiry_or_default("30"); // => 30
expiry_or_default("never"); // => 90
```
