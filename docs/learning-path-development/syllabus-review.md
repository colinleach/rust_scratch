# Review of the syllabus

This is a review of the whole concept syllabus from a student's point of view, made with the skill `review-syllabus`.
It is for maintainers.
Nearly all the findings have been applied: see "Decisions" at the end, which also lists the few that were not.

## Method

- **Date**: 2026-12-25.
- **Commit**: `7e9a7fe`, with a clean working tree.
- **Scope**: all 47 concepts and all 42 concept exercises. Practice exercises were left out.
- **Reviewers**: eight fresh agents, seven playing students and one looking at the structure.
  The students read a snapshot without design notes or exemplars, and saw an exemplar only after running an attempt.
- **Confirmation**: every finding under "Must fix" was checked again after the reviews, as its table says.
  Suggestions and nits are the reviewers' own, and were not all checked again.
  Where one says that a wrong solution passes the tests, the reviewer ran that solution.
- **Dropped or changed**: no Must Fix finding turned out to be false.
  One was lowered to a suggestion: the vector in the introduction of `enums`, which stops nobody.

| Batch | Concepts |
| ----- | -------- |
| 1 | `basics`, `booleans`, `numbers`, `conditionals`, `bitwise-operations`, `loops`, `ranges` |
| 2 | `strings`, `string-formatting`, `pattern-matching`, `tuples`, `ownership`, `references`, `vectors` |
| 3 | `slices`, `chars`, `structs`, `methods`, `enums`, `options`, `boxes` |
| 4 | `results`, `error-propagation`, `hash-maps`, `entry-api`, `closures`, `iterators`, `folds` |
| 5 | `hash-sets`, `generics`, `traits`, `ordering`, `operator-overloading`, `conversions`, `implementing-iterators` |
| 6 | `lifetimes`, `trait-objects`, `reference-counting`, `interior-mutability`, `modules`, `crates` |
| 7 | `threads`, `shared-state`, `testing`, `macros`, `async`, `unsafe` |

## Summary

The syllabus is sound.
The order works, ownership comes before everything that needs it, and all 42 exercises could be solved from the docs.
22 of them passed on the first run, and the other 20 first failed to compile.
Three of those 20 were mistakes that the reviewer of batch 1 made on purpose, as a beginner might.
In nearly every case, the compiler's message or a hint led to the fix.

It is not ready for students yet:

- The 15 findings under "Must fix" are all small, but `threads` cannot be done with only what its prerequisites teach.
- The script that checks the docs does not really check expected compiler errors, and that had hidden two wrong ones.
- The practice exercises are not connected to the concepts, and no person has read the syllabus.

## Must fix

Paths of concepts and exercises are relative to `concepts/` and `exercises/concept/`.

| # | File | Problem | Fix | Confirmed by |
| - | ---- | ------- | --- | ------------ |
| 1 | `scripts/check_concept_docs.py` | An `// Error:` message is not really checked if the comment is on the line that the compiler complains about. The compiler quotes that line, comment included, so the script finds the message in its own comment. | Remove these comments from the code before compiling it. | `let x: u32 = "a"; // Error: XX nonsense` passes |
| 2 | `numbers/about.md:73` | The message "cannot divide a float by an integer" is not the compiler's. | ``cannot divide `{float}` by `{integer}` `` | All 72 error claims, compiled without the comments |
| 3 | `ranges/about.md:92` | The message "is not satisfied" is not the compiler's. | "is not an iterator" | As for 2 |
| 4 | `quayside-crew` in `config.json`, and the roadmap | `results` is not a prerequisite, but task 3 and nearly every example of `threads` need `Result`. | Add `results` to the prerequisites. The tree gets no deeper. | Read in the introduction, task 3 and the roadmap |
| 5 | `threads/introduction.md:14` and others | `unwrap()` is in nearly every example, but no introduction teaches it. | Teach it in `options` (on `None`) and `results` (on `Err`). | Search of all the introductions |
| 6 | `quayside-crew/.docs/instructions.md` | The story is about crates, but `crate` is a keyword, so `for crate in crates` gives puzzling errors. | Warn about it under task 2, or call them boxes. | Compiled |
| 7 | `secrets/.docs/instructions.md:76` | Step 1 of `decrypt` clears the two rightmost bits, which the shift in step 3 throws away anyway. So it never has an effect, and no test can notice if it is missing. | Clear bits that matter, for example the two leftmost, and change the example, the exemplar and the tests of task 6. | Reasoning; the reviewer's solution without the step passed |
| 8 | `chessboard/.docs/instructions.md:55` | Square 1 of the first rank is A1, which is a dark square, not a light one. | Exchange "light" and "dark" in the text, the hints, the function name, the tests and the exemplar. | The standard board |
| 9 | `captains-log/tests/captains_log.rs:58` | Rounding can give 42000.0, the mistake that the hints warn about, but 5000 draws find it only about 22% of the time. So the same wrong solution passes or fails by luck. | Use about 100,000 draws in this test. | 12 runs of such a solution: 9 passed, 3 failed |
| 10 | `ordering/introduction.md:77` | "Each one needs those above it" is false: `PartialOrd` does not need `Eq`. | "`Ord` needs the three others, so derive all four." | A struct with an `f64` derives `PartialEq, PartialOrd` |
| 11 | `implementing-iterators/about.md:64` | The text says `checked_add`, and the example uses `checked_mul`. | Write `checked_mul`. | Read |
| 12 | `closures/about.md:154` | "A function cannot return one of two different closures", and a vector cannot hold them, is false for closures that capture nothing. | Limit both sentences to closures that capture variables. | Compiled and ran |
| 13 | `unsafe/about.md:70` | "The body needs a block of its own" is false: without it, there is only a warning. | "The compiler warns if the body has no `unsafe` block of its own." | Compiled and ran |
| 14 | `string-formatting/about.md:127` | It says that the website does not show what the code prints. The test runner does report the output of failed tests, and `exercises/shared/.docs/debug.md` tells students so. `CLAUDE.md` and `introduction.md:53` of the concept have the same mistake. | Say that the output of failed tests is shown, in all three places. | `println!` in `lasagna`: output reported for the failed tests, none for the passed ones. The website itself was not checked. |
| 15 | `visitors-book/.meta/config.json:18` | `"forked_from": ["new"]` is not an exercise of a track. | Remove the key. | Read; all the others are `<track>/<slug>` |

