#!/usr/bin/env python3
"""Inks the voxel pieces the player can pick up, so they stand out from the scrap that fades away.

When an entity is gathered it blows apart into its kit pieces (`iso::debris`); the ones marked
`collect` in `content/json/entity-parts.json` stay floating as the items to pick up. Those get the
same ink line the item and tool icons wear (`build-ui-icons.py`: the very `outline` function and
colour), so what can be taken reads at a glance against the decorative pieces.

The bare render of every piece is its own sprite, lib/assets/debris/p_<hash>/sprite.png
(`vox_debris.py` writes it); this draws the line around it and writes lib/assets/debris/i_<hash>/,
the sprite a piece that really floats as a drop is drawn with (the p_ one, bare, is what scrap that fades uses). Changing the line never means rendering anything again:

    OUTLINE  the line's width, in pixels of the 1024-wide piece canvas (about 2 screen px at zoom 1)
    WOBBLE   how far it strays from a true offset curve

Run from anywhere: python3 lib/scripts/ink-debris.py [p_0123abcd …]   (needs Pillow, numpy)
then lib/scripts/build-atlas.sh. Each piece goes into its folder, lib/assets/debris/i_<hash>/.
"""

import importlib.util
import json
import shutil
import sys
import zlib
from pathlib import Path

from PIL import Image

OUTLINE = 10.0
WOBBLE = 2.0
WOBBLE_CELL = 30
MARGIN = round(OUTLINE + WOBBLE) + 4  # transparent border cropped around the piece for the line

lib = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(lib.parent / "artifacts" / "vox" / "clay"))
import asset_tree  # noqa: E402
from vox_parts_pack import collected_pieces  # noqa: E402
target = lib / "assets" / "debris"

_icons = importlib.util.spec_from_file_location("build_ui_icons", Path(__file__).with_name("build-ui-icons.py"))
icons = importlib.util.module_from_spec(_icons)
_icons.loader.exec_module(icons)


def ink(path):
    """The bare render at `path` with the ink line around its opaque part, on the same canvas."""
    image = Image.open(path).convert("RGBA")
    box = image.getchannel("A").point(lambda a: 255 if a > 8 else 0).getbbox()
    if box is None:
        return image
    area = (
        max(0, box[0] - MARGIN),
        max(0, box[1] - MARGIN),
        min(image.width, box[2] + MARGIN),
        min(image.height, box[3] + MARGIN),
    )
    seed = zlib.crc32(path.parent.name.encode())
    inked = icons.outline(image.crop(area), OUTLINE, WOBBLE, WOBBLE_CELL, seed)
    out = Image.new("RGBA", image.size, (0, 0, 0, 0))
    out.paste(inked, area[:2])
    return out


def main(names):
    stems = names or sorted(n.split("/")[-1] for n in collected_pieces())
    paths = [target / stem / "sprite.png" for stem in stems]
    for path in paths:
        asset = "debris/i_" + path.parent.name.removeprefix("p_")
        folder = target / asset.split("/")[1]
        folder.mkdir(parents=True, exist_ok=True)
        ink(path).save(folder / "sprite.png", optimize=True)
        # the piece's normal map goes along as it is: the ink line, drawn outside the piece, has none
        normals = path.with_name("normal.png")
        if normals.exists():
            shutil.copyfile(normals, folder / "normal.png")
        # a wide piece is drawn on a bigger canvas: the ink copy keeps its footprint or it would shrink
        tiles = json.loads(path.with_name("data.json").read_text()).get("tiles") if path.with_name("data.json").exists() else None
        asset_tree.write_data(asset, tiles=tiles)
    print(f"{len(paths)} pieces inked")


if __name__ == "__main__":
    main(sys.argv[1:])
