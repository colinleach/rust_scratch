---
name: add-concept
description: Write the files for a new concept in the Exercism Rust track (about.md, introduction.md, links.json, .meta/config.json) and add it to the concepts list in config.json. Use when asked to add, draft or write up a concept, or to port a concept from another track.
---

# Add Concept

Full documentation is at <https://exercism.org/docs/building/tracks/concepts>.
Follow the Markdown, code, wording and link style in `CLAUDE.md`: in particular, no contractions.

## Scope

Read the concept's entry in the roadmap, `docs/learning-path-development/LEARNING_PATH_ROADMAP.md`.
Its **Teaches** list sets the scope of `about.md`, and its **Prerequisites** say what the reader already knows.
If the concept has no entry, propose one (see `syllabus-design`) and confirm it with the user before writing any files.

Each concept is practised by a single concept exercise, which should be easy for an experienced Rust programmer and challenging, but not too hard, for a learner.
If the **Teaches** list covers too many ideas for one exercise, split the concept in the roadmap before writing anything, and tell the user.

## Files to create

Under `concepts/<slug>/`:

- `about.md`: the full documentation of the concept, with links to further reading.
  The learner reads it after the exercise, as a lasting reference, so it covers the whole **Teaches** list, with nuances, edge cases and common pitfalls.
  This is the most important file.
- `introduction.md`: the learner reads it before and during the exercise, so keep it short: only what the exercise needs.
- `links.json`: an array of `{"url": ..., "description": ...}` objects.
- `.meta/config.json`: `authors` (GitHub usernames, `colinleach`), `contributors` (may be empty) and `blurb` (at most 350 characters), in that order.

Then add an entry to `concepts[]` in the top-level `config.json`, in syllabus order:

```json
{
  "uuid": "<from bin/configlet uuid>",
  "slug": "<slug>",
  "name": "<Title Case Name>"
}
```

Where the docs mention another concept of this syllabus, link it with a `concept-` label, following **Links between concepts** in `CLAUDE.md`.
Never guess a documentation URL.

## Sources

Never start from a blank sheet.
Find the same concept on other tracks with the `find-concept-exercises` skill.

- For the shape and style of the docs: OCaml and Idris, in `../ocaml_scratch/concepts/` and `../idris_scratch/concepts/`, and Julia and R.
- For content: Cairo for ownership and traits; Gleam, Swift, C++ and Go for the rest.
- For Rust itself: [the book](https://doc.rust-lang.org/book/), [the reference](https://doc.rust-lang.org/reference/), and the [standard library docs](https://doc.rust-lang.org/std/), which settle any question about a name, a type or whether a method is stable.

Never copy text: read, then write it afresh.
Adapted text will contain claims that are not true of Rust, or no longer true: much writing about Rust is from before edition 2024.
So read **Traps** in `CLAUDE.md`, and check every claim with a trial.

## Checks

1. `scripts/check_concept_docs.py <slug>` compiles and runs every `rust` block, and checks every result, error and panic.
   It must report no problems.
   It does not see blocks marked `text`, `toml` or `rust,ignore`, so check those by hand.
2. `scripts/check_links.py <slug>`: every link loads, its title is the page you meant, and every anchor exists.
3. `scripts/check_prerequisites.py`: no errors.
4. `bin/configlet lint`.
5. `git status` and `git diff`: only the concept's files, its `config.json` entry and the roadmap changed.

Report which checks ran and their results; if one could not run, say so.

## Finish

Mark the concept ✅ in the roadmap, and correct its **Teaches** list if the docs turned out different from the plan.

## Common slips

Reviews on the user's other tracks found these again and again, so avoid them while writing:

1. **Something used before it is taught.**
   In Rust the usual cases are `String` and `.to_string()`, `&` and `&mut`, `Vec` and `vec!`, `Option` and `.unwrap()`, `{:?}` and `#[derive(Debug)]`, closures, method chains on iterators, generic types such as `Vec<T>`, and `impl` blocks: they look harmless, but may not be up the concept's prerequisite chain.
   Where one cannot be avoided, say in one sentence what it is.
2. **Comparisons with other languages.**
   Name the languages, such as "Python and JavaScript", rather than "most languages", and check each claim for each language named.
3. **"Later", "comes later" or "a later concept".**
   Name the concept and link it, and check that its docs really cover the thing promised.
   If no concept covers it, say so (for example, "which this syllabus does not cover").
4. **A mention of another concept without a link**, such as "as in the Structs concept".
