#!/usr/bin/env python3
# vox_reflections.py — renders what the water shows of every placed entity: `reflection.png` and
# `reflection.normal.png` beside its `sprite.png`, the view of its underside (vox_render.py --below).
#
#   python3 vox_reflections.py [name ...] [--jobs N] [--force]
#
# Names are `<category>/<folder>` (`tree/block_10`); with none, every entity of data/entities.json
# whose asset is a folder with a `block.vox`. Already rendered ones are skipped without --force.
import json
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
LIB = os.path.normpath(os.path.join(HERE, "..", "..", "..", "lib"))
SAMPLES = os.environ.get("VOX_SAMPLES", "48")


def entity_assets():
    """Every `<category>/<folder>` an entity of the catalogue draws, that has a model."""
    with open(os.path.join(LIB, "data", "entities.json"), encoding="utf-8") as file:
        catalogue = json.load(file)
    found = set()

    def walk(node):
        if isinstance(node, dict):
            for key, value in node.items():
                if key == "sprite" and isinstance(value, str):
                    match = re.match(r"/assets/([^/]+)/(.+)\.(png|svg)$", value)
                    if match:
                        found.add(f"{match[1]}/{match[2]}")
                walk(value)
        elif isinstance(node, list):
            for value in node:
                walk(value)

    walk(catalogue)
    return sorted(a for a in found if os.path.exists(os.path.join(LIB, "assets", a, "block.vox")))


def render(name):
    folder = os.path.join(LIB, "assets", name)
    target = os.path.join(folder, "reflection.png")
    env = dict(os.environ, VOX_SAMPLES=SAMPLES)
    result = subprocess.run(
        [sys.executable, os.path.join(HERE, "vox_render.py"), os.path.join(folder, "block.vox"), target, "--below"],
        capture_output=True, text=True, env=env)
    print(("ok   " if result.returncode == 0 else "FAIL ") + name, flush=True)
    if result.returncode:
        print(result.stderr[-600:], file=sys.stderr)
    return result.returncode


def main():
    args = sys.argv[1:]
    force = "--force" in args
    jobs = 2
    if "--jobs" in args:
        at = args.index("--jobs")
        jobs = int(args[at + 1])
        del args[at:at + 2]
    names = [a for a in args if not a.startswith("--")] or entity_assets()
    todo = [n for n in names if force or not os.path.exists(os.path.join(LIB, "assets", n, "reflection.png"))]
    print(f"{len(todo)} of {len(names)} to render", flush=True)
    with ThreadPoolExecutor(jobs) as pool:
        failed = sum(1 for code in pool.map(render, todo) if code)
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
