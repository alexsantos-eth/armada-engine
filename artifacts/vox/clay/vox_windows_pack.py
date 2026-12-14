#!/usr/bin/env python3
# vox_windows_pack.py — packs the lit windows of every building into lib/content/json/entity-windows.json.
#
#   python3 vox_models.py --parts && python3 vox_buildings.py --parts    → lib/assets/*/*/parts.json
#   python3 vox_windows_pack.py                                          → entity-windows.json
#
# A window is the `window` piece of the voxel kit; the ones built `lit` have a glass of the GLOW
# colour. The game lights those at night. Each is packed as the middle of its glass, in voxels from
# the anchor tile's foot, the wall it is pressed on (`x` or `y`) and the glass's width and height.
import glob
import json
import os

# A window whose glass sits above this height (voxels) is under the eaves, hidden by the roof.
WALL_TOP = 60.0

HERE = os.path.dirname(os.path.abspath(__file__))
LIB = os.path.join(HERE, "..", "..", "..", "lib")
OUT = os.path.join(LIB, "content", "json", "entity-windows.json")


def windows_of(parts):
    found = []
    for part in parts:
        if part["piece"] != "window" or part.get("variant") != "lit" or len(part["boxes"]) < 2:
            continue
        glass = part["boxes"][1]
        c, h = glass["c"], glass["h"]
        face = "x" if h[0] < h[1] else "y"
        across = h[1] if face == "x" else h[0]
        if part["at"][2] + c[2] > WALL_TOP:
            continue
        found.append({
            "at": [part["at"][i] + c[i] for i in range(3)],
            "face": face,
            "size": [2 * across, 2 * h[2]],
        })
    return found


def main():
    entities = {}
    for path in sorted(glob.glob(os.path.join(LIB, "assets", "*", "*", "parts.json"))):
        with open(path) as handle:
            model = json.load(handle)
        found = windows_of(model["parts"])
        if found:
            entities[model["asset"]] = {"tiles": model["tiles"], "windows": found}
    with open(OUT, "w") as handle:
        json.dump({"schemaVersion": 1, "voxelsPerTile": 128, "voxelsPerBlock": 85,
                   "entities": entities}, handle, indent=1)
        handle.write("\n")
    print(f"{len(entities)} buildings with lit windows → {OUT}")


if __name__ == "__main__":
    main()
