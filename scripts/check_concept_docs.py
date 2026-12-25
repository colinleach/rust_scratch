#!/usr/bin/env python3
"""Compile and run every Rust example in the concept docs, in the test runner's image.

Run from the repository root:

    scripts/check_concept_docs.py [-v] [CONCEPT ...]   # default: every concept
    scripts/check_concept_docs.py FILE.md ...          # or single files

Each block marked `rust` is a program: the inside of `main`, unless it has a
`fn main` of its own. A block that does not compile by itself is tried again after
the earlier blocks of its file, so it may use their variables and items.

- `EXPRESSION; // => VALUE` checks the value, as `{:?}` shows it.
  So does `let NAME = EXPRESSION; // => VALUE`.
- `println!(...); // => TEXT` checks what is printed. More lines of output go on
  lines of their own that start with `// => `, as does the output of a loop.
- `// Error: MESSAGE` means that the block must not compile, with an error that
  contains the message, ignoring line breaks. An error code, such as E0382, will do.
- `// Panics: MESSAGE` means that the program must panic with the message.

A block marked as anything else, such as `text` or `rust,ignore`, is not checked.
"""

import argparse
import re
import shutil
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
from rust_runner import docker  # noqa: E402

CONCEPTS = Path("concepts")
BLOCK = re.compile(r"^( *)```rust\n(.*?)^ *```$", re.MULTILINE | re.DOTALL)
RESULT = re.compile(r"^(.*?)\s*// => ?(.*)$")
LET = re.compile(r"^\s*let\s+(?:mut\s+)?(\w+)\s*(?::[^=]*)?=[^=]")
EXPECTED = re.compile(r"// (Error|Panics): (.*)$", re.MULTILINE)
MAIN = re.compile(r"^\s*(?:pub )?fn main\(", re.MULTILINE)
MARK = "@@{}@@"

# Compiles and runs /mnt/in/*.rs in parallel, and prints every file they write.
SCRIPT = r"""
mkdir /work && cd /work && export RUST_BACKTRACE=0
[ -d /mnt/in/crate ] && { cp -r /mnt/in/crate /crate; (cd /crate && cargo build --offline --lib >/work/crate.log 2>&1); echo $? >crate.status; }
cat >one.sh <<'EOF'
name=$(basename "$1" .rs)
extern=
[ -d /crate ] && extern="--extern $CRATE=/crate/target/debug/lib$CRATE.rlib -L dependency=/crate/target/debug/deps"
rustc --edition 2024 $extern -A warnings -o "$name.bin" "$1" >"$name.compile" 2>&1
if [ -x "$name.bin" ]; then timeout 5 "./$name.bin" >"$name.out" 2>"$name.err"; echo $? >"$name.status"; rm "$name.bin"; fi
EOF
export CRATE="$0"
ls /mnt/in/*.rs 2>/dev/null | xargs -r -P 8 -n 1 sh one.sh
for f in *.compile *.out *.err *.status crate.log; do
  [ -f "$f" ] && { printf '\036%s\037' "$f"; cat "$f"; }
done
exit 0
"""


def squash(text):
    return " ".join(text.split())


def shorten(text, limit=8):
    lines = text.splitlines()
    return "\n".join(lines[:limit] + ["    ..."] * (len(lines) > limit))


def instrument(code):
    """Return the code with its results printed after marks, and a list of (line, source, expected)."""
    out, checks = [], []
    for number, line in enumerate(code.splitlines()):
        m = RESULT.match(line)
        if not m or line.lstrip().startswith("///"):
            out.append(line)
            continue
        source, want = m.group(1).strip(), m.group(2).rstrip()
        # A line of its own continues the result just above, or gives the output of the code before it.
        if not source and checks and checks[-1][3] == number - 1:
            line_, text, expected, _ = checks[-1]
            checks[-1] = (line_, text, expected + "\n" + want, number)
            continue
        shown = ""
        named = LET.match(source)
        if named:
            shown = f'println!("{{:?}}", &{named.group(1)});'
        elif source and not re.match(r"(?:print|println)!|[})\]]", source):
            shown, source = f'println!("{{:?}}", {source.rstrip(";")});', ""
        out.append(f'{source} {shown} println!("{MARK.format(len(checks))}");')
        checks.append((number, m.group(1).strip() or "(output)", want, number))
    return "\n".join(out), [check[:3] for check in checks]


def parse(text):
    """Return the blocks of a Markdown file, as dicts."""
    blocks = []
    for m in BLOCK.finditer(text):
        code = re.sub(rf"^{m.group(1)}", "", m.group(2), flags=re.MULTILINE)
        expected = EXPECTED.search(code)
        # The compiler quotes the source, so an expected error must not be in it: it would always be found.
        source, checks = instrument(re.sub(r"[ \t]*// Error: .*$", "", code, flags=re.MULTILINE))
        blocks.append({"line": text.count("\n", 0, m.start()) + 2, "code": source, "checks": checks,
                       "kind": expected.group(1) if expected else None,
                       "message": expected.group(2).strip() if expected else ""})
    return blocks


