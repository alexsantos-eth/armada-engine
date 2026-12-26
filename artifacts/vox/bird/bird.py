#!/usr/bin/env python3
# bird.py — the meadow bird NPC: its clay model in every pose, and its three sprite sheets.
#
#   python3 artifacts/vox/bird/bird.py             writes the sheets' sidecars (.json)
#   python3 artifacts/vox/bird/bird.py --render    …and renders the sheets with Blender (the `bpy` module)
#   python3 artifacts/vox/bird/bird.py --preview   …renders two facings of every pose into
#                                                  lib/target/bird-preview.png, to judge the model
#
# The bird is a small songbird built from rounded boxes and blobs like every kit piece, in the
# palette of the kit, facing +x: a plump body, a round head with a yellow beak, folded wings, a short
# tail and two thin legs. It stands on z = 0. Like the rabbit it is drawn from sheets: one row per
# facing (the 16 of PLAYER_FACINGS, east first, counter-clockwise) and one column per pose.
#
#   idle  8 poses   standing about: the head dips to peck the ground and comes up to look around
#   walk  9 poses   column 0 stands; 1-8 are a quick hop-walk: the legs swap, the body bobs, the head nods
#   jump  5 poses   the wingbeat of a bird flying off, in the player's jump order: wings up, half
#                   down, down, half up, up. The game lifts the bird off the ground and carries it
#                   away; the poses only beat its wings.
#
# Out: lib/assets/bird/{idle,walk,jump}.png (the rendered sheets, cut into cells by
# lib/scripts/rasterize.py) and lib/assets/bird/{idle,walk,jump}.json (their sidecars). Rebuild
# the atlas afterwards (lib/scripts/build-atlas.sh) and recompile the game.
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CLAY = os.path.join(HERE, "..", "clay")
sys.path.insert(0, CLAY)

from vox_prefabs import blob, box, rot_x  # noqa: E402

ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
SIDECARS = os.path.join(ROOT, "lib", "assets", "bird")

FEATHER, WING, BREAST = "#c9a47a", "#9a7650", "#f1e6d2"
BEAK, LEGS, EYE, GLINT = "#f4bd43", "#d9a441", "#3b3632", "#f4f1e6"

FACINGS = [
    "east", "east-north-east", "north-east", "north-north-east", "north", "north-north-west",
    "north-west", "west-north-west", "west", "west-south-west", "south-west", "south-south-west",
    "south", "south-south-east", "south-east", "east-south-east",
]

# The cell of every pose on the 1x1x1 template canvas (1024 x 853, the foot at 512, 597), in
# canvas pixels: x, y, width, height. Wide enough for the wings spread in every facing.
CELL = (352, 357, 320, 300)
# Rendered at half the canvas resolution: twice what the atlas keeps (320 px a tile).
RENDER_PERCENT = 50
SAMPLES = 48