Two more findings were tagged Must Fix, and need little work:

- `vectors/about.md:153`: arrays "need no memory of their own" is misleading, since `[u32; 3]` takes 12 bytes.
  Say that their values are stored directly in the variable, and not in a separate piece of memory.
- No page links to `testing`, `macros` or `unsafe`, which have no exercise either, so students can hardly find them (confirmed by a search).
  Good places are the `about.md` of `basics` (for `testing` and `macros`), of `modules` (`testing`), and of `references` or `interior-mutability` (`unsafe`), and `docs/TESTS.md` (`testing`).

## Themes

These cause most of the smaller findings, and fixing them once is better than fixing each place.

1. **Small things used before any introduction teaches them.**
   Most are only in an `about.md`, which a student may not have read.

   | What | Used by | Where to teach it |
   | ---- | ------- | ----------------- |
   | `usize` | `ownership`, `options`, `slices` | one sentence beside `len` in `strings` |
   | `{:?}` | stubs of `tisbury-treasure-hunt`, `cloakroom`, `elyses-enchantments`, `bird-watcher` and others | a row in the table of `string-formatting`; `tuples` is on another branch, and needs its own |
   | `unwrap`, `panic!` | `threads`, `shared-state`, and instructions of `poetry-club`, `power-of-troy` and `remote-control-competition` | `options` and `results` |
   | `const` | exemplar of `cars-assemble`, a hint of `red-vs-blue-darwin-style`, stubs of `captains-log` and `quayside-crew` | `conditionals`, where the 221 needs a name |
   | tuple structs, associated types | `conversions`; also `implementing-iterators` for the second | `traits`, which leads to both; now only `operator-overloading` has them |
   | `sort`, `last`, `next`, `join`, `min`, `max`, `cloned` | `gross-store`, `gotta-snatch-em-all`, `go`, `poetry-club`, `visitors-book`, `librarians-ledger` | a sentence and an example at each place of use |
   | `i64`, `u8`, `u16` | `hyperia-forex`, `magical-measurements` | one sentence in `numbers` |

2. **One `&` or `*` too many or too few.**
   This was the most common cause of failed runs, in `chessboard`, `squeaky-clean`, `go`, `gross-store`, `mecha-munch-management`, `coordinate-transformation`, `librarians-ledger` and `remote-control-competition`.
   The examples of `hash-maps` and `trait-objects` loop over `&ages` and `&mut animals`, but in the exercises students have a parameter that is a reference already.
   Say so in `references`, and name the fix in the hints of the exercises above.

3. **Described in words, but never shown as code**, although an exercise needs it:
   changing a field through `&mut` (`structs`), `mut self` (`methods`), methods with `self` on a box (`boxes`), `zip` (`iterators`), sorting (`hash-maps`, `hash-sets`), `try_borrow_mut` (`interior-mutability`), a pattern such as `|(x, y)|` (`closures`), and a parameter that has to change (`loops`).

