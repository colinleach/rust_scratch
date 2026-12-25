# Hints

## General

- The [Modules concept][concept-modules] explains what can be used from where.
- The Rust book has a section about [paths][ref-book-paths].

## 1. Build the motor of the red team

- Numbers have a method that returns the smaller one of two, [`min`][ref-std-min].

## 2. Build the motor of the blue team

- A constant without `pub` can be used only in its own module, and in those inside of it.

## 3. Report on the motors

- A module can use the private parts of the modules around it, and so also a private field.

## 4. Find the winner

- Outside of the modules, you can only use what is public.

## 5. Hire a referee

- A new module starts with `mod`, and its name.
- Inside of it, `Team` is not known.
  Bring it in with [`use`][ref-book-use], and a path that starts with `super` or `crate`.
- The function needs a `pub`, but the module does not.

[concept-modules]: https://exercism.org/tracks/rust/concepts/modules
[ref-book-paths]: https://doc.rust-lang.org/book/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html
[ref-book-use]: https://doc.rust-lang.org/book/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html
[ref-std-min]: https://doc.rust-lang.org/std/cmp/trait.Ord.html#method.min