def program(block, earlier, prelude):
    """The source of a block's program, after the earlier blocks that it may use."""
    code = block["code"]
    if MAIN.search(code):
        if not earlier:
            return prelude + code
        code += "\nmain();"
    # Earlier blocks go in enclosing scopes, so that a later one may define the same name again.
    before = ""
    for other in earlier:
        # A mark of an earlier block must not be taken for one of this block.
        before += re.sub(r'println!\("@@\d+@@"\);', "", other["code"]) + "\n;{\n"
    return f"{prelude}\nfn main() {{\n{before}{code}\n{'}' * len(earlier)}\n}}\n"


def judge(block, compiled, out, err, status):
    """Return a list of problems with one program of a block."""
    if block["kind"] == "Error":
        if status is not None:
            return [(block["line"], "compiles, but should not")]
        if squash(block["message"]) not in squash(compiled):
            return [(block["line"], f"gives another error than the docs say:\n{compiled}")]
        return []
    if status is None:
        return [(block["line"], f"does not compile:\n{compiled}")]
    problems = []
    if block["kind"] == "Panics":
        if status == 0:
            problems.append((block["line"], "does not panic"))
        elif squash(block["message"]) not in squash(err):
            problems.append((block["line"], f"panics with another message:\n{err}"))
    elif status != 0:
        problems.append((block["line"], "takes too long" if status == 124 else f"panics:\n{err}"))
    rest = out
    for i, (line, source, want) in enumerate(block["checks"]):
        got, found, after = rest.partition(MARK.format(i) + "\n")
        if not found:
            problems.append((block["line"] + line, f"{source}\n    never ran, so its result is not checked"))
            continue
        rest = after
        got = got.rstrip("\n")
        lines = got.split("\n")[-(want.count("\n") + 1):]
        # print! leaves the mark on the same line, so spaces at the ends do not count.
        if [x.strip() for x in lines] != [x.strip() for x in want.split("\n")]:
            problems.append((block["line"] + line, f"{source}\n    docs: {want}\n    rust: {got}"))
    return problems


def run(sources, crate):
    """Compile and run programs, a dict from names; return the files that this wrote, by name."""
    with tempfile.TemporaryDirectory() as tmp:
        Path(tmp).chmod(0o755)
        for name, source in sources.items():
            (Path(tmp) / f"{name}.rs").write_text(source)
        if crate:
            shutil.copytree(crate[0], Path(tmp) / "crate")
        done = docker(tmp, SCRIPT, crate[1] if crate else "none", memory="4g")
    if done.returncode or not done.stdout:
        sys.exit(f"error: the test runner's image did not run:\n{done.stderr[-2000:]}")
    return dict(part.split("\x1f", 1) for part in done.stdout.split("\x1e")[1:])


def check(texts, crate=None, prelude=""):
    """Check Markdown texts, a dict from names; return {name: [(line, problem)]} and the number of results.

    crate is (directory, crate name), to make a library available to the programs.
    """
    parsed = {name: parse(text) for name, text in texts.items()}
    todo = [(name, i) for name, blocks in parsed.items() for i in range(len(blocks))]
    results = sum(len(b["checks"]) + bool(b["kind"]) for blocks in parsed.values() for b in blocks)
    problems, passed, context = {}, set(), {}
    # First each block alone, then those that failed after the earlier ones that passed,
    # for as long as that gives them something new to use.
    while todo:
        sources = {f"p{n}": program(parsed[name][i], [parsed[name][j] for j in context.get((name, i), [])], prelude)
                   for n, (name, i) in enumerate(todo)}
        files = run(sources, crate)
        if files.get("crate.status", "0").strip() != "0":
            return {name: [(1, f"the exemplar does not compile:\n{files.get('crate.log', '')}")] for name in texts}, 0
        for n, key in enumerate(todo):
            status = files.get(f"p{n}.status")
            problems[key] = judge(parsed[key[0]][key[1]], files.get(f"p{n}.compile", ""), files.get(f"p{n}.out", ""),
                                  files.get(f"p{n}.err", ""), None if status is None else int(status))
            if not problems[key]:
                passed.add(key)
        again = []
        for name, i in todo:
            usable = [j for j in range(i) if (name, j) in passed and parsed[name][j]["kind"] is None]
            if (name, i) not in passed and usable != context.get((name, i), []):
                context[name, i] = usable
                again.append((name, i))
        todo = again
    return {name: [found for i in range(len(blocks)) for found in problems[name, i]]
            for name, blocks in parsed.items()}, results


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("names", nargs="*")
    parser.add_argument("-v", action="store_true", help="show whole compiler messages")
    args = parser.parse_args()
    texts = {}
    for name in args.names or sorted(p.name for p in CONCEPTS.iterdir() if p.is_dir()):
        found = [Path(name)] if name.endswith(".md") else sorted((CONCEPTS / name).glob("*.md"))
        if not found:
            sys.exit(f"error: no Markdown files for {name}")
        texts |= {str(path): path.read_text() for path in found}
    problems, results = check(texts)
    for name, found in problems.items():
        for line, problem in found:
            print(f"{name}:{line}: {problem if args.v else shorten(problem)}")
    blocks = sum(len(BLOCK.findall(text)) for text in texts.values())
    bad = sum(bool(found) for found in problems.values())
    print(f"{len(texts)} files, {blocks} blocks, {results} results checked, {bad} files with problems")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