4. **Tests that let wrong solutions pass**, each confirmed by the reviewer with such a solution, apart from `password-checker` and `squeaky-clean`, where a right and a wrong reading both pass:
   - `bandwagoner`, task 5: comparing only the coach and the statistics;
   - `valentines-day`, task 4: turning `Chill` or `BoardGame` into a walk;
   - `tisbury-treasure-hunt`, task 5: ignoring steps that go south only;
   - `magical-measurements`: accepting `"250drops"` without a space;
   - `captains-log`, task 3: always returning `41000.5`;
   - `password-checker` and `squeaky-clean`: `is_numeric`, which also takes `²`, in place of the digits 0 to 9.

5. **Exercises close to the introduction's examples**, so that a student can copy more than think: `mecha-munch-management` most of all, and parts of `treasure-chest`, `quayside-crew`, `hyperia-forex` and `annalyns-infiltration`.
   Changing the example in the introduction is often cheaper than changing the exercise.

6. **Exemplars that are not quite models.**
   Eight lack blank lines between items, which `rustfmt` does not add: `airport-robot`, `blorkemon-cards`, `captains-log`, `cars-assemble`, `hyperia-forex`, `pizza-slices`, `quayside-crew` and `red-vs-blue-darwin-style`.
   Some use what the student has not met: `?` in `remote-control-competition`, `f64::from` in `captains-log`, `Option::copied` in `librarians-ledger` and `blorkemon-cards`, `into_iter` and `extend` in `gotta-snatch-em-all`, `@` in `password-checker`.

7. **Uses of another branch** in an introduction: `chars()` in `entry-api`, `iterators` and `hash-sets`; "trait" in `crates`; vectors in `enums`; `copied` on an `Option` in `interior-mutability`; and the word *crate* in `async`.
   Adding `chars` as a prerequisite of `iterators` and `entry-api` would not make the tree deeper.

## Findings by concept

Each entry has the verdict, how the attempt went, and then the suggestions and nits.
Findings from the table above are not repeated, except for a reference such as "no. 7".

### `basics` (`lasagna`)

Ready. Passed on the first run, with nothing to guess.

- **Suggestion** `tests/lasagna.rs:16`: none of the instructions' examples for tasks 2 to 4 is tested. Use their values.
- **Suggestion** `introduction.md:96`: "Replace the whole line" does not fit a `todo!` that takes three lines.
- **Nit** `introduction.md:73`, `about.md:124`: the naming conventions read as rules. Add "By convention".

### `booleans` (`annalyns-infiltration`)

Ready. Passed on the first run. The tests of task 4 are exhaustive.

- **Suggestion** `introduction.md:24`: `is_dry && !is_windy` has the shape of the answer to task 3. Use another combination.
- **Nit** `introduction.md:43`: show naming a part with `let`, as `about.md:41` does.

### `numbers` (`currency-exchange`)

Minor fixes, with no. 2. Two runs; the first multiplied an `f64` by a `u32`, on purpose, and the hint covers it.

- **Suggestion** `about.md:138`: if the compiler can work out an overflow, it is a compile error, not a panic. The page's own `2 - 3` shows this.
- **Suggestion** `introduction.md:9`: say what happens if a subtraction of `u32` goes below zero.
- **Suggestion** `about.md:94`: "the literal needs a type" is contradicted by `3.min(8)` at line 184.
- **Nit** `introduction.md:13`, `about.md:38`: `1e3` and `2_f64` are floating-point numbers without a point.
- **Nit** `about.md:12`: write out the limits of `i32`.

### `conditionals` (`cars-assemble`)

Minor fixes. Passed on the first run.

- **Suggestion** `introduction.md:40`: show an `if` after `let`, with its semicolon.
- **Suggestion** `about.md:25`: mention that `a as u32 < b` does not compile without parentheses.
- **Suggestion** `tests/cars_assemble.rs:71,101`: test speed 6, the example of the instructions.
- The exemplar's `const` is in theme 1.

### `bitwise-operations` (`secrets`)

Minor fixes, apart from no. 7. Passed on the first run.

- **Suggestion** `introduction.md:41`: say that a shift is an exception to the rule that both sides have the same type.
- **Nit** `hints.md`: failed tests show numbers in base ten, so suggest converting them to binary.

### `loops` (`interest-is-interesting`)

Minor fixes. The first run assigned to a parameter, on purpose, and the second passed. A third, also on purpose, showed that an endless loop is reported as a timeout.

- **Suggestion** `introduction.md:12`: say that a parameter cannot change either, and show `let mut height = height;`. Task 3 needs it, and it is the most useful change here.
- **Suggestion** `introduction.md:29`: `days_to_fill` has the structure of task 4. Use a loop with another aim.
- **Nit** `introduction.md:46`: define *variable* where it is first used.
- **Nit** `introduction.md:66`: leave `continue` to `about.md`.

### `ranges` (`chessboard`)

Minor fixes, apart from nos. 3 and 8. Two runs; the first left out an `&`, on purpose.

