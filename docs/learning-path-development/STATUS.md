# Status, decisions and deferred work

This document records where the concept syllabus stands, what was decided outside the roadmap, and what is left to do.
It is for maintainers, and is not shown on the Exercism website.
It was started on 2026-12-25.

## Where things stand

- The fork has its `CLAUDE.md`, skills and helper scripts in `scripts/`, adapted from the Idris fork.
- `LEARNING_PATH_ROADMAP.md` plans the concepts, and `flowchart.md` is generated from it.
  The plan after `basics` is a proposal, which the user has not reviewed yet.
- `basics` and its exercise `lasagna` are written, with status `wip`, and not reviewed by a person yet.

## Decisions

- **A fresh start** (2026-12-25, by the user): upstream's 27 concepts and 11 concept exercises were deleted, in one commit of their own.
  The `practices` of the practice exercises named those concepts, so they are empty now.
- **`lasagna` first** (2026-12-25, by the user), teaching `basics`, as on the other tracks.
- **Concept and exercise together** (2026-12-25, by the user), as for OCaml.
- **Commit and push at each stage** (2026-12-25, by the user), without waiting for a review.
- **Test names** (2026-12-25, by Claude): `task_1_...`, since the test runner sorts by name and reports no tasks.
- **Checked code in docs** (2026-12-25, by Claude): results are written as `// => 12`, and expected errors as `// Error: ...`, so that `scripts/check_concept_docs.py` can compile and run every example.

## Deferred work

- **The test runner** gives no `task_id`, so the website cannot group tests by task.
- **`practices` and `prerequisites`** of the practice exercises, once the syllabus is complete.
- `status.concept_exercises` in `config.json` is `false`, and new exercises are `wip`, until the syllabus is ready.
