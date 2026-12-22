#!/usr/bin/env python3
"""Comment rules for the Rust sources under lib/ (run from anywhere):

  1. `//!` module docs are not allowed: what a module is for lives in its folder's mod.md;
  2. `//` comments are not allowed (neither alone on a line nor after code);
  3. a `///` doc comment is one line, at most MAX_DOC characters, and sits right above the
     item it documents (const, static, fn, method, type, field, variant), never inside a body.

`*.test.rs` files are exempt: tests may explain their setup. Prints GitHub annotations.
"""
import re
import subprocess
import sys

MAX_DOC = 110
ITEM = re.compile(
    r"^\s*(?:pub(?:\([a-z: ]+\))?\s+)?(?:default\s+)?(?:const\s+|async\s+|unsafe\s+|extern\s+\"C\"\s+)*"
    r"(?:fn|struct|enum|trait|type|static|const|mod|impl|use|union|macro_rules!)\b"
)
FIELD = re.compile(r"^\s*(?:pub(?:\([a-z: ]+\))?\s+)?[A-Za-z_][A-Za-z0-9_]*\s*(?::|\(|\{|,|=|$)")


def strip_strings(line: str) -> str:
    """Blank out string and char literals so a `//` inside one is not read as a comment."""
    line = re.sub(r'"(?:[^"\\]|\\.)*"', '""', line)
    return re.sub(r"'(?:[^'\\]|\\.)'", "''", line)


def check(path: str) -> list[str]:
    errors: list[str] = []
    lines = open(path, encoding="utf-8").read().split("\n")
    in_raw = False
    i = 0
    while i < len(lines):
        raw = lines[i]
        n = i + 1
        if in_raw:
            in_raw = '"#' not in raw
            i += 1
            continue
        if re.search(r'r#+"', raw) and '"#' not in raw.split('r#"', 1)[-1]:
            in_raw = True
        s = raw.strip()
        if s.startswith("//!"):
            errors.append(f"::error file={path},line={n}::module doc `//!`: move it to the folder's mod.md")
        elif s.startswith("///"):
            j = i
            while j < len(lines) and lines[j].strip().startswith("///"):
                j += 1
            if j - i > 1:
                errors.append(f"::error file={path},line={n}::doc comment of {j - i} lines: keep one line, the rest goes to mod.md")
            elif len(s) - 3 > MAX_DOC:
                errors.append(f"::error file={path},line={n}::doc comment longer than {MAX_DOC} characters")
            k = j
            while k < len(lines) and re.match(r"^\s*#\[", lines[k]):
                k += 1
            nxt = lines[k] if k < len(lines) else ""
            if not (ITEM.match(nxt) or FIELD.match(nxt)) or re.match(r"^\s*(let|return|if|match|for|while|loop)\b", nxt):
                errors.append(f"::error file={path},line={n}::doc comment must sit right above the item it documents")
            i = j
            continue
        elif s.startswith("//"):
            errors.append(f"::error file={path},line={n}::comment `//`: no comments in the code; declare it with a one-line doc or move it to mod.md")
        elif "//" in strip_strings(raw):
            errors.append(f"::error file={path},line={n}::trailing comment: no comments after code")
        i += 1
    return errors


def main() -> int:
    root = subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
    files = subprocess.check_output(["git", "-C", root, "ls-files", "lib/*.rs"], text=True).split()
    bad = 0
    for f in files:
        if f.endswith(".test.rs"):
            continue
        errs = check(f"{root}/{f}")
        for e in errs:
            print(e.replace(f"file={root}/", "file="))
        bad += len(errs)
    if bad:
        print(f"{bad} comment rule violation(s); see .github/scripts/check-comments.py for the rules")
        return 1
    print("comment rules ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
