# About

Every operator stands for a method of a [trait][concept-traits] in the module [`std::ops`][ref-std-ops].
By implementing the trait, you give the operator to a type of your own:

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(i32);

impl Add for Meters {
    type Output = Meters;

    fn add(self, other: Meters) -> Meters {
        Meters(self.0 + other.0)
    }
}

Meters(3) + Meters(4); // => Meters(7)
```

Without this block, the compiler refuses:

```rust
struct Liters(i32);
let total = Liters(3) + Liters(4); // Error: cannot add `Liters` to `Liters`
```

You can only use the operators that Rust has, with the precedence that they have.
There is no way to define a new one.

## The traits

| Operator                   | Trait                       | Method                      |
| -------------------------- | --------------------------- | --------------------------- |
| `a + b`                    | [`Add`][ref-std-add]        | `add`                       |
| `a - b`                    | [`Sub`][ref-std-sub]        | `sub`                       |
| `a * b`                    | [`Mul`][ref-std-mul]        | `mul`                       |
| `a / b`, `a % b`           | `Div`, `Rem`                | `div`, `rem`                |
| `-a`, `!a`                 | [`Neg`][ref-std-neg], `Not` | `neg`, `not`                |
| `a & b`, `a \| b`, `a ^ b` | `BitAnd`, `BitOr`, `BitXor` | `bitand`, `bitor`, `bitxor` |
| `a << b`, `a >> b`         | `Shl`, `Shr`                | `shl`, `shr`                |
| `a += b`                   | `AddAssign`                 | `add_assign`                |
| `a[i]`                     | `Index`, `IndexMut`         | `index`, `index_mut`        |
| `*a`                       | `Deref`, `DerefMut`         | `deref`, `deref_mut`        |

`==` and `<` belong to the traits of the [Ordering concept][concept-ordering].
`&&`, `||` and `=` cannot be changed.

## Associated types

`Output` is an *associated type*: a type that is a part of the trait, and that each implementation chooses.
In the signatures, `Self::Output` stands for it.

The trait is defined like this:

```rust,ignore
trait Add<Rhs = Self> {
    type Output;

    fn add(self, rhs: Rhs) -> Self::Output;
}
```

`Rhs` stands for "right-hand side".
It is a type parameter with a default: `Add` alone means `Add<Self>`.

The caller chooses a type parameter, and a type can implement `Add<Meters>` and `Add<i32>` at the same time.
An associated type follows from the two sides.

## Different types

```rust
use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq)]
struct SquareMeters(i32);

impl Mul<i32> for Meters {
    type Output = Meters;

    fn mul(self, factor: i32) -> Meters {
        Meters(self.0 * factor)
    }
}

impl Mul for Meters {
    type Output = SquareMeters;

    fn mul(self, other: Meters) -> SquareMeters {
        SquareMeters(self.0 * other.0)
    }
}

Meters(3) * 5; // => Meters(15)
Meters(3) * Meters(5); // => SquareMeters(15)
```

The compiler now checks the units: a length plus an area is an error.

The order matters.
For `5 * Meters(3)`, you would write `impl Mul<Meters> for i32`, which is allowed since `Meters` is yours.

## Values and references

The methods take `self` by value.
For a small type, derive `Copy`, and there is nothing to think about.

A type that is not `Copy` would be moved by each `+`.
For such types, the traits are often implemented for references as well, with `impl Add for &Matrix`, so that `&a + &b` works.
A `String` shows another way: `text + &other` takes the left side, and only borrows the right one.

## Assignment

`a += b` changes `a` in place, and has a trait of its own:

```rust
use std::ops::AddAssign;

impl AddAssign for Meters {
    fn add_assign(&mut self, other: Meters) {
        self.0 += other.0;
    }
}

let mut height = Meters(3);
height += Meters(4);
height; // => Meters(7)
```

It is not defined by `Add`, so implement both if you need both.

## Sums

The method `sum` of [iterators][concept-iterators] needs the trait [`Sum`][ref-std-sum], which `Add` does not give you either.
A [fold][concept-folds] always works:

```rust
[Meters(1), Meters(2), Meters(3)].into_iter().fold(Meters(0), Meters::add); // => Meters(6)
```

## When to use it

Implement an operator only if everybody can guess what it does.
Amounts, distances, points and matrices have a natural `+`.
For anything else, a method with a good name is clearer.

[concept-folds]: https://exercism.org/tracks/rust/concepts/folds
[concept-iterators]: https://exercism.org/tracks/rust/concepts/iterators
[concept-ordering]: https://exercism.org/tracks/rust/concepts/ordering
[concept-traits]: https://exercism.org/tracks/rust/concepts/traits
[ref-std-add]: https://doc.rust-lang.org/std/ops/trait.Add.html
[ref-std-mul]: https://doc.rust-lang.org/std/ops/trait.Mul.html
[ref-std-neg]: https://doc.rust-lang.org/std/ops/trait.Neg.html
[ref-std-ops]: https://doc.rust-lang.org/std/ops/index.html
[ref-std-sub]: https://doc.rust-lang.org/std/ops/trait.Sub.html
[ref-std-sum]: https://doc.rust-lang.org/std/iter/trait.Sum.html
