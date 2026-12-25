# Status, decisions and deferred work

This document records where the concept syllabus stands, what was decided outside the roadmap, and what is left to do.
It is for maintainers, and is not shown on the Exercism website.
It was started on 2026-12-25.

## Where things stand

- The fork has its `CLAUDE.md`, skills and helper scripts in `scripts/`, adapted from the Idris fork.
- `LEARNING_PATH_ROADMAP.md` plans the concepts, and `flowchart.md` is generated from it.
  The user accepted the order of the concepts on 2026-12-25.
- All 47 concepts are written, and the 42 of them that have an exercise have theirs, all with status `wip`.
- They were checked with the scripts and with trial solutions, and reviewed with the skill `review-syllabus` on 2026-12-25, but **not by a person**.
  The report is `syllabus-review.md`; nearly all its findings have been applied, and its last section lists those that were not.

## Decisions

- **A fresh start** (2026-12-25, by the user): upstream's 27 concepts and 11 concept exercises were deleted, in one commit of their own.
  The `practices` of the practice exercises named those concepts, so they are empty now.
- **`lasagna` first** (2026-12-25, by the user), teaching `basics`, as on the other tracks.
- **Concept and exercise together** (2026-12-25, by the user), as for OCaml.
- **Commit and push at each stage** (2026-12-25, by the user), without waiting for a review.
- **The order of the roadmap** (2026-12-25, by the user) is fine, and the whole of it was to be written in a loop.
- **Order of keys** (2026-12-25, by the user): authors, contributors, blurb in each `.meta/config.json`.
- **Prerequisites** (2026-12-25, by Claude) were adjusted while writing, where an exercise needed more or less than planned.
  The order of the concepts did not change.
- **Exceptions** (2026-12-25, by Claude): a few exercises use a later concept, which their introduction explains.
  They are listed under `ALLOWED` in `scripts/check_prerequisites.py`.
- **Test names** (2026-12-25, by Claude): `task_1_...`, since the test runner sorts by name and reports no tasks.
- **Checked code in docs** (2026-12-25, by Claude): results are written as `// => 12`, and expected errors as `// Error: ...`, so that `scripts/check_concept_docs.py` can compile and run every example.

## Deferred work

- **A review by a person**.
- **For the launch**: mention the syllabus in `docs/LEARNING.md` and `docs/CONTRIBUTING.md`, and check that `idris/cloakroom`, which `cloakroom` names as its source, has been published.
- **Icons**: the website has none for `currency-exchange`, `cloakroom`, `password-checker`, `go`, `mecha-munch-management`, `librarians-ledger`, `gotta-snatch-em-all`, `airport-robot`, `blorkemon-cards`, `magical-measurements`, `lucas-numbers` and `visitors-book`.
  The skill `request-exercise-icon` asks for one, in a public issue.
- **The test runner** gives no `task_id`, so the website cannot group tests by task.
- **`practices` and `prerequisites`** of the practice exercises, once the syllabus is complete.
- `status.concept_exercises` in `config.json` is `false`, and new exercises are `wip`, until the syllabus is ready.