- **Suggestion** `introduction.md:26`: say that `1..1` is empty, and that `1..=1` has one value. Task 4 needs this.
- **Suggestion** `about.md:123`: a stored range cannot be used again after a `for` loop over it.
- **Suggestion** `introduction.md:41`: leave `rev` to `about.md`, since this is the fullest page of its batch.
- **Nit** `about.md:142`: explain the `*` in `*faces.start()`.

### `strings` (`log-levels`)

Minor fixes. Passed on the first run.

- **Suggestion** `hints.md:7`: cover the error "expected `&str`, found `String`", which anyone who tries `replace` gets, and which leads to a dead end.
- **Suggestion** `introduction.md:36`: say that `trim` gives a `&str`, and removes line breaks, too.
- **Suggestion** `introduction.md:53`: "The `&` is needed" is not true if a method call follows, as in `title[4..].to_uppercase()`.

### `string-formatting` (`party-robot`)

Ready, apart from no. 14. Passed on the first run.

- **Suggestion** `introduction.md:30`: say that a width puts text on the left, and numbers on the right.
- **Nit** `introduction.md:34`: say that the value is rounded.

### `pattern-matching` (`blackjack`)

Ready. Two runs; the first forgot the values above 22, which is what the concept teaches.

- **Suggestion** `introduction.md:57`: say that an arm with a guard does not count when the compiler checks that every value is covered.
- **Nit** `about.md:70`: `format!` is on another branch.

### `tuples` (`tisbury-treasure-hunt`)

Minor fixes. Passed on the first run.

- **Suggestion** `tests/tisbury_treasure_hunt.rs:95`: add a test with steps to the south only (theme 4).
- **Suggestion** `introduction.md:60`: explain the pattern `25..`.
- **Nit** `about.md:28,131`: `mut` and `println!` are on other branches, so link them.

### `ownership` (`cloakroom`)

Minor fixes. Two runs; the first gave "borrow of moved value", the lesson of the exercise.

- **Suggestion** `introduction.md:37`: the key example returns a `usize`, which nothing has explained (theme 1).
- **Nit** `about.md:24`: a moved `String` also passes on its capacity.

### `references` (`election-day`)

Minor fixes. Two runs; the first did not know how to write an arm that does nothing.

- **Suggestion** `introduction.md:62`: the borrowing rule has no code. Move the first example of `about.md:103` here.
- **Suggestion** `introduction.md:60`: say that a reference is passed on as it is, without another `&`.
- **Suggestion** `introduction.md:48`: arithmetic does not need the `*`, but changes and comparisons do.
- **Suggestion** `introduction.md:42`: mention `()`, which compiler messages use for "nothing".
- **Nit** `introduction.md:52`: `clippy` warns about `*price = *price * 2`.

### `vectors` (`elyses-enchantments`)

Minor fixes. Two runs; the first returned the result of `pop` by mistake. An easy exercise, which is acceptable for a first collection.

- **Suggestion** `introduction.md:51`: say that `pop` returns something, and that a semicolon throws it away.
- **Suggestion** `introduction.md:65`: name the slice, and explain `&[1, 2, 4]`, which the instructions use.
- **Suggestion** `instructions.md`: one task that combines two operations would give more practice.
- **Suggestion** `about.md:48`: "There are no negative positions, as in Python" is ambiguous.

### `slices` (`bird-watcher`)

Minor fixes. Passed on the first run.

- **Suggestion** `introduction.md:66`: `scores[position] += position;` works only because the numbers become `usize`. With a `Vec<u32>` it does not compile.
- **Suggestion** `introduction.md:45`: show the error that comes from leaving out the `*`.
- **Nit** `about.md:114`: the example of `concat` is cryptic.

### `chars` (`squeaky-clean`)

Minor fixes. Two runs; the first left out the `&` of `push_str`.

- **Suggestion** `instructions.md:10,25`: say what counts as a digit (theme 4).
- **Suggestion** `hints.md:21`: say that `push_str` takes a `&str`.
- **Nit** `about.md:75`: "either of these" is unclear.

### `structs` (`bandwagoner`)

Minor fixes. Passed on the first run.

- **Suggestion** `tests/bandwagoner.rs:62`: add a test with teams that differ only in name (theme 4).
- **Suggestion** `instructions.md:13`: say whether `wins` and `losses` should be `pub`.
- **Suggestion** `introduction.md:50`: show a field that changes through a `&mut` (theme 3).

### `methods` (`jedliks-toys`)

Minor fixes to the introduction; the exercise is excellent. Two runs; the first wrote `{self.distance}` in a format string.

- **Suggestion** `introduction.md:56`: explain `mut self`, or leave it out.
- **Suggestion** `introduction.md:77`: the text about `pub` methods does not fit the example, which has none.
- **Suggestion** `introduction.md:70`: *associated function* is defined differently from `about.md:87`, which is right.
- **Nit** `about.md:89`: students have not used `String::new()` yet.

