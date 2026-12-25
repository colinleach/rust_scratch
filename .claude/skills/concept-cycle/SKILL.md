---
name: concept-cycle
description: Do the next concept in the Rust syllabus end to end without stopping between steps - write or rewrite the concept's docs and its concept exercise, review both, apply every finding and run the checks - then stop for the user to commit. Use when asked to do the next concept or concepts, run the cycle, or do a concept end to end.
---

# Concept cycle

This skill chains the existing skills, so that the user is out of the loop until the end.
It does not replace them: each step follows its own skill, and each skill can still be used on its own.

By default a cycle writes one concept's docs and its exercise together, so that what one exercise teaches us can shape the docs of the next.
If the user has chosen to write the docs of every concept first (see `STATUS.md`), do only the part that they asked for.

## Before starting

1. Run `git status`.
   Leave alone any changes that are not yours.
   If an earlier cycle's changes are still uncommitted, tell the user, and go on only if they asked for several cycles.
2. Find the concept to do.
   If there is no roadmap, stop: run `syllabus-design` with the user first.
   If the user named a concept, use it.
   Otherwise take the first entry in `docs/learning-path-development/LEARNING_PATH_ROADMAP.md` that has no ✅, or whose planned exercise is missing from `config.json` or not reworked yet.
3. Read the entry.
   If something in it is undecided, choose the option that fits the roadmap's design principles, record the choice in the roadmap or `STATUS.md`, and go on; stop only for a choice that would be hard to reverse, or that `STATUS.md` leaves to the user.

## The docs

1. Follow `add-concept <concept>`, including its checks.
2. Follow `review-concept-docs <concept>`, apply every finding, and repeat the checks they affect.
3. Mark the concept ✅ in the roadmap.

## The exercise

A docs-only concept has none, so skip this part.

1. Follow `add-concept-exercise <concept>`.
   If the exercise needs something that the docs do not teach, change the docs.
2. Follow `review-concept-exercise <exercise>`, apply every finding, and repeat the checks they affect.
3. After changing `introduction.md`, run `bin/configlet generate -e <exercise> -u -y`.

The review skills are read-only, and end by leaving the choice of findings to the user.
In a cycle the user has already chosen: apply all of them.

## Finish

1. Run the `flowchart` skill.
2. Look at `git status` and `git diff`, and check that only this cycle's files changed.
3. **Do not commit or push**, unless the user has asked for it.
   If they have, stage only this cycle's files, by name, commit only if every check passed, and never push with force.
4. Go straight on to the next concept if the user asked for more than one.
5. At the end, write one report: the concepts and exercises written, the decisions taken without asking and how to reverse them, each check with its result, and anything that could not be checked.

## When to stop early

Stop, report what has been done so far, and ask the user, if a check still fails after fixing, or the work needs something that the repository cannot settle.