def bird(lift=0.0, peck=0.0, nod=0.0, left=0.0, right=0.0, spread=-1.0, breathe=0.0, tail=0.0):
    """The bird facing +x in one pose. Every argument is in kit units (a block is 28).
    lift: the whole body off the ground; peck: the head and breast tipped down to the ground;
    nod: the head pushed forward; left, right: that foot lifted; spread: the wings opened, from
    -1 (folded flat on the flanks) to 1 (up over the back) and below it, down; breathe: the
    flanks swelling; tail: the tail cocked up."""
    z = lift
    body_z = z + 5.5 - 1.2 * peck
    head_x = 6.5 + 3.5 * peck + nod
    head_z = z + 11.5 - 7.5 * peck
    out = [
        blob(-1 + 1.2 * peck, 0, body_z + 3.4, 15, 9.5 + breathe, 9 + breathe, FEATHER),   # the body
        blob(3 + 1.5 * peck, 0, body_z + 2.2, 9, 7.5, 6.4, BREAST),                        # the breast
        blob(head_x, 0, head_z, 7.6, 7.2, 7.2, FEATHER),                                   # the head
        box(head_x + 4.4, 0, head_z - 0.6, 3.6, 2.6, 1.8, BEAK, 0.7),                      # the beak
        box(-9.5, 0, z + 5.5 + 2.5 * tail, 9, 3.4, 1.8, WING, 0.7),                        # the tail
    ]
    for s in (-1, 1):
        out.append(box(head_x + 1.8, s * 3.2, head_z + 0.8, 1.2, 1, 1.6, EYE, 0.5))        # eye
        out.append(box(head_x + 2.1, s * 3.3, head_z + 1.6, 0.5, 0.5, 0.5, GLINT, 0.25))   # its glint
        lifted = left if s > 0 else right
        out.append(box(1, s * 2.2, z + lifted, 1.2, 1.2, 3.6, LEGS, 0.5))                  # leg
        out.append(box(2.4, s * 2.2, z + lifted, 3.4, 1.2, 0.8, LEGS, 0.4))                # foot
        # the wing, hinged at the shoulder: folded on the flank, lifted or beating down
        open_ = (spread + 1.0) / 2.0
        angle = s * (0.1 + 1.25 * max(spread, 0.0) + 0.3 * open_)
        out.append(blob(-1.5, s * (4.5 + 5.6 * open_), body_z + 4.2 + 3.6 * open_,
                        11, 6.5 + 6.5 * open_, 2.2, WING, rot_x(angle)))
    return out


def idle_poses():
    """One cycle of standing about: the head dips to the ground twice and comes up to look."""
    peck = (0.0, 0.25, 1.0, 0.2, 0.0, 0.9, 0.15, 0.0)
    return [bird(peck=peck[n], breathe=0.35 * math.sin(math.tau * n / 8),
                 nod=0.8 * math.sin(math.tau * n / 8)) for n in range(8)]


def walk_poses():
    """Standing, then a quick hop-walk: the feet swap twice, the body bobs and the head nods with each step."""
    out = [bird()]
    for n in range(8):
        t = math.tau * n / 8
        out.append(bird(lift=0.8 * max(0.0, math.sin(2 * t)), nod=1.2 * math.sin(t),
                        left=2.0 * max(0.0, math.sin(t)), right=2.0 * max(0.0, -math.sin(t)),
                        tail=0.3 * math.sin(2 * t)))
    return out


def jump_poses():
    """The wingbeat of a bird flying off, in the player's jump order: wings up, half down, down,
    half up, up. The game lifts the bird off the ground; the poses only beat its wings."""
    return [
        bird(spread=0.8, nod=1.0, left=1.2, right=1.2),                # takeoff: wings up, feet tucking
        bird(spread=0.05, nod=1.4, left=2.6, right=2.6, tail=0.6),     # rise: wings level
        bird(spread=-0.7, nod=1.6, left=2.8, right=2.8, tail=0.8),     # apex: wings down
        bird(spread=0.05, nod=1.4, left=2.6, right=2.6, tail=0.6),     # fall: wings level again
        bird(spread=0.8, nod=1.0, left=1.6, right=1.6),                # landing: wings up, feet down
    ]


SHEETS = {"idle": idle_poses, "walk": walk_poses, "jump": jump_poses}


def models():
    """Every pose's shapes; returns {sheet: [shapes of each pose]}."""
    return {sheet: list(poses()) for sheet, poses in SHEETS.items()}


def write_sidecar(sheet, frames):
    os.makedirs(SIDECARS, exist_ok=True)
    x, y, w, h = CELL
    data = {
        "frames": frames,
        "gap": 0.0,
        "cell": [float(x), float(y), float(w), float(h)],
        "facings": FACINGS,
    }
    with open(os.path.join(SIDECARS, sheet + ".json"), "w", encoding="utf-8") as file:
        json.dump(data, file, indent=2)
        file.write("\n")


