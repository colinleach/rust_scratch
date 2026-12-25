# Rust Track Learning Path Roadmap

This document is the plan for the Rust track's concepts and concept exercises.
It lists every planned concept in syllabus order, with what it teaches and which exercise teaches it.
It is a working document for maintainers, and is not shown on the Exercism website.

It is planned and built with Claude Code skills: `syllabus-design` writes and updates it, and `add-concept` and `add-concept-exercise` read it.

The user accepted the order of the concepts on 2026-12-25.
Everything in the roadmap has been written since then, but no person has reviewed the texts and exercises yet.

## Design principles

- **One concept per exercise**: each concept is taught by exactly one concept exercise, and each exercise teaches exactly one concept.
- **Prerequisites form a graph**: every concept except `basics` has one or more prerequisites, and each exercise must be solvable with its own concept plus those up its prerequisite chain.
  The **Prerequisites** lines list only the direct ones.
- **Stable Rust, edition 2024**: everything must run in the test runner's Docker image, which has no network.
- **No C needed**: the syllabus starts from Python, JavaScript or Java, so the stack, the heap and pointers are explained when they first matter.
- **Ownership in small steps**: only numbers, `bool` and text as a whole come before `ownership`, and `references` follows it at once.
  Vectors, structs and methods wait until both are known.
- **Loops before iterators**: students know loops already, and closures and iterator chains need references first.
- **Reuse existing Exercism stories** where they fit, above all those already adapted on the user's other tracks.
- **Stubs compile**: every name and type that the tests use is in the stub, so that a student can do the tasks one at a time.
- **Docs-only concepts**: a concept with no suitable exercise can be written without one, as reference docs to link to.
  Its **Concept Exercise** line says "None: docs only".
  No exercise can list it as a prerequisite, since no exercise teaches it, so its **Prerequisites** only suggest a reading order.

## Open questions

- **Size**: 42 concepts with an exercise, and 5 that are docs only.
- **`strings` before `ownership`**: the early exercises about text take `&str` and return `String`, without explaining the `&` until `references`.
  The other way round, `ownership` would have no simple type to show moves with.
- **Docs only**: `shared-state`, `testing`, `macros`, `async` and `unsafe`.
  `shared-state` is the most likely to deserve an exercise.
- **Left out**: regular expressions, and dates and times, which need crates; procedural macros and the foreign function interface, which are too advanced.

## Concepts

A ✅ marks a concept whose docs are written.
Whether its exercise is written too is recorded in `config.json`, and shown in `flowchart.md`.

### `basics` ✅

- **Prerequisites**: None
- **Teaches**: `fn` with typed parameters and a result type, calling a function, the last expression as the result and what a semicolon changes, `let`, `i32` with `+`, `-` and `*`, `//` comments, `snake_case`, `pub`, and `todo!()` in the stub.
  `about.md` also covers type annotations, unused names, `return`, documentation comments and `const`.
- **Concept Exercise**: *Lasagna* (`lasagna`, existing story, from `julia/lasagna`): compute remaining, preparation and total cooking times with simple functions.

### `booleans` ✅

- **Prerequisites**: `basics`
- **Teaches**: `bool`, `true` and `false`, `!`, `&&` and `||`, precedence, and short-circuit evaluation.
- **Concept Exercise**: *Annalyn's Infiltration* (`annalyns-infiltration`, existing story, from `julia/annalyns-infiltration`): decide which rescue actions are possible.

### `numbers` ✅

- **Prerequisites**: `booleans`
- **Teaches**: Integer types and their ranges, `f64`, literals, no implicit conversion, `as`, integer `/` and `%`, and calling methods such as `floor` and `abs` on a number.
  `about.md` also covers overflow, `checked_` and `wrapping_` methods, rounding errors, and `From` in one sentence.
- **Concept Exercise**: *Currency Exchange* (`currency-exchange`, existing story, from `julia/currency-exchange`): work out exchanged values, numbers of bills and leftovers.
- **Note**: The exercise must not need `if` or comparisons.

### `conditionals` ✅