### `enums` (`valentines-day`)

Minor fixes. Passed on the first run.

- **Suggestion** `introduction.md:40`: "so a vector can hold a mixture" relies on another branch.
- **Suggestion** `tests/valentines_day.rs:137`: test `Chill`, an example of the instructions, and `BoardGame` (theme 4).
- **Suggestion** `about.md:56`: "There is no other way to get at the data" is contradicted by `if let` at line 94.

### `options` (`pizza-slices`)

Minor fixes. Passed on the first run; the edge cases are well chosen.

- **Suggestion** `introduction.md:63`: explain `return`, which appears here first.
- **Suggestion**: teach `unwrap` under "Shortcuts" (no. 5).
- **Nit** exemplar: a blank line after the `use` line.

### `boxes` (`pizza-pricing`)

Minor fixes. Passed on the first run, and the best match of concept and exercise in its batch.

- **Suggestion** `about.md:69`: "A loop has no such limit" misleads, since dropping a very long chain is recursive and also overflows the stack. The reviewer saw this with 500,000 dolls.
- **Suggestion** `introduction.md:50`: say that methods with `self` move the value out of the box.

### `results` (`password-checker`)

Minor fixes. Passed on the first run.

- **Suggestion** `tests/password_checker.rs:52`: test a numeral such as `²` (theme 4).
- **Suggestion** `hints.md:10`: show `|` and the arm `_ => {}`.
- **Nit** `about.md:84`: "the reason of the failure" should be "the reason for the failure".
- **Nit** exemplar: a guard would avoid `@`.

### `error-propagation` (`go`)

Minor fixes, and a very good fit. Two runs; the first compared an `Option<Point>` with a `&Point`.

- **Suggestion** `introduction.md:80`: explain `last`, which task 5 needs.
- **Suggestion** `instructions.md:35`: optionally, mention that `ko` holds a `Point`, and the parameter is a reference.
- **Nit** exemplar: write `parse::<u32>()`, the form that students know.

### `hash-maps` (`gross-store`)

Minor fixes. Two runs; the first wrote `in &bill` for a parameter that is a reference already.

- **Suggestion** `introduction.md:68`: show `sort`, and say that it returns nothing.
- **Suggestion** `introduction.md:57`: explain the loop over a parameter, and use both names of the pattern.

### `entry-api` (`mecha-munch-management`)

Minor fixes. Three runs, all because of task 4: a map without a type, and a missing `*`.

- **Suggestion** `introduction.md:28`: count words, not characters, since `chars` is on another branch.
- **Suggestion** `hints.md:25`: mention both problems of task 4.
- **Suggestion** `instructions.md`: tasks 1 to 3 can be copied from the introduction (theme 5). Change its examples, or add a task that combines two methods.
- **Nit** `hints.md:16` gives task 2 away.

### `closures` (`coordinate-transformation`)

Minor fixes, with no. 12; an excellent exercise, though a demanding one for its place. Two runs; the first left out a `*`.

- **Suggestion** `introduction.md:16`: show a closure with the pattern `|(x, y)|`, which tasks 1 and 2 need.
- **Nit** `src/lib.rs:12`: explain why the placeholder calls `transformation((0, 0))`.

### `iterators` (`cheese-club`)

Ready. Passed on the first run; each task needs a different method.

- **Suggestion** `introduction.md:44`: show `zip`, which task 6 needs.
- **Suggestion** `introduction.md:46`: the text explains `**`, but the first example has `copied` and one `*`.
- **Nit** exemplar: `rating / 5` hides the rule.

### `folds` (`librarians-ledger`)

Minor fixes. Two runs; the first left out `copied()` before `reduce`.

- **Suggestion** `hints.md:27`: name `last`, and say what it returns.
- **Suggestion** `introduction.md:75`: explain why the example has `copied()`.
- **Suggestion** `introduction.md`: show `min` and `max` on numbers.
- **Suggestion** `about.md:20`: the example is the whole solution of task 2.

### `hash-sets` (`gotta-snatch-em-all`)

Minor fixes. Passed on the first run, but tasks 4 and 7 took guessing.

- **Suggestion** `introduction.md:63`: show how to get a sorted vector from a set.
- **Suggestion** `hints.md:38`: say that `contains` needs `*card` inside `filter`; the compiler suggests the wrong fix.
- **Nit** `introduction.md:24`: show `HashSet::from` where it is described.

### `generics` (`treasure-chest`)

Ready. Passed on the first run.

- **Suggestion** `src/lib.rs:6`: students never write a type parameter themselves. The design notes give the reason, that the stub has to compile, but task 3 of `airport-robot` shows a way round it.
- **Suggestion** `src/lib.rs:8`: the messages about bytes are puzzling. This is deliberate, too; a comment would help.
- **Suggestion** `about.md:30`: "You have seen this notation" is not true for everyone here.
- **Nit** exemplar: `swap_treasures` copies passwords that it owns.
- **Nit** `instructions.md:10`: `peek` is a method, not a function.
- **Nit** `about.md:137`: the label should start with `ref-reference-`.

