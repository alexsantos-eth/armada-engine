#!/usr/bin/env python3
# vox_shadow.py — the shadow volume of every entity model: which columns of its footprint are
# solid and between which heights, sampled from its shapes, for the engine to cast ground shadows
# from the real shape instead of from the sprite's cut-out.
#
#   python3 vox_shadow.py                 → lib/content/volumes/shadow-volumes.bin
#   python3 vox_shadow.py out.bin         → that file instead
#
# Samples the shapes of every model of vox_models.py and vox_buildings.py straight (the same shapes
# mesh_render.py renders): there is no .vox in between. Run it again whenever a model changes.
# Needs numpy.
#
# How a model is cut in columns and the format of the file are the engine's: see
# engine/tools/iso_assets/volumes.py. The engine reads it with iso_engine::lighting, where model x runs
# down-right on screen (world −y), model y down-left (world −x), and the anchor tile is the model's
# last along each axis.
import os
import sys

import clay
from iso_assets.volumes import encode, volume
from vox_buildings import MODELS as BUILT
from vox_models import MODELS as NATURE


def main(args):
    here = os.path.dirname(os.path.abspath(__file__))
    target = args[0] if args else os.path.join(
        here, "..", "..", "..", "lib", "content", "volumes", "shadow-volumes.bin")
    models = {**NATURE, **BUILT}
    volumes = {"/assets/" + asset: (tiles, volume([clay.shape(b, 0) for b in build()], tiles))
               for _, (build, tiles, asset) in sorted(models.items())}
    blob = encode(volumes)
    os.makedirs(os.path.dirname(os.path.abspath(target)), exist_ok=True)
    with open(target, "wb") as f:
        f.write(blob)
    print(f"{len(volumes)} shadow volumes, {len(blob) // 1024} KB → {os.path.relpath(target)}")


if __name__ == "__main__":
    main(sys.argv[1:])
