#!/usr/bin/env python3
# vox_windows_pack.py — packs the lit openings (windows and doors) of every building into
# lib/content/json/entity-windows.json.
#
#   python3 vox_models.py --parts && python3 vox_buildings.py --parts    → lib/assets/*/*/parts.json
#   python3 vox_windows_pack.py                                          → entity-windows.json
#
# The game lights those at night. A window is the `window` piece of the voxel kit built `lit`; a door
# is the `door` piece, lit from inside. Each opening is packed as the middle of its outer face, in
# voxels from the anchor tile's foot: the wall it is pressed on (`x` or `y`, outward is +), and the
# size of its pane across the wall and up.
import glob
import json
import os

# A window whose glass sits above this height (voxels) is under the eaves, hidden by the roof.
WALL_TOP = 60.0

HERE = os.path.dirname(os.path.abspath(__file__))
LIB = os.path.join(HERE, "..", "..", "..", "lib")
OUT = os.path.join(LIB, "content", "json", "entity-windows.json")


def opening(part, pane, kind):
    """The pane box of a part as an opening: its outer face's middle and its size."""
    c, h = pane["c"], pane["h"]
    face = "x" if h[0] < h[1] else "y"
    wall, along = (0, 1) if face == "x" else (1, 0)
    at = [part["at"][i] + c[i] for i in range(3)]
    at[wall] += h[wall]
    return {"kind": kind, "at": at, "face": face, "size": [2 * h[along], 2 * h[2]]}


def openings_of(parts):
    found = []
    for part in parts:
        boxes = part["boxes"]
        if part["piece"] == "window" and part.get("variant") == "lit" and len(boxes) >= 2:
            found_one = opening(part, boxes[1], "window")
            if part["at"][2] + boxes[1]["c"][2] <= WALL_TOP:
                found.append(found_one)
        elif part["piece"] == "door" and len(boxes) >= 2:
            found.append(opening(part, boxes[1], "door"))
    return found


def main():
    entities = {}
    for path in sorted(glob.glob(os.path.join(LIB, "assets", "*", "*", "parts.json"))):
        with open(path) as handle:
            model = json.load(handle)
        found = openings_of(model["parts"])
        if found:
            entities[model["asset"]] = {"tiles": model["tiles"], "openings": found}
    with open(OUT, "w") as handle:
        json.dump({"schemaVersion": 2, "voxelsPerTile": 128, "voxelsPerBlock": 85,
                   "entities": entities}, handle, indent=1)
        handle.write("\n")
    print(f"{len(entities)} buildings with lit openings → {OUT}")


if __name__ == "__main__":
    main()