def render_cells(boxes, rows, scratch, name, normals=False):
    """Renders the pose `boxes` in the facings `rows`; returns the cell images in that order.
    The cells are unlit, the colour of the fur with its ambient occlusion: the game lights them
    from the normal map that `normals` renders instead (see vox_render.py)."""
    import bpy

    import mesh_lib
    import vox_render as vr

    x, y, w, h = CELL
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mesh_lib.blender_object(mesh_lib.mesh_of(boxes), glow=mesh_lib.glows())
    vr.setup_scene(1, 1, 1, SAMPLES)
    scene = bpy.context.scene
    width, height = scene.render.resolution_x, scene.render.resolution_y
    scene.render.resolution_percentage = RENDER_PERCENT
    scene.render.use_border = True
    scene.render.use_crop_to_border = True
    scene.render.border_min_x, scene.render.border_max_x = x / width, (x + w) / width
    scene.render.border_min_y = 1 - (y + h) / height
    scene.render.border_max_y = 1 - y / height
    model = bpy.data.objects["model"]
    if normals:
        vr.show_normals(model)
    cells = []
    for row in rows:
        # Facing `row` heads at row · 22.5° on the ground, counted from the screen's right
        # towards its top; the model's +x heads that way once turned 45° more.
        model.rotation_euler = (0, 0, math.radians(row * 22.5 + 45))
        out = os.path.join(scratch, f"{name}_{row}.png")
        scene.render.filepath = out
        bpy.ops.render.render(write_still=True)
        cells.append(out)
    return cells


def lay_out(columns, target):
    """One image of `columns` (each a list of cell paths, top to bottom), side by side."""
    from PIL import Image

    first = Image.open(columns[0][0])
    cw, ch = first.size
    image = Image.new("RGBA", (cw * len(columns), ch * len(columns[0])))
    for column, cells in enumerate(columns):
        for row, cell in enumerate(cells):
            image.paste(Image.open(cell).convert("RGBA").resize((cw, ch)), (column * cw, row * ch))
    image.save(target)
    return cw, ch


def render(written):
    """Renders every pose in every facing and lays the cells out as one sheet per animation."""
    import tempfile

    os.makedirs(SIDECARS, exist_ok=True)
    scratch = tempfile.mkdtemp(prefix="bird-cells-")
    for sheet, poses in written.items():
        columns = []
        for column, boxes in enumerate(poses):
            columns.append(render_cells(boxes, range(len(FACINGS)), scratch, f"{sheet}_{column}"))
            print(f"{sheet} pose {column}: {len(FACINGS)} facings", flush=True)
        target = os.path.join(SIDECARS, f"{sheet}.png")
        cw, ch = lay_out(columns, target)
        print(f"ok {target}: {len(columns)} poses x {len(FACINGS)} facings, cell {cw} x {ch}")
        maps = [render_cells(boxes, range(len(FACINGS)), scratch, f"{sheet}_{column}_n", normals=True)
                for column, boxes in enumerate(poses)]
        lay_out(maps, os.path.join(SIDECARS, f"{sheet}.normal.png"))
        print(f"ok bird_{sheet}.normal.png", flush=True)


def preview(written):
    """Every pose of every sheet in one facing, side by side: a quick look at the model."""
    import tempfile

    scratch = tempfile.mkdtemp(prefix="bird-preview-")
    south_east = FACINGS.index("south-east")
    columns = [render_cells(boxes, [south_east, FACINGS.index("east")], scratch, f"{sheet}_{n}")
               for sheet, poses in written.items() for n, boxes in enumerate(poses)]
    target = os.path.join(ROOT, "lib", "target", "bird-preview.png")
    os.makedirs(os.path.dirname(target), exist_ok=True)
    lay_out(columns, target)
    print(f"ok {target}")


def main():
    written = models()
    for sheet, poses in written.items():
        write_sidecar(sheet, len(poses))
    if "--preview" in sys.argv:
        preview(written)
    if "--render" in sys.argv:
        render(written)


if __name__ == "__main__":
    main()