- **Prerequisites**: `numbers`
- **Teaches**: `==`, `!=`, `<`, `>`, `<=` and `>=`, `if` and `else if` as expressions, both branches having the same type, and conditions having to be `bool`.
- **Concept Exercise**: *Cars, Assemble!* (`cars-assemble`, existing story, from `julia/cars-assemble`): compute success rates and production by speed band.

### `bitwise-operations` ✅

- **Prerequisites**: `conditionals`
- **Teaches**: `&`, `|`, `^`, `!`, `<<` and `>>`, unsigned types, and binary and hexadecimal literals.
- **Concept Exercise**: *Secrets* (`secrets`, existing story, from `julia/secrets`): shift, set, flip and clear bits.

### `loops` ✅

- **Prerequisites**: `conditionals`
- **Teaches**: `let mut`, assignment and `+=`, `while`, `loop` with `break`, and `continue`.
  `about.md` also covers `break` with a value, labels, and shadowing compared with mutation.
- **Concept Exercise**: *Interest is Interesting* (`interest-is-interesting`, existing story, from `cpp/interest-is-interesting`): work out how a savings account grows year by year.

### `ranges` ✅

- **Prerequisites**: `loops`
- **Teaches**: `a..b` and `a..=b`, `for` over a range, `rev`, `step_by`, and `contains`.
- **Concept Exercise**: *Chessboard* (`chessboard`, existing story, from `julia/chessboard`): describe the ranks and files of a chessboard, and count grains of rice on its squares.
- **Note**: `char` ranges need one sentence of explanation.

### `strings` ✅

- **Prerequisites**: `conditionals`
- **Teaches**: String literals and `&str` as a whole, `String`, `len` in bytes, `trim`, `to_uppercase`, `replace`, `contains`, `starts_with`, `to_string`, joining with `+`, slices of ASCII text such as `&s[1..4]`, and comparing strings.
  `about.md` also covers escapes, raw strings and UTF-8.
- **Concept Exercise**: *Log Levels* (`log-levels`, existing story, from `julia/log-levels`): extract the level and message from log lines.
- **Note**: `&str` is presented as one type; `references` explains the `&`.

### `string-formatting` ✅

- **Prerequisites**: `strings`
- **Teaches**: `format!`, names and expressions in `{}`, width, alignment, padding and precision, and `println!`.
- **Concept Exercise**: *Party Robot* (`party-robot`, existing story, from `go/party-robot`): welcome guests and give directions with formatted strings.

### `pattern-matching` ✅

- **Prerequisites**: `strings`
- **Teaches**: `match` on numbers and strings, exhaustiveness, `_`, `|`, ranges, bindings and guards.
- **Concept Exercise**: *Blackjack* (`blackjack`, existing story, from `r/blackjack`): value cards and decide the first move.

### `tuples` ✅

- **Prerequisites**: `pattern-matching`
- **Teaches**: Tuples, `.0`, destructuring in `let`, parameters and `match`, and the unit type `()`.
- **Concept Exercise**: *Tisbury Treasure Hunt* (`tisbury-treasure-hunt`, existing story, from `fsharp/tisbury-treasure-hunt`): extract, match and combine treasure map coordinates.

### `ownership` ✅

- **Prerequisites**: `string-formatting`, `tuples`
- **Teaches**: Each value having one owner, moves on assignment and calls, giving a value back, scope and dropping, `Copy` types, and `clone`.
- **Concept Exercise**: *Cloakroom* (`cloakroom`, existing story, from `idris_scratch/cloakroom`): take in and hand back coats, each exactly once.
- **Note**: The compiler checks the concept, so the signatures in the stub must take and return `String` by value.

### `references` ✅

- **Prerequisites**: `ownership`, `loops`
- **Teaches**: `&T` and `&mut T`, borrowing in place of moving, `*`, the rule of one mutable or many shared references, no dangling references, and `&str` and `&String`.
- **Concept Exercise**: *Election Day* (`election-day`, existing story, from `go/election-day`): count votes through references to shared counters.