### `traits` (`airport-robot`)

Ready, and the best exercise of its batch. Passed on the first run.

- **Suggestion** `instructions.md:84`: `Loud` silently loses the farewell of the greeter inside it. Ask for `farewell` as well, or say that this is fine.
- **Suggestion** `hints.md:11`: a method call can go after the text of `format!`.
- **Nit** `introduction.md:19`: "signatures" is not explained.
- **Nit** `about.md:178`: a type of your own between `<` and `>` counts as well.

### `ordering` (`blorkemon-cards`)

Minor fixes, apart from no. 10. Passed on the first run.

- **Suggestion** `introduction.md:9`: explain why `3.cmp(&5)` needs an `&`, and `"pear".cmp("apple")` does not.
- **Suggestion** `hints.md:33`: suggest `copied` before `max`, and use it in the exemplar.

### `operator-overloading` (`hyperia-forex`)

Minor fixes. Two runs; the first used `+=`, which needs a trait of its own.

- **Suggestion** `introduction.md:38`: say that `+=` needs `AddAssign`, and that a reference needs `*`. Task 5 needs both.
- **Nit** exemplar: merge the two `use` lines.

### `conversions` (`magical-measurements`)

Minor fixes, but the densest concept. Passed on the first run.

- **Suggestion** `introduction.md:19,58`: explain tuple structs and associated types (theme 1). This is the most important one here.
- **Suggestion** `introduction.md:87`: say how the compiler knows the type of `parse()`.
- **Suggestion** `tests/magical_measurements.rs:86`: test `"250drops"` (theme 4).
- **Suggestion** `about.md:66`: show how `?` converts errors with `From`.
- **Nit** `src/lib.rs:53`: `{:p}` in the stub is unexplained.
- If students find it too much, `Display` is the part to move elsewhere.

### `implementing-iterators` (`lucas-numbers`)

Ready, apart from no. 11. Passed on the first run.

- **Suggestion** `introduction.md:56`: `take_while` gives the values *before* the first `false`.
- **Suggestion** `tests/lucas_numbers.rs:3`: the first test asks for position 50. Start with the first two numbers.
- **Suggestion** `introduction.md:25`: explain `Self::Item`.
- **Nit** `introduction.md:42,45`: show a `for` loop, and explain `take` before using it.

### `lifetimes` (`poetry-club`)

Minor fixes. Passed on the first run, but only with the hints.

- **Suggestion** `introduction.md:9`: "the result must come from the argument" is not true. The compiler *assumes* that it does.
- **Suggestion** `introduction.md:13`: explain `split_whitespace` and `next`, which three tasks need.
- **Suggestion** `src/lib.rs`: students read lifetimes, but never write one. The design notes say that this is deliberate, since the stub has to compile.
- **Nit** `introduction.md:51`: `trim_start_matches` removes every repetition.
- **Nit** tests: add an empty poem, and a line with only spaces.

### `trait-objects` (`remote-control-competition`)

Minor fixes. Three runs, all because of `race`, which loops over the cars inside a loop over the rounds.

- **Suggestion** `hints.md:23`: explain that a loop uses up a mutable reference, and mention `iter_mut`. The present hint leads into both errors.
- **Suggestion** exemplar: avoid `?` in `leader`.
- **Nit** `introduction.md:24,71,78`: awkward English in "after 1 meals"; `as_ref` is not shown; `adopt` is nearly the solution of `build_car`.

### `reference-counting` (`power-of-troy`)

Ready. Passed on the first run.

- **Suggestion** `introduction.md:32`: show an `Rc` in an `Option` in a struct, which every task uses.
- **Suggestion** `introduction.md:48`: say what `Weak` is for.
- **Nit** `introduction.md:25`: explain `drop`.
- **Nit** `instructions.md:21,39`: these lines do not compile after `let e =`.

### `interior-mutability` (`visitors-book`)

Minor fixes, apart from no. 15. Two runs; the first copied `copied()` from the introduction, which does not work for `String`.

- **Suggestion** `introduction.md:59`: use strings and `cloned` in the example, and explain `last`.
- **Suggestion** `hints.md:15`: name `join`, and link to it.
- **Suggestion** `introduction.md:68`: show `try_borrow_mut`, which task 4 needs.
- **Nit** `about.md:24`: `take` also needs `Default`.
- **Nit** `tests/visitors_book.rs:82`: also test `try_sign` against a writer.

### `modules` (`red-vs-blue-darwin-style`)

Ready. Two runs; the first left out a `use` inside a module, a good mistake to learn from.

