#!/usr/bin/env python3
# vox_reflections.py — renders what the water shows of every placed entity: `reflection.png` and
# `reflection.normal.png` beside its `sprite.png`, the view of its underside (mesh_render.py --below).
#
#   python3 vox_reflections.py [name ...] [--jobs N] [--force]
#
# Names are `<category>/<folder>` (`tree/block_10`); with none, every entity of data/entities.json
# whose asset is a model of vox_models.py or vox_buildings.py (rendered from its shapes, mesh_render.py
# --below). Already rendered ones are skipped without --force.
import json
import os
import re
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
    return sorted(a for a in found if a in MODELS)


def _models():
    """{`<category>/<folder>`: (build, tiles)} of every model drawn from the kit's shapes."""
    import vox_buildings
    import vox_models
    out = {}
    for build, tiles, asset in list(vox_models.MODELS.values()) + list(vox_buildings.MODELS.values()):
        key = asset[: -len(".png")]
        if not os.path.basename(key).startswith("block_crashed_ship"):      # sunk in its crater: never by water
            out[key] = (build, tiles)
    return out


MODELS = _models()


def render(name):
    import vox_models
    build, tiles = MODELS[name]
    target = os.path.join(LIB, "assets", name, "reflection.png")
    try:
        vox_models.render(target, build(), tiles, samples=int(SAMPLES), below=True)
        print("ok   " + name, flush=True)
        return 0
    except Exception as error:                  # one failure must not stop the others
        print("FAIL " + name, error, file=sys.stderr, flush=True)
        return 1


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
