"""Run things in the track's test runner image, for the other scripts.

There need not be a local Rust: everything runs in Docker, with no network, as
on the website. What the image writes stays inside the container, since it would
belong to root, and the results come back on standard output.
"""

import json
import shutil
import subprocess
import tempfile
from pathlib import Path

IMAGE = "exercism/rust-test-runner"
TIMEOUT = 60  # seconds, inside the container


def docker(directory, script, *args, memory="1500m"):
    """Run a shell script, with directory mounted read-only at /mnt/in."""
    return subprocess.run(
        ["docker", "run", "--rm", "--network", "none", "--memory", memory]
        + ["--mount", f"type=bind,src={directory},dst=/mnt/in,ro"]
        + ["--entrypoint", "sh", IMAGE, "-c", script, *args],
        capture_output=True, text=True, errors="replace")


def run_tests(exercise, solution=None):
    """Return the results.json of an exercise as a dict, for a solution's text, or for the stub.

    The status is pass, fail or error, from the test runner, or timeout.
    """
    exercise = Path(exercise)
    files = json.loads((exercise / ".meta/config.json").read_text())["files"]
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp) / exercise.name
        shutil.copytree(exercise, work, ignore=shutil.ignore_patterns("target", "Cargo.lock", ".prob-spec"))
        if solution is not None:
            (work / files["solution"][0]).write_text(solution)
        done = docker(work, "cp -r /mnt/in /solution && mkdir /output && "
                      f'timeout -k 5 {TIMEOUT} bin/run.sh "$0" /solution /output >&2; status=$?; '
                      'if [ "$status" = 124 ] || [ "$status" = 137 ]; then echo timeout; '
                      "else cat /output/results.json; fi", exercise.name)
    if done.stdout.strip() == "timeout":
        return {"status": "timeout", "message": f"stopped after {TIMEOUT} seconds, or out of memory"}
    try:
        return json.loads(done.stdout)
    except json.JSONDecodeError:
        return {"status": "error", "message": f"the test runner gave no result:\n{done.stderr[-2000:]}"}


def describe(result, passed=False):
    """The result as text: the status, the message, and each failed test (or every test)."""
    lines = [f"status: {result['status']}"]
    if result.get("message"):
        lines.append(result["message"].rstrip())
    for test in result.get("tests") or []:
        if passed or test["status"] != "pass":
            lines.append(f"{test['status']}: {test['name']}")
        if test["status"] != "pass":
            lines += ["    " + line for line in (test.get("message") or "").rstrip().splitlines()]
    return "\n".join(lines)


def failed(result):
    return [test["name"] for test in result.get("tests") or [] if test["status"] != "pass"]
