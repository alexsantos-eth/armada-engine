#!/usr/bin/env python3
"""Packs lib/assets/ into the atlas with the engine's packer (engine/tools/iso_assets).

    pack-assets.py      (from lib/; build-atlas.sh runs it)

It writes the pages content/images/atlas.png, atlas-1.png... with the normals of each page under its colour, one
texture per sheet of poses beside them, content/json/assets.manifest.json, and the half-size copy for phones in
content/images/lite/ and content/json/assets.lite.json. How it packs is in engine/docs/ASSETS.md; what is here is
what Armada changes of its settings (iso_assets.config.PackConfig)."""
import sys
from pathlib import Path

LIB = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(LIB.parent / "engine" / "tools"))

from iso_assets.config import PackConfig  # noqa: E402
from iso_assets.pack import pack  # noqa: E402

CONFIG = PackConfig(
    # The blocks of ground are drawn side by side: a soft edge between two of them would show as a line.
    flush=(r"/assets/(grass|ground|sand|ice|snow|path|widepath|snowpath|snowwidepath)/block[^/]*\.png$",),
    flush_ridge=0,
    lite_flush=(
        r"/assets/(grass|ground|sand|ice|snow|(snow)?(wide)?path|(snow)?widetaper|(ground|sand|groundsand)edge)/",
    ),
    # Nothing the open world is made of: it goes to a second page first when the lite atlas outgrows one.
    lite_last=("/assets/(defence|turret|debris)/",),
)


def main():
    document = pack("assets", "content/images/atlas.png", "content/json/assets.manifest.json",
                    "content/images/lite/atlas.png", "content/json/assets.lite.json", CONFIG)
    sheets = sum("sheet" in entry for entry in document["entries"])
    print(f"{len(document['entries']) - sheets} sprites and {sheets} sheets")


if __name__ == "__main__":
    main()
