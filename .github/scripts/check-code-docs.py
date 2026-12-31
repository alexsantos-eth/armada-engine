#!/usr/bin/env python3
"""Code docs rules for the Rust sources under lib/ (run from anywhere):

  1. `//!` module docs are not allowed: what a module is for lives in its folder's mod.md;
  2. `//` comments are not allowed (neither alone on a line nor after code);
  3. a `///` doc comment is one line, at most MAX_DOC characters, and sits right above the
     item it documents (const, static, fn, method, type, field, variant), never inside a body.

  4. every module folder (one with a `mod.rs`) has a `mod.md`;
  5. with `--base <ref>` (pull requests): a code change (not just comments) to a non-test .rs of a module
     folder comes with a change to that folder's `mod.md`, so the catalog never falls behind the code.

`*.test.rs` files are exempt from 1-3: tests may explain their setup. Prints GitHub annotations.
"""
import os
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
            errors.append(f"::error file={path},line={n}::❌ doc de módulo `//!`: muévela al mod.md de la carpeta")
        elif s.startswith("///"):
            j = i
            while j < len(lines) and lines[j].strip().startswith("///"):
                j += 1
            if j - i > 1:
                errors.append(f"::error file={path},line={n}::doc comment of {j - i} lines: ❌ deja una sola línea, el resto va al mod.md")
            elif len(s) - 3 > MAX_DOC:
                errors.append(f"::error file={path},line={n}::❌ el comentario de doc pasa de {MAX_DOC} caracteres")
            k = j
            while k < len(lines) and re.match(r"^\s*#\[", lines[k]):
                k += 1
            nxt = lines[k] if k < len(lines) else ""
            if not (ITEM.match(nxt) or FIELD.match(nxt)) or re.match(r"^\s*(let|return|if|match|for|while|loop)\b", nxt):
                errors.append(f"::error file={path},line={n}::❌ el comentario de doc debe ir justo encima de lo que documenta")
            i = j
            continue
        elif s.startswith("//"):
            errors.append(f"::error file={path},line={n}::❌ comentario `//`: sin comentarios en el código; usa un doc de una línea o muévelo al mod.md")
        elif "//" in strip_strings(raw):
            errors.append(f"::error file={path},line={n}::❌ comentario al final de línea: no se permiten")
        i += 1
    return errors


def changes_code(root: str, base: str, path: str) -> bool:
    """Whether the diff of `path` touches anything but comments and blank lines."""
    diff = subprocess.check_output(["git", "-C", root, "diff", "-U0", f"{base}...HEAD", "--", path], text=True)
    for line in diff.split("\n"):
        if line[:1] in "+-" and not line.startswith(("+++", "---")):
            body = line[1:].strip()
            if body and not body.startswith("//"):
                return True
    return False


def folder_rules(root: str, files: list[str], base: str | None) -> list[str]:
    errors: list[str] = []
    modules = sorted({f.rsplit("/", 1)[0] for f in files if f.endswith("/mod.rs")})
    for d in modules:
        if not os.path.exists(f"{root}/{d}/mod.md"):
            errors.append(f"::error file={d}/mod.rs::❌ carpeta de módulo sin mod.md: añade su catálogo")
    if base:
        changed = subprocess.check_output(
            ["git", "-C", root, "diff", "--name-only", "--diff-filter=AMDR", f"{base}...HEAD"], text=True
        ).split()
        touched = set(changed)
        for d in modules:
            code = [c for c in changed if c.startswith(d + "/") and c.count("/") == d.count("/") + 1
                    and c.endswith(".rs") and not c.endswith(".test.rs") and not c.endswith("/mod.rs")]
            code = [c for c in code if changes_code(root, base, c)]
            if code and f"{d}/mod.md" not in touched:
                errors.append(f"::error file={d}/mod.md::{code[0].rsplit('/', 1)[1]} cambió pero este mod.md no: actualiza el catálogo ❌")
    return errors


def main() -> int:
    base = sys.argv[sys.argv.index("--base") + 1] if "--base" in sys.argv else None
    root = subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip()
    files = subprocess.check_output(["git", "-C", root, "ls-files", "lib/*.rs"], text=True).split()
    errs = folder_rules(root, files, base)
    for e in errs:
        print(e)
    bad = len(errs)
    for f in files:
        if f.endswith(".test.rs"):
            continue
        errs = check(f"{root}/{f}")
        for e in errs:
            print(e.replace(f"file={root}/", "file="))
        bad += len(errs)
    if bad:
        print(f"{bad} violación(es) de Code Docs 😬; mira .github/scripts/check-code-docs.py para las reglas")
        return 1
    print("✅ reglas de Code Docs ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