### `vectors` ✅

- **Prerequisites**: `references`, `ranges`
- **Teaches**: `Vec<T>`, `vec!`, `push`, `pop`, `insert`, `remove`, `len`, indexing, and passing `&mut Vec<T>`.
  `about.md` also covers arrays and capacity.
- **Concept Exercise**: *Elyse's Enchantments* (`elyses-enchantments`, existing story, from `julia/elyses-enchantments`): manipulate a stack of magic cards.

### `slices` ✅

- **Prerequisites**: `vectors`
- **Teaches**: `&[T]` and `&mut [T]`, ranges as indexes, `for` over a slice, `contains`, and slices accepting arrays and vectors.
  `about.md` also covers `first` and `last`, which return an `Option`.
- **Concept Exercise**: *Bird Watcher* (`bird-watcher`, existing story, from `go/bird-watcher`): total and query daily bird counts, and fix a mistake in place.

### `chars` ✅

- **Prerequisites**: `slices`
- **Teaches**: `char`, `chars`, building a `String` with `push`, tests such as `is_alphabetic`, conversion with `as u32`, and why strings have no indexes.
- **Concept Exercise**: *Squeaky Clean* (`squeaky-clean`, existing story, from `julia/squeaky-clean`): clean up identifiers character by character.

### `structs` ✅

- **Prerequisites**: `references`
- **Teaches**: Defining a `struct`, fields, creating and updating values, field init shorthand, update syntax, `#[derive(Debug, Clone, PartialEq)]`, and tuple structs.
- **Concept Exercise**: *Bandwagoner* (`bandwagoner`, existing story, from `fsharp/bandwagoner`): model sports teams and their coaches.

### `methods` ✅

- **Prerequisites**: `structs`
- **Teaches**: `impl` blocks, associated functions such as `new`, `&self`, `&mut self` and `self`, and `Self`.
- **Concept Exercise**: *Jedlik's Toys* (`jedliks-toys`, existing story, from `go/jedliks-toys`): drive a remote-controlled car, and display its distance and battery.

### `enums` ✅

- **Prerequisites**: `structs`
- **Teaches**: Enums with and without data, matching them exhaustively, and enums compared with structs.
- **Concept Exercise**: *Valentine's Day* (`valentines-day`, existing story, from `fsharp/valentines-day`): choose an activity from a partner's suggestions.

### `options` ✅

- **Prerequisites**: `enums`
- **Teaches**: `Option`, `Some` and `None`, `match`, `if let` and `let else`, `unwrap_or`, `map`, `is_some`, and why there is no null.
- **Concept Exercise**: *Pizza Slices* (`pizza-slices`, existing story, from `swift/pizza-slices`): compute the size of a slice when the input may be missing or invalid.

### `boxes` ✅

- **Prerequisites**: `options`, `methods`, `slices`
- **Teaches**: `Box<T>`, the stack and the heap, recursive types, and matching through a box.
- **Concept Exercise**: *Pizza Pricing* (`pizza-pricing`, existing story, from `fsharp/pizza-pricing`): price pizzas with any number of extras.

### `results` ✅

- **Prerequisites**: `options`, `chars`
- **Teaches**: `Result`, `Ok` and `Err`, error enums, `match`, `parse`, and when to panic.
- **Concept Exercise**: *Password Checker* (`password-checker`, existing story, from `fsharp/password-checker`): check a password against a set of rules.

### `error-propagation` ✅

- **Prerequisites**: `results`, `methods`
- **Teaches**: `?` on `Result` and `Option`, `map_err`, `ok_or`, and stopping at the first error.
- **Concept Exercise**: *Go* (`go`, existing story, from `gleam/go`): apply the rules of the game of Go, and stop at the first broken one.

### `hash-maps` ✅

- **Prerequisites**: `options`, `slices`
- **Teaches**: `HashMap`, `use`, `insert`, `get`, `remove`, `contains_key`, iteration, and its order.
- **Concept Exercise**: *Gross Store* (`gross-store`, existing story, from `go/gross-store`): track units and a customer's bill.

