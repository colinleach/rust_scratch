#!/usr/bin/env python3
"""Check concept exercises: the exemplar, the stub, the tests, the instructions, and trial solutions.

Run from the repository root:

    scripts/check_concept_exercise.py [-j N] [--trials DIR] [SLUG ...]    # default: every concept exercise

For each exercise:

- the exemplar passes in the test runner;
- the stub compiles, and every test of it fails at a `todo!()`;
- neither the exemplar nor the stub gives a warning from the compiler, in the image,
  or from clippy, with the local Rust, which also checks the formatting;
- every test but the first has `#[ignore]`, and no name in the stub starts with an underscore;
- each `rust` example in the instructions gives the result shown, with the exemplar,
  under the same rules as in scripts/check_concept_docs.py.
  A block that declares a type of the exercise must be in the stub instead;
- the hints have the same numbered headings as the instructions;
- each trial solution DIR/SLUG/ok*.rs passes, and each DIR/SLUG/bad*.rs does not.
  The failed tests of each bad*.rs are listed, to check by eye that they are the right ones.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.dont_write_bytecode = True
import check_concept_docs as docs  # noqa: E402
from rust_runner import describe, docker, failed, run_tests  # noqa: E402

EXERCISES = Path("exercises/concept")
IGNORE = shutil.ignore_patterns("target", "Cargo.lock")
WARNINGS = r"""
for kind in exemplar stub; do
  cp -r /mnt/in /$kind && cd /$kind
  [ $kind = exemplar ] && cp .meta/exemplar.rs src/lib.rs
  RUSTFLAGS="-D warnings" cargo check --offline --quiet --tests 2>/tmp/log || { echo "the $kind has warnings:"; cat /tmp/log; }
done
"""


# A shell started before Rust was installed does not have this on its path.
LOCAL = os.environ | {"PATH": f"{Path.home()}/.cargo/bin:{os.environ['PATH']}"}


def read(exercise, kind):
    files = json.loads((exercise / ".meta/config.json").read_text())["files"]
    return (exercise / files[kind][0]).read_text()


def check_exemplar(exercise):
    result = run_tests(exercise, read(exercise, "exemplar"))
    return [] if result["status"] == "pass" else [f"the exemplar does not pass:\n{describe(result)}"]


def check_stub(exercise):
    result = run_tests(exercise)
    if result["status"] != "fail":
        return [f"the stub does not compile and fail:\n{describe(result)}"]
    return [f"the stub does not reach a todo!() in: {test['name']}" for test in result["tests"]
            if "not yet implemented" not in (test.get("message") or "")]


def check_warnings(exercise):
    done = docker(exercise.resolve(), WARNINGS)
    return [done.stdout.rstrip()] if done.stdout.strip() else []


def check_lints(exercise):
    if not shutil.which("cargo", path=LOCAL["PATH"]):
        return ["clippy and rustfmt did not run, since there is no local cargo"]
    problems = []
    for kind in ("exemplar", "solution"):
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp) / exercise.name
            shutil.copytree(exercise, work, ignore=IGNORE)
            (work / "src/lib.rs").write_text(read(exercise, kind))
            for command in (["cargo", "clippy", "--quiet", "--tests", "--", "--deny", "warnings"],
                            ["cargo", "fmt", "--check"]):
                done = subprocess.run(command, cwd=work, env=LOCAL, capture_output=True, text=True)
                if done.returncode:
                    problems.append(f"the {kind} fails {' '.join(command[:2])}:\n{docs.shorten(done.stdout + done.stderr, 20)}")
    return problems


def check_text(exercise):
    problems = []
    tests = read(exercise, "test")
    count, ignored = tests.count("#[test]"), tests.count("#[ignore]")
    if count != ignored + 1:
        problems.append(f"{count} tests, but {ignored} have #[ignore]: all but the first should")
    stub = re.sub(r"//.*", "", read(exercise, "solution"))
    if names := re.findall(r"\b_[a-z]\w*", stub):
        problems.append(f"names in the stub start with an underscore: {', '.join(names)}")

    def headings(name):
        return re.findall(r"^## (\d.*)$", (exercise / ".docs" / name).read_text(), re.MULTILINE)

    if headings("instructions.md") != headings("hints.md"):
        problems.append("the headings of instructions.md and hints.md differ")
    return problems


def check_instructions(exercise):
    text = (exercise / ".docs/instructions.md").read_text()
    stub = docs.squash(read(exercise, "solution"))
    problems = []

    def declaration(m):
        # Without this, the type in the instructions would hide the one in the exercise.
        named = re.search(r"^ *(?:pub )?(?:struct|enum|trait) (\w+)", m.group(2), re.MULTILINE)
        if not named or not re.search(rf"\b(?:struct|enum|trait) {named.group(1)}\b", stub):
            return m.group(0)
        if docs.squash(m.group(2)) not in stub:
            line = text.count("\n", 0, m.start()) + 2
            problems.append(f"instructions.md:{line}: this declaration of {named.group(1)} is not in the stub")
        return "\n" * m.group(0).count("\n")

    examples = docs.BLOCK.sub(declaration, text)
    crate = re.search(r'^name = "(.*)"', (exercise / "Cargo.toml").read_text(), re.MULTILINE).group(1)
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp) / "crate"
        shutil.copytree(exercise, work, ignore=IGNORE)
        (work / "src/lib.rs").write_text(read(exercise, "exemplar"))
        found, results = docs.check({"": examples}, (work, crate), f"use {crate}::*;\n")
    problems += [f"instructions.md:{line}: {docs.shorten(problem)}" for line, problem in found[""]]
    return problems + ([] if results else ["instructions.md: no examples with results (`// => `)"])


def check_trial(exercise, path):
    result = run_tests(exercise, path.read_text())
    if path.name.startswith("ok"):
        return [] if result["status"] == "pass" else [f"{path} does not pass:\n{describe(result)}"]
    if result["status"] == "pass":
        return [f"{path} passes, but should not"]
    reason = "; ".join(failed(result)) or next(
        (line for line in (result.get("message") or "").splitlines() if line.startswith("error")), "")
    print(f"  {exercise.name}/{path.name}: {result['status']}: {reason}")
    return []


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("slugs", nargs="*")
    parser.add_argument("-j", type=int, default=6)
    parser.add_argument("--trials", type=Path)
    args = parser.parse_args()
    slugs = args.slugs or sorted(p.name for p in EXERCISES.iterdir())
    for slug in slugs:
        if not (EXERCISES / slug / ".meta/config.json").exists():
            sys.exit(f"error: {EXERCISES / slug} not found")
    jobs, trials = [], 0
    with ThreadPoolExecutor(args.j) as pool:
        for slug in slugs:
            exercise = EXERCISES / slug
            for f in (check_exemplar, check_stub, check_warnings, check_lints, check_text, check_instructions):
                jobs.append((slug, pool.submit(f, exercise)))
            found = sorted((args.trials / slug).glob("*.rs")) if args.trials else []
            trials += len(found)
            for path in found:
                jobs.append((slug, pool.submit(check_trial, exercise, path)))
    failures = 0
    for slug, job in jobs:
        for problem in job.result():
            failures += 1
            print(f"{slug}: {problem}")
    print(f"{len(slugs)} exercises, {trials} trial solutions, {failures} problems")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
