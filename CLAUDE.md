# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

A hard fork of the Exercism Rust track, used for experimentation, mainly to develop a new concept syllabus.
Its repository on GitHub, `colinleach/rust_scratch`, is public.
Work goes directly on `main`; there is no PR workflow here, and no `.github/` (so no CI runs on push).
Commit and push new content at each stage without asking, for example after each concept and its exercise (the user's decision, 2026-12-25).
Leave alone any changes that you did not make, and mention them.

Upstream has a syllabus that is switched off because of its low quality (see the end of `docs/CONTRIBUTING.md`).
All of it was deleted here on 2026-12-25, to start afresh; it can still be read in `../../exclones/rust/`, but it is not a model to copy.
Each concept is written together with its exercise.

Related directories:

| Path | What it is |
| ---- | ---------- |
| `../idris_scratch/`, `../ocaml_scratch/`, `../j_scratch/` | the same kind of fork for other languages, with finished syllabi; the skills here are adapted from Idris's |
| `../d_scratch/`, `../free-pascal_scratch/`, `../ballerina_scratch/`, `../scheme_scratch/`, `../fortran_scratch/` | the same kind of fork for other languages |
| `../../exclones/` | read-only clones of every Exercism track, with indexes of their concept exercises; `rust/` is upstream |

The test runner is `exercism/rust-test-runner` on GitHub; there is no local clone, but the scripts below use the Docker image of the same name.
Edit only this repository unless asked to work on another.

## Commands

Stable Rust is installed in `~/.cargo/bin`, with `clippy` and `rustfmt`; add that to `PATH` if `cargo` is not found.
**The test runner's image is what counts**, and its compiler is older than the local one: a method that has just become stable may work locally and fail on the website.
So the scripts in `scripts/` compile and run everything in the image, and use the local Rust only for `clippy` and `rustfmt`, which the image does not have.
The scripts in `bin/`, `rust-tooling/` and `mise.toml` come from upstream.

```sh
# Compile and run every example in the concept docs: all of them, some concepts, or single files
scripts/check_concept_docs.py [-v] [CONCEPT | FILE.md ...]

# Check that every link in the docs of concepts and concept exercises loads, and that anchors exist
scripts/check_links.py [CONCEPT | EXERCISE ...]

# Create the build files and metadata of a concept exercise, and add it to config.json
scripts/new_concept_exercise.py CONCEPT NAME BLURB [FORKED_FROM ...]

# Check concept exercises in full: exemplar, stub, clippy, formatting, examples in the instructions, and trial solutions
# (DIR/<slug>/ok*.rs should pass, and bad*.rs should fail)
scripts/check_concept_exercise.py [-j N] [--trials DIR] [<slug> ...]

# Run an exercise's tests in the real test runner, on its exemplar (concept) or example (practice),
# on another solution, or on the stub; works in a temporary directory
scripts/test_exercise.py exercises/concept/<slug> [SOLUTION.rs | --stub] [-v]

# After changing prerequisites: check config.json against the roadmap, and the concept- link rules
scripts/check_prerequisites.py [--strict] [--quiet]

# Regenerate the Mermaid concept tree from the syllabus roadmap (the `flowchart` skill)
python3 .claude/skills/flowchart/generate_flowchart.py [--check] [--verbose]

# Exercism configlet (fetch with bin/fetch-configlet if missing; it is gitignored)
bin/configlet lint
bin/configlet uuid
bin/configlet fmt -e <slug>
bin/configlet generate
```

For a quick trial, write a small Markdown file with `rust` blocks in the scratchpad, and run `scripts/check_concept_docs.py FILE.md`.

New helper scripts go in `scripts/`, not `bin/`: upstream's tests require every file in `bin/` to be a Bash script with a `snake_case.sh` name.

## Rust

The edition is 2024.
The runner has a **nightly** compiler, but students use stable Rust, so use only stable features: never `#![feature(...)]`, and check in the standard library's docs that a new method is not marked as experimental.
Solutions may use the crates in the runner's [local registry](https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml), but only an exercise about crates should need one.

Write idiomatic Rust: the formatting of `rustfmt`, no `clippy` warnings, `&str` and `&[T]` parameters rather than `&String` and `&Vec<T>`, and iterators where they read better than loops.

### Traps

All of these were checked with the runner's compiler. They matter in docs, exemplars and tests alike.

- Overflow panics in a debug build, which the tests are, and wraps in a release build.
  When the compiler can work out the value, as in `255_u8 + 1`, it is a **compile error** instead: "this arithmetic operation will overflow".
  The same goes for a constant index past the end of an array, but not of a `Vec`, which panics.
- `v.len() - 1` panics on an empty `Vec`, since `usize` cannot be negative.
- `/` on integers truncates toward zero, and `%` takes the sign of the left side: `-7 / 2` is `-3`, and `-7 % 2` is `-1`. `rem_euclid` is never negative.
- Number types never convert by themselves, and `1_i32 + 2.0_f64` does not compile.
  `as` never fails: `300_i32 as u8` is `44`, but `-1.5_f64 as u8` is `0`.
- `println!("{}", 1.0)` prints `1`, and `{:?}` prints `1.0`. `{:?}` puts quotes around strings.
- `f64` is not `Ord`, so `v.sort()` does not compile on a `Vec<f64>`: use `v.sort_by(f64::total_cmp)`.
- `"é".len()` is `2`, since it counts bytes. `s[0]` does not compile, and `&s[0..1]` panics inside a character.
- `{name}` works in a format string, but `{point.x}` does not.
- The order of a `HashMap` or `HashSet` changes from run to run, so never show it in docs or rely on it in tests: use a `BTreeMap`, or sort.
- `gen` is a keyword in edition 2024, and so not a name. A reference to a `static mut` is an error.
- `if let Some(x) = a && x > 2` works in edition 2024, but not in older ones.
- `rand` is at 0.10: `use rand::RngExt;`, `rand::rng()` and `random_range(1..=6)`. Most web pages show the older `thread_rng()` and `gen_range`.
- `todo!()` cannot be the body of a function that returns `impl Iterator`: "`!` is not an iterator". Return a `Vec` or a `Box<dyn Iterator>`, or avoid the task.

## Exercise layout

Each exercise is a directory, where `<snake>` is the slug in `snake_case`, and also the crate's name:

- `src/lib.rs`: the student's solution. `files.solution` lists it, then `Cargo.toml`.
- `tests/<snake>.rs`: the tests, which start with `use <snake>::*;`.
- `Cargo.toml` and `.gitignore`: the build files, with no `authors` in `Cargo.toml`.
- `.meta/exemplar.rs` (concept) or `.meta/example.rs` (practice): the reference solution.
- `.meta/config.json` (files and authors), `.meta/tests.toml` (practice only), `.meta/design.md` (concept only) and `.docs/`.

`exercises/concept/lasagna/` is the model for the concept exercises.

Rules that upstream's CI tests enforce:

- Every test but the first has `#[ignore]`, under `#[test]`.
- The stub compiles without warnings.
  Use each parameter in the message, as in `todo!("prepare {layers} layers")`, and never start a name with an underscore.
- No trailing spaces in `.rs`, `.toml`, `.md` and `.sh` files.

### The test runner

It writes `results.json` version 2, with a result and the code of each test, but no `task_id`.

- It runs the ignored tests too, in a debug build.
- **It sorts the tests by name**, not in the order of the file, and shows a name such as `task_1_empty_list` as "Task 1 empty list".
  So start the name of every test of a concept exercise with `task_<N>_`.
- Each test runs by itself, so a `todo!()` fails only the tests that reach it.
  A compile error anywhere gives `error`, with no results at all.
- A run of more than about 15 seconds is an `error`, with the message "One of the tests timed out".
- What the solution prints is reported for a test that fails, but not for one that passes. Doctests do not run.
- **A test cannot show that something does not compile**, and that is what ownership, borrowing and lifetimes are about.
  Exercises on these must put the constraint in the signatures of the stub, such as `&[String]`, `self` or `&'a str`, so that a wrong idea leads to a compile error.

## Writing Markdown docs

These rules apply to concept docs, exercise docs and other Markdown written for the syllabus. Exercism's guide is at <https://exercism.org/docs/building/markdown>.
The files that come from upstream break many of them: leave those alone.

- Use "ventilated prose": one sentence per line, so diffs show only the sentences that changed.
- No trailing spaces, and no HTML.
- Put a blank line before and after every heading, list and code block.
- Give every document a level-1 heading (`# ...`), and go down only one heading level at a time.
- Give every code block a language.
- Use reference-style links (`[text][label]`, with `[label]: url` at the bottom of the file), not inline links. Give each label a prefix that says what kind of link it is:
  - `ref-book-` for *The Rust Programming Language*, <https://doc.rust-lang.org/book/>;
  - `ref-std-` for the standard library, <https://doc.rust-lang.org/std/>;
  - `ref-example-` for *Rust by Example*, <https://doc.rust-lang.org/rust-by-example/>;
  - `ref-reference-` for the Rust reference, <https://doc.rust-lang.org/reference/>;
  - `ref-crate-` for a crate's docs, on <https://docs.rs/>;
  - `wiki-` for Wikipedia pages;
  - `concept-` for links to other concepts in this syllabus;
  - `web-` for any other web page.

### Code in docs

`scripts/check_concept_docs.py` compiles and runs every code block marked `rust`.
Each block is the inside of `main`, unless it has a `fn main` of its own, and it may use the variables and items of earlier blocks in the file.

- **Results** go after `// => `, exactly as `{:?}` shows the value, or as `println!` prints it:

  ```rust
  let v = vec![1, 2, 3];
  v.len(); // => 3
  let total: i32 = v.iter().sum(); // => 6
  println!("{total} in all"); // => 6 in all
  ```

  Further lines of output, and the output of a loop, go on lines of their own that start with `// => `.
- **Mistakes** show part of the compiler's message:

  ```rust
  let s = String::from("hi");
  let t = s;
  println!("{s}"); // Error: borrow of moved value: `s`
  ```

- **Panics** show part of the message:

  ```rust
  let v: Vec<i32> = Vec::new();
  v[0]; // Panics: index out of bounds: the len is 0 but the index is 0
  ```

Mark anything that cannot be checked as `text`, `shell`, `toml` or another language, or `rust,ignore` for code that needs an external crate.

### Wording

Everything students read avoids contractions: write "cannot", "is not" and "you will", not "can't", "isn't" and "you'll".
They confuse students with weaker English.
Possessives, such as "the vector's length", are fine, and so are the compiler's own messages.

Use Rust's own terms, and explain each one where it is first taught: *binding*, *ownership*, *move*, *borrow*, *shared* and *mutable reference*, *slice*, *trait* (not "interface"), *associated function* and *method*, *expression* and *statement*, *panic*, *crate* and *module*.

### Links between concepts

When a concept's docs mention another concept of this syllabus by name, link the mention with a `concept-` label and the concept's URL on the Exercism website:

```markdown
The [Option concept][concept-option] covers values that may be missing.

[concept-option]: https://exercism.org/tracks/rust/concepts/option
```

These links stay broken until the syllabus is published, which is fine.
Link every mention, not only the first; define each label once per file.

- In `introduction.md`, link only concepts the student has already met: those up the concept's prerequisite chain.
- In `about.md`, forward links to later concepts and links to docs-only concepts are also fine.
- In an exercise's `.docs/hints.md`, link mentions of concepts too, but only those up the exercise's prerequisite chain.

## Concepts and concept exercises

The plan for the syllabus is `docs/learning-path-development/LEARNING_PATH_ROADMAP.md`, written with the `syllabus-design` skill; keep it in step with `concepts/` and `config.json`.
A ✅ there means that the concept's **docs** are written; whether its exercise exists is recorded only in `config.json`.
`docs/learning-path-development/STATUS.md` records decisions made outside the roadmap, open questions and deferred work; keep it up to date.
The syllabus is strictly one concept per concept exercise.

- `concepts/<slug>/` holds `about.md`, `introduction.md`, `links.json` and `.meta/config.json`; each concept also needs an entry in the top-level `concepts[]`.
- `exercises/concept/<slug>/` has the files above, with `introduction.md`, `instructions.md` and `hints.md` in `.docs/`.
- An exercise's `.docs/introduction.md` is generated from `.docs/introduction.md.tpl` by `bin/configlet generate -e <slug> -u -y`, which pulls in the concept's `introduction.md`.
  Never edit it by hand; rerun the command after changing the concept's introduction.
- Never reuse a `uuid`, including those of upstream's deleted concepts and exercises.

## Finishing a task

Before finishing, look at `git status` and `git diff` (untracked files do not show in `git diff`), and run the checks that fit the change.
Report which checks ran and their results, and which could not run; never claim that a check passed if it did not run.