### `entry-api` ✅

- **Prerequisites**: `hash-maps`
- **Teaches**: `entry`, `or_insert`, `or_default`, `or_insert_with` and `and_modify`.
- **Concept Exercise**: *Mecha Munch Management* (`mecha-munch-management`, existing story, from `python/mecha-munch-management`): manage the shopping carts of an app.

### `closures` ✅

- **Prerequisites**: `tuples`, `slices`
- **Teaches**: Anonymous functions, capturing by reference and with `move`, functions as arguments, `Fn`, `FnMut` and `FnOnce`, and returning `impl Fn`.
- **Concept Exercise**: *Coordinate Transformation* (`coordinate-transformation`, existing story, from `clojure/coordinate-transformation`): build reusable transformations of coordinates.

### `iterators` ✅

- **Prerequisites**: `closures`
- **Teaches**: `iter`, `into_iter` and `iter_mut`, laziness, `map`, `filter`, `enumerate`, `zip`, `any`, `all`, `sum`, and `collect`.
- **Concept Exercise**: *Cheese Club* (`cheese-club`, existing story, from `julia/cheese-club`): classify customers and transform their ratings.

### `folds` ✅

- **Prerequisites**: `iterators`, `options`
- **Teaches**: `fold`, `reduce`, `try_fold` in `about.md`, and choosing between a fold, a loop and `sum`.
- **Concept Exercise**: *Librarian's Ledger* (`librarians-ledger`, existing story, from `factor/librarians-ledger`): work out patrons' balances from their fines and payments.

### `hash-sets` ✅

- **Prerequisites**: `hash-maps`, `iterators`
- **Teaches**: `HashSet`, `insert` giving a `bool`, `contains`, union, intersection and difference.
- **Concept Exercise**: *Gotta Snatch 'Em All* (`gotta-snatch-em-all`, existing story, from `elm/gotta-snatch-em-all`): collect and trade cards.

### `generics` ✅

- **Prerequisites**: `options`, `methods`, `slices`
- **Teaches**: Type parameters on functions, structs, enums and `impl` blocks, and what the compiler makes of them.
- **Concept Exercise**: *Treasure Chest* (`treasure-chest`, existing story, from `elm/treasure-chest`): keep any kind of treasure in a chest with a password.

### `traits` ✅

- **Prerequisites**: `generics`, `string-formatting`
- **Teaches**: Defining and implementing a trait, default methods, trait bounds, `impl Trait` and `where`.
- **Concept Exercise**: *Airport Robot* (`airport-robot`, existing story, from `go/airport-robot`): greet travellers in different languages through one trait.

### `ordering` ✅

- **Prerequisites**: `traits`, `iterators`
- **Teaches**: `PartialEq`, `Eq`, `PartialOrd` and `Ord`, deriving them, `cmp`, `Ordering`, `sort_by` and `sort_by_key`, and `total_cmp`.
- **Concept Exercise**: *Blorkemon Cards* (`blorkemon-cards`, existing story, from `elm/blorkemon-cards`): compare and sort trading cards.

### `operator-overloading` ✅

- **Prerequisites**: `traits`
- **Teaches**: `Add`, `Sub`, `Mul` and `Neg`, associated types, and traits between different types.
- **Concept Exercise**: *Hyperia Forex* (`hyperia-forex`, existing story, from `csharp/hyperia-forex`): calculate with amounts of money in a currency.

### `conversions` ✅

- **Prerequisites**: `traits`, `error-propagation`
- **Teaches**: `From` and `Into`, `TryFrom`, `FromStr`, and `Display`.
- **Concept Exercise**: *Magical Measurements* (`magical-measurements`, existing story, from `cairo/magical-measurements`): convert between units of measurement.

### `implementing-iterators` ✅

- **Prerequisites**: `traits`, `iterators`
- **Teaches**: The `Iterator` trait, `next`, `type Item`, infinite iterators, `take` and `take_while`.
- **Concept Exercise**: *Lucas Numbers* (`lucas-numbers`, existing story, from `elixir/lucas-numbers`): generate a sequence like the Fibonacci numbers, as far as it is needed.