- **Suggestion** `introduction.md:79`: show `use super::Something;` inside a module, which task 5 needs.
- **Suggestion** `instructions.md:35`: `const` is expected, but not taught (theme 1).
- **Nit** `hints.md:10`: link to `min`.

### `crates` (`captains-log`)

Minor fixes, apart from no. 9. Two runs; the first called `round` on a number of unknown type.
The three examples marked `rust,ignore` were run in the test runner, and are right for `rand` 0.10.

- **Suggestion** `tests/captains_log.rs:78`: test that the rounded values are spread out (theme 4).
- **Suggestion** `introduction.md:41`: explain *trait* in a clause.
- **Suggestion** exemplar: `tenths as f64` is what students know.
- **Nit** `instructions.md:42`: say that 42000.0 itself must not be returned.

### `threads` (`quayside-crew`)

Needs work: nos. 4, 5 and 6. Three runs; the first used `crate` as a name, and the second forgot `drop(sender)`, so that all the tests timed out.

- **Suggestion** `introduction.md:35`: show the error for a closure that borrows, now at `about.md:29`.
- **Suggestion** `introduction.md:53`: say that a loop over the vector itself gives its values away.
- **Suggestion** `introduction.md:13,26,68`: explain `sum::<u32>()` and `panic!`, and use slices in place of `split_at`.
- **Suggestion** `hints.md:22`: name `ok`, or say that `match` works as well.
- **Suggestion** `introduction.md`: its example of a channel gives away the only trap of task 5.
- **Nit** `hints.md:31`: "including the one that you cloned" can be read as the clone.
- **Nit** `introduction.md:4`, `about.md:97`: awkward wording, and `recv` fails only when no values are left, either.

### `shared-state` (docs only)

Minor fixes.

- **Suggestion** `introduction.md:18`: say that `lock` returns a `Result`.
- **Suggestion** `introduction.md:27`: warn against locking twice in the same thread, which a student coming from `RefCell` will try.
- **Suggestion** `introduction.md:37,49`: explain `let tally = &tally;`, and why an `Rc` does not work.
- **Nit** `about.md:106,123`: "can be changed only if" ignores `static mut`, and locking twice may also panic.

### `testing` (docs only)

Minor fixes. Most of it would be useful much earlier, but it assumes `modules` and `results`.

- **Suggestion** `introduction.md:8`: show the function `double` that the examples call.
- **Suggestion** `introduction.md:21`: say that `assert_eq!` needs `Debug` and `PartialEq`.
- **Suggestion** `about.md:48`: link `?` to `error-propagation`.
- **Nit** `about.md:17,84`: link *traits*, and say that tests in `tests/` can also run a program.

### `macros` (docs only)

Ready.

- **Suggestion** `introduction.md:15`: `square!` works out its argument twice, which `about.md` calls a trap.
- **Suggestion** `introduction.md:27`: explain the repetition in the result, too.
- **Suggestion** `about.md:79`: link `traits` where it is first needed.
- **Nit** `about.md:116`: students have not used `sql!` "all the time".

### `async` (docs only)

Minor fixes. The ideas are clear, but nothing in the introduction can be run.

- **Suggestion** `introduction.md:13`: use the complete `brew` example of `about.md:81`.
- **Suggestion** `introduction.md:35`: explain *crate*, and give the line for `Cargo.toml`.
- **Suggestion** `introduction.md:22,48`: "Only `.await` starts it" contradicts `join!`. Say also that everything runs in one thread.
- **Nit** `about.md:8,45`: link *trait*, and drop the `use` of `Future`, which edition 2024 does not need.

### `unsafe` (docs only)

Minor fixes, with no. 13. Short, honest and clear.

- **Suggestion** `about.md:74`: `safe fn abs` promises that every argument is fine, but the C standard leaves `abs` of the smallest number undefined. Use `unsafe`, with a comment about why the call is safe. (From the C standard; not something that a test can show.)
- **Nit** `about.md:53`: "They belong into" should be "They belong in".

## Structure and readiness

**Order**: it suits a newcomer from Python, JavaScript or Java, and the difficulty rises steadily.
The exercises to watch are `currency-exchange`, a little hard for its place, `coordinate-transformation` and `magical-measurements`, which are heavy, and `mecha-munch-management`, which is too easy.

**Missing topics**, neither of which blocks a launch:

- the trait `Drop`, for which a section in an `about.md` would do;
- writing a whole program, with `cargo new`, `cargo run` and input.

**Track files**, all suggestions or nits:

