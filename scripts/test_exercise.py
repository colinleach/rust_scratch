#!/usr/bin/env python3
"""Run an exercise's tests in the real test runner, in a temporary directory.

    scripts/test_exercise.py exercises/{concept,practice}/<slug> [SOLUTION.rs | --stub] [-v]

The default solution is the exemplar (concept) or the example (practice).
Prints the status and the failed tests, or every test with -v.
Exits with 0 only if the status is "pass".
"""

import argparse
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
from rust_runner import describe, run_tests  # noqa: E402


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("exercise", type=Path)
    parser.add_argument("solution", nargs="?", type=Path)
    parser.add_argument("--stub", action="store_true")
    parser.add_argument("-v", action="store_true")
    args = parser.parse_args()
    meta = args.exercise / ".meta/config.json"
    if not meta.exists():
        sys.exit(f"error: {meta} not found")
    files = json.loads(meta.read_text())["files"]
    solution = args.solution or args.exercise / (files.get("exemplar") or files["example"])[0]
    result = run_tests(args.exercise, None if args.stub else solution.read_text())
    print(describe(result, args.v))
    sys.exit(0 if result["status"] == "pass" else 1)


if __name__ == "__main__":
    main()
