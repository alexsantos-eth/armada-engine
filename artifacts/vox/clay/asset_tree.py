# asset_tree.py — where the files of one asset live under lib/assets.
#
# Every sprite of the game is a folder, lib/assets/<category>/<name>/, and the folder holds what
# the asset is made of:
#
#   sprite.png   the colour, rendered without light          normal.png   its normal map
#   data.json    id, name (what the maker shows) and tiles   block.vox    the model it is rendered from
#   parts.json   the pieces it is assembled from (what blows apart when gathered)
#   top.vox      terrain only: the top face on its own, laid over the side render
#   bare.png     icons only (lib/assets/item/<id>/): the bare render the UI icon is inked from
#
# Folders without a sprite.png are not sprites: lib/assets/item/<id>/ (an item's or tool's icon:
# block.vox, bare.png, data.json, and hand.vox for a tool's own model) and lib/assets/<npc>/states/ (the crab's
# and the rabbit's poses, one .vox each).
#
# The game still finds the sprite by `/assets/<category>/<name>.png` (the folder's own name and the
# file inside it are the packer's business: `lib/src/bin/pack_atlas.rs`), so a generator names an
# asset the way it always did, "tree/block_2.png", and this says where each file of it goes.
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.normpath(os.path.join(HERE, "..", "..", "..", "lib", "assets"))

# The categories that hold entities of the world; the rest is terrain and fixed sprites, whose names
# say which category they are in ("Grass flowers").
ENTITY_CATEGORIES = {"house", "building", "tree", "bush", "beach", "field", "rock", "barren", "animated"}


def key(asset):
    """`tree/block_2.png` or `/assets/tree/block_2.png` → `tree/block_2`."""
    return os.path.splitext(asset.removeprefix("/assets/"))[0]


def folder(asset):
    return os.path.join(ASSETS, *key(asset).split("/"))


def sprite(asset):
    return os.path.join(folder(asset), "sprite.png")


def normal(asset):
    return os.path.join(folder(asset), "normal.png")


def data(asset):
    return os.path.join(folder(asset), "data.json")


def model(asset):
    return os.path.join(folder(asset), "block.vox")


def top(asset):
    """Terrain blocks keep a second model, the top face alone, beside `block.vox`."""
    return os.path.join(folder(asset), "top.vox")


def parts(asset):
    return os.path.join(folder(asset), "parts.json")


def display_name(category, stem):
    """What the maker calls an asset: `block_hut_moss` of `house` is `Hut moss`, the plain
    `block_10` of `tree` is `Tree 10`, and terrain names its category (`Grass flowers`)."""
    if stem.startswith("p_"):
        return "Piece " + stem[2:]
    if stem.startswith("i_"):
        return "Item piece " + stem[2:]
    if category == "item":
        return stem.replace("_", " ").capitalize()
    tokens = stem.replace("-", "_").split("_")
    if tokens[0] == "block":
        tokens = tokens[1:]
    plain = not tokens or all(token.isdigit() for token in tokens)
    own = category not in ENTITY_CATEGORIES and (not tokens or tokens[0] != category)
    words = " ".join(([category] if own or plain else []) + tokens).replace("-", " ")
    return words[:1].upper() + words[1:]


def write_data(asset, tiles=None, name=None, **extra):
    """`data.json` of an asset: its id (the one the manifest gives it), its name and its footprint
    `tiles` ("2x1x2"; without it the footprint the file already has, or one tile; `False` for what
    has no footprint, an item's icon). `name` replaces the name made from the path, `extra` adds
    keys (where an item's icon comes from). Anything else the file already says is kept."""
    path = data(asset)
    document = {}
    if os.path.exists(path):
        with open(path, encoding="utf-8") as file:
            document = json.load(file)
    category, _, stem = key(asset).partition("/")
    document.update(id=f"{category}_{stem}", name=name or document.get("name") or display_name(category, stem), **extra)
    order = ["id", "name"]
    if tiles is not False:
        document["tiles"] = (document.get("tiles", "1x1x1") if tiles is None
                             else tiles if isinstance(tiles, str) else "x".join(str(n) for n in tiles))
        order.append("tiles")
    ordered = {k: document[k] for k in order}
    ordered.update({k: v for k, v in document.items() if k not in ordered})
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as file:
        json.dump(ordered, file, indent=2)
        file.write("\n")