- `exercises/shared/.docs/tests.md`: add how to run one task, as in `cargo test task_2 -- --include-ignored`.
- `docs/TESTS.md:26`: that tests may not compile at first is true only of practice exercises.
- `docs/LEARNING.md` and `docs/CONTRIBUTING.md`: mention the syllabus when it goes live. The second still calls it deactivated.
- `cloakroom/.meta/config.json:18`: `idris/cloakroom` is not in the published Idris track, only in the fork.
- `docs/LEARNING.md:6` and `docs/ABOUT.md:12` have old addresses that redirect, and `debug.md:47` has the typo "wan't".
- The introductions say "name", then "variable", but never *binding*, which `CLAUDE.md` asks for.

**Before a launch**:

1. Apply the findings under "Must fix", and run the repaired script on all the docs.
2. Have a person read the syllabus.
3. Fill in `practices` and `prerequisites` of the 99 practice exercises that are not deprecated.
4. Change the status of the 42 exercises from `wip` to `beta`, and set `status.concept_exercises` to `true`.
5. Discuss it on the forum, as `docs/CONTRIBUTING.md` asks, and bring it into `exercism/rust`.

The 12 missing icons, which `STATUS.md` lists correctly, and the missing `task_id` of the test runner need not hold it up.

**Recommendation**: not ready for `active`, and close to ready for `beta`.

## Checks

The structure reviewer ran the scripts over the whole syllabus.
The first and third rows, `check_prerequisites.py` and `configlet` were run separately, with the same results.

| Check | Result |
| ----- | ------ |
| `review_tool.py verify` | 42 exercises, 0 problems: every exemplar passes, and every stub compiles and stops at a `todo!()` |
| `scripts/check_concept_docs.py` | 94 files, 854 results, 0 problems, but see no. 1 |
| The same, without the `// Error:` comments | 72 error claims, 2 of them wrong (nos. 2 and 3) |
| `scripts/check_concept_exercise.py` | 42 exercises, 0 problems |
| `scripts/check_prerequisites.py` | 0 errors, 0 warnings |
| `scripts/check_links.py` | 339 links, 0 problems |
| `bin/configlet lint` | passed |
| `bin/configlet generate` | every introduction is up to date |

Not checked: how the pages and the test results look on the website, how it lists concepts without an exercise, and the examples marked `rust,ignore`, apart from those of `crates`.
The instructions of the exercises have no `// Error:` claims, so problem no. 1 does not affect them.

## Decisions

- **2026-12-25, by the user**: apply all the findings under "Must fix".
  All 17 are done: the 15 in the table, and the two after it.
  - `secrets`: step 1 of `decrypt` now clears the two leftmost bits, and step 2 flips the four in the middle, so every step changes the result.
  - `threads`: `unwrap` is now taught in the introductions of `options` and `results`.
  - `testing`, `macros` and `unsafe` are linked from the `about.md` of `basics`, `string-formatting`, `modules` and `references`.
    `docs/TESTS.md` was left alone, since it comes from upstream.
- **2026-12-25, by the user**: apply themes 1 to 4.
  All four are done, and so are the suggestions under "Findings by concept" that they cover.
  - `conditionals` has a section on constants, and `traits` has tuple structs and associated types.
  - `squeaky-clean` now says that other characters for numbers, such as `½`, are unwanted, too, and tests it.
  - The seven exercises of theme 4 have eight new tests, and the wrong solutions described there now fail.
- **2026-12-25, by the user**: apply themes 6 and 7.
  Both are done.
  - The exemplars use only what their students know, for the cases listed, and have blank lines between items; so do five test files.
  - The examples with `chars()` were changed, rather than making `chars` a prerequisite, so the tree is as before.
- **2026-12-25, by the user**: apply theme 5.
  - `mecha-munch-management`: the examples of `entry-api` are different from the tasks now, and there is a fifth task, `picking_list`, with a map of maps.
  - `treasure-chest`: students write the generic function `swap_treasures` with its whole signature, and the tests use it through the new function `trade_jewel`.
  - `quayside-crew`: the introduction has a channel with one sender, and says in words that all the clones must be gone, too.
  - `hyperia-forex` and `annalyns-infiltration`: the introductions have other examples.
- **2026-12-25, by the user**: apply the remaining suggestions and nits.
  They are done, with these changes to exercises:
  - `elyses-enchantments` has a ninth task, `move_top_to_bottom`, which combines two operations;
  - in `airport-robot`, `Loud` needs a `farewell`, which the stub leaves out on purpose;
  - in `bandwagoner`, the fields of `Stats` are public.

  The missing topics are covered as well: `Drop` in the `about.md` of `traits`, and a whole program in that of `modules`.
- **Not applied** (2026-12-25, by Claude):
  - `poetry-club` still gives all the lifetimes, since the stub has to compile, and the reviewer doubted that a change is worth it;
  - `cloakroom` still names `idris/cloakroom` as its source, though it is only in the fork of that track so far;
  - `docs/LEARNING.md` and `docs/CONTRIBUTING.md` should mention the syllabus only when it goes live;
  - `Display` stays in `conversions`, unless students find it too much.
