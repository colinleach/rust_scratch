# Hints

## General

- The [Operator Overloading concept][concept-operator-overloading] has a table of the operators and their traits.
- `self.0` is the number in an amount.
- Do not use the operator on the amounts themselves inside its own method, since that would call the method again, without end.

## 1. Add amounts, and change their sign

- Calculate with the numbers, and put the result into a new amount.

## 2. Work out the change

- The block for `Add` can serve as a model.
- The documentation of [`Sub`][ref-std-sub] shows the name of the method.
- `Sub` has to be brought in with `use`.

## 3. Multiply an amount

- The factor is a plain number.

## 4. Exchange money

- The type of the result is not the same as that of either side.

## 5. Calculate a total

- Start with an amount of 0 in a variable that can change.
- You have implemented `+`, but not `+=`.
- The loop gives references, and the operator needs the amounts themselves.

[concept-operator-overloading]: https://exercism.org/tracks/rust/concepts/operator-overloading
[ref-std-sub]: https://doc.rust-lang.org/std/ops/trait.Sub.html
