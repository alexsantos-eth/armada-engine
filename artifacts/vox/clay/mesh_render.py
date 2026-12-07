#!/usr/bin/env python3
# mesh_render.py — renders a model's shapes (a JSON file of vox_prefabs boxes) straight as clay
# meshes with Blender, onto its template canvas, with its normal map beside it (mesh_lib.py).
#
#   python3 mesh_render.py shapes.json sprite.png [--samples N] [--below]
#
# --below renders what the water shows of the model, as the old voxel renderer did: the shapes
# turned over on their footing (z → height − z) and seen by the same camera.
#
# shapes.json: {"tiles": [nx, ny, nz], "boxes": [{"c", "h", "r", "color", "kind"?, "rot"?, "shear"?}]}
# in skill units, as vox_prefabs builds them. vox_models.py, vox_buildings.py, vox_debris.py and
# vox_icons.py write that file and call this script for every sprite.
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mesh_lib  # noqa: E402


def main():
    args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else sys.argv[1:]
    samples = int(os.environ.get("VOX_SAMPLES", "32"))   # denoised meshes: 96 differs by under 1/255
    if "--samples" in args:
        at = args.index("--samples")
        samples = int(args[at + 1])
        del args[at:at + 2]
    below = "--below" in args
    if below:
        args.remove("--below")
    source, target = args
    data = json.load(open(source))
    boxes, tiles = data["boxes"], tuple(data["tiles"])
    if below:
        boxes = [mesh_lib.upside_down(b, tiles[2]) for b in boxes]
    mesh_lib.render(boxes, tiles, target, samples)
    print(f"ok {target}: {len(data['boxes'])} shapes")


if __name__ == "__main__":
    main()