### `lifetimes` ✅

- **Prerequisites**: `generics`, `iterators`
- **Teaches**: What a lifetime says, elision, naming lifetimes in functions and structs, and `'static`.
- **Concept Exercise**: *Poetry Club* (`poetry-club`, existing story, from `swift/poetry-club`): pick lines and phrases out of poems without copying them.
- **Note**: The compiler checks the concept, so the signatures and a struct in the stub return borrowed text.

### `trait-objects` ✅

- **Prerequisites**: `traits`, `boxes`
- **Teaches**: `dyn Trait`, `Box<dyn Trait>` and `&dyn Trait`, collections of mixed types, and the choice between generics and trait objects.
- **Concept Exercise**: *Remote Control Competition* (`remote-control-competition`, existing story, from `java/remote-control-competition`): race different kinds of remote-controlled cars.

### `reference-counting` ✅

- **Prerequisites**: `boxes`
- **Teaches**: `Rc<T>`, `Rc::clone`, counts, shared ownership, cycles and `Weak`.
- **Concept Exercise**: *Power of Troy* (`power-of-troy`, existing story, from `cpp/power-of-troy`): share magical powers between the people of Troy.

### `interior-mutability` ✅

- **Prerequisites**: `reference-counting`, `results`
- **Teaches**: `Cell` and `RefCell`, `borrow` and `borrow_mut`, a panic in place of a compile error, and `Rc<RefCell<T>>`.
- **Concept Exercise**: *Visitors' Book* (`visitors-book`, new story): keep a guest book that several guides write in.
- **Note**: A new story, since none was found.

### `modules` ✅

- **Prerequisites**: `methods`, `options`
- **Teaches**: `mod`, `pub`, private fields, `use`, paths, `super` and `crate`, and re-exports.
- **Concept Exercise**: *Red vs. Blue: Darwin Style* (`red-vs-blue-darwin-style`, existing story, from `cairo/red-vs-blue-darwin-style`): keep two teams' code apart in modules.

### `crates` ✅

- **Prerequisites**: `modules`, `slices`, `chars`
- **Teaches**: `Cargo.toml`, dependencies, versions, reading a crate's docs, and random numbers with `rand`.
- **Concept Exercise**: *Captain's Log* (`captains-log`, existing story, from `julia/captains-log`): generate random planets, registry numbers and stardates.
- **Note**: The stub's `Cargo.toml` must already name `rand`.

### `threads` ✅

- **Prerequisites**: `iterators`, `reference-counting`, `results`
- **Teaches**: `thread::spawn` and `join`, `move` closures, `thread::scope`, channels, and `Send` and `Sync` in a sentence.
- **Concept Exercise**: *Quayside Crew* (`quayside-crew`, existing story, from `factor/quayside-crew`): share the unloading of ships between workers.
- **Note**: Tests must not depend on timing.

### `shared-state` ✅

- **Prerequisites**: `threads`, `interior-mutability`
- **Teaches**: `Arc`, `Mutex`, `RwLock`, atomics, and deadlock.
- **Concept Exercise**: None: docs only

### `testing` ✅

- **Prerequisites**: `modules`, `results`
- **Teaches**: `#[test]`, `assert_eq!`, `#[should_panic]`, unit and integration tests, and doctests.
- **Concept Exercise**: None: docs only

### `macros` ✅

- **Prerequisites**: `pattern-matching`, `vectors`
- **Teaches**: `macro_rules!`, patterns with repetition, and derive macros from the outside.
- **Concept Exercise**: None: docs only

### `async` ✅

- **Prerequisites**: `threads`, `traits`
- **Teaches**: `async fn`, `.await`, futures being lazy, and the need for a runtime.
- **Concept Exercise**: None: docs only

### `unsafe` ✅

- **Prerequisites**: `references`, `traits`
- **Teaches**: What `unsafe` allows, raw pointers, and safe wrappers.
- **Concept Exercise**: None: docs only
