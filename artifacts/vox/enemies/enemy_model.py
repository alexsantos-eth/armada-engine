#!/usr/bin/env python3
# enemy_model.py — the night raiders: the player's own clay monkey, reshaped, repainted and dressed.
#
# Every raider is the mesh of ../player/model.npz with the skin weights it already has, so it moves
# with the very poses of the player's sheets (player_walk.py) and the recorded ones of player_clips.py:
#   * `shape` scales what hangs from each bone about its joint (a brute's fists, a runner's small
#     body) and `ears` pulls the ears up and back into points;
#   * `paint` swaps the fur, the face and the eyes, keeping the shading of the original colours;
#   * `dress` hangs shapes of the clay kit (../clay/vox_prefabs.py) from the bones: horns, tusks,
#     plates of rock, a crown. They are written on the monkey's own body, before the reshaping.
#
#   python3 enemy_model.py --cell grunt walk 14 3 out.png    one cell, for looking at
#   python3 enemy_model.py [grunt runner brute king]         the sheets → lib/assets/raider-<kind>/*.png
import json
import math
import os
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "player"))
sys.path.insert(0, os.path.join(HERE, "..", "clay"))

import player_clips as pc        # noqa: E402
import player_model as pm        # noqa: E402
import player_walk as pw         # noqa: E402
import vox_prefabs as vp         # noqa: E402

ASSETS = os.path.normpath(os.path.join(HERE, "..", "..", "..", "lib", "assets"))
FOLDER = "raider-%s"
CX, CY = pm.CX, pm.CY
# The figure is drawn at this share of the player's resolution; the game scales it back up.
K = 0.8
# The window every pose is drawn in (figure units round the feet), before the sheet is fitted.
WINDOW = (CX - 330, CY - 470, 660, 640)
BODY, HEAD, ARM_L, ARM_R, LEG_L, LEG_R = range(6)

BONE = "#eadfc4"
HORN = "#d8c39a"
STONE = "#7c8089"
STONE_DARK = "#5b5f69"
MOSS = "#7da03c"
COPPER = "#c56a34"
GEM = "#4fd6c4"
INK = "#1d1722"



def brow(side, colour):
    """A slanted ridge over an eye, set in the forehead: low at the nose, high at the temple."""
    return vp.stick((13.0, side * 2.2, 44.6), (9.4, side * 12, 48.6), 4.6, colour, 1.8)


def curved(points, thick, thin, colour):
    """A tapering curved bar through `points`: overlapping balls, so its bends show no joint."""
    out, last = [], len(points) - 1
    for i in range(last * 6 + 1):
        k = min(i // 6, last - 1)
        t = i / 6 - k
        at = [points[k][j] * (1 - t) + points[k + 1][j] * t for j in range(3)]
        d = thick + (thin - thick) * i / (last * 6)
        out.append(vp.blob(*at, d, d, d, colour))
    return out


def horn(side):
    """A horn rising off the side of the head and curling in."""
    return curved([(-1, side * 11.5, 51), (-2, side * 16, 57), (-1, side * 16.5, 63), (1, side * 13.5, 68)], 7, 2.6, HORN)


def grunt():
    dress = {HEAD: [brow(s, "#4c3560") for s in (-1, 1)] + horn(-1) + horn(1)}
    return dict(paint=("#77529a", BONE, "#ff7a2f"), shape={ARM_L: (1.05, 1.05, 1.05), ARM_R: (1.05, 1.05, 1.05)},
                ears=(0.72, 0.0), arms=-62, dress=dress)


def runner():
    crest = [vp.blob(11 - 5.4 * i, 0, 55 + (1.5, 3.6, 4.2, 2.8, -1.5, -7)[i], 9.5, 6.4, (11, 14, 15, 14, 12, 10)[i],
                     "#ffb52e", vp.rot_y(math.radians(18 - 17 * i))) for i in range(6)]
    dress = {HEAD: crest + [brow(s, "#8e2a22") for s in (-1, 1)]}
    return dict(paint=("#d9503a", "#f7d9a4", "#ffe04a"),
                shape={BODY: (0.78, 0.74, 0.96), HEAD: (0.92, 0.88, 0.88), ARM_L: (0.78, 0.78, 1.0),
                       ARM_R: (0.78, 0.78, 1.0), LEG_L: (0.95, 0.82, 1.25), LEG_R: (0.95, 0.82, 1.25)},
                ears=(0.9, 1.15), arms=58, dress=dress)


def brute():
    plates = []
    for s in (-1, 1):
        plates += [vp.blob(-1, s * 14.5, 24.5, 13, 10, 8, STONE, vp.rot_x(math.radians(-s * 24))),
                   vp.blob(-3, s * 12, 27.5, 8, 7, 6, STONE_DARK), vp.blob(3, s * 15, 27, 5, 5, 4, STONE)]
    plates += [vp.blob(-14, 0, 20, 7, 20, 14, STONE), vp.blob(-15, -4, 25, 6, 9, 7, STONE_DARK),
               vp.blob(-16, 5, 23, 5, 8, 6, MOSS)]
    tusks = [t for s in (-1, 1) for t in curved([(15, s * 10.5, 27.4), (17.6, s * 12.6, 28.4), (17.4, s * 13.8, 33)], 4.2, 2, BONE)]
    cap = [vp.blob(-1, 1, 54, 24, 26, 7, MOSS), vp.blob(6, -7, 54.5, 11, 10, 6, "#96b84a"),
           vp.blob(-7, 7, 55.5, 10, 10, 6, "#6a8f34"), vp.blob(-3, -4, 58, 6, 6, 5, STONE)]
    dress = {BODY: plates, HEAD: tusks + cap + [brow(s, "#3f5a49") for s in (-1, 1)]}
    return dict(paint=("#5f8a72", "#c9d3b0", "#ffd23c"),
                shape={BODY: (1.22, 1.30, 1.20), HEAD: (0.84, 0.82, 0.80), ARM_L: (1.55, 1.55, 1.18),
                       ARM_R: (1.55, 1.55, 1.18), LEG_L: (1.12, 1.12, 1.0), LEG_R: (1.12, 1.12, 1.0)},
                ears=(0.6, 0.0), arms=0, dress=dress)


def king():
    ring = lambda a, r, z: (r * math.cos(a) - 0.5, (r + 1) * math.sin(a), z)
    band = [vp.blob(*ring(math.radians(i * 5), 12.6, 52.6), 5.4, 5.4, 7, COPPER) for i in range(72)]
    for i in range(6):
        a = math.radians(i * 60)
        band += curved([ring(a, 12.8, 53), ring(a, 14.4, 61.5)], 6, 3.4, COPPER)
        band += [vp.blob(*ring(a, 14.8, 63.6), 5.6, 5.6, 6.6, GEM)]
    collar = [vp.blob(4 - abs(i) * 2.6, i * 5.2, 26 + abs(i) * 0.2, 10, 8, 8, "#b8404a") for i in range(-3, 4)]
    collar += [vp.blob(-13, 0, 17, 7, 25, 25, "#8f2c3c")]
    plates = [vp.blob(-1, s * 16, 26, 12, 9, 10, COPPER, vp.rot_x(math.radians(-s * 30))) for s in (-1, 1)]
    plates += [vp.blob(-1, s * 18.5, 29, 5, 5, 6, GEM, vp.rot_x(math.radians(-s * 30))) for s in (-1, 1)]
    dress = {BODY: collar + plates, HEAD: band + [brow(s, "#17141f") for s in (-1, 1)]}
    return dict(paint=("#4a4460", "#b9a9d0", "#6ff0e0"),
                shape={BODY: (1.15, 1.22, 1.15), HEAD: (0.95, 0.94, 0.92), ARM_L: (1.4, 1.4, 1.15),
                       ARM_R: (1.4, 1.4, 1.15), LEG_L: (1.1, 1.1, 1.0), LEG_R: (1.1, 1.1, 1.0)},
                ears=(0.6, 0.0), arms=0, dress=dress)


KINDS = {"grunt": grunt, "runner": runner, "brute": brute, "king": king}


def rgb(colour):
    return np.array([int(colour[i:i + 2], 16) / 255 for i in (1, 3, 5)], np.float32)


def repainted(v, colour, weight, paint):
    """The skin's colours swapped by what each vertex is: the fur, the face, or the eyes."""
    fur, face, eye = (rgb(c) for c in paint[:3])
    light = colour.mean(axis=1)
    out = np.empty_like(colour)
    # How far a colour is from the fur towards the face: the face is lighter and paler.
    pale = np.clip((colour[:, 2] - 0.36) / 0.20, 0, 1)[:, None]
    out[:] = fur * (light / 0.47)[:, None] * (1 - pale) + face * np.clip(light / 0.82, 0, 1.1)[:, None] * pale
    front = (weight[:, HEAD] > 0.5) & (v[:, 0] > 45) & (np.abs(v[:, 1]) < 52)
    # The eyes glow: their black is the eye's colour and their dot a dark slit of a pupil.
    black = np.clip((0.42 - light) / 0.2, 0, 1)[:, None] * front[:, None]
    out = out * (1 - black) + eye * black
    dot = front & (colour.min(axis=1) > 0.88) & (np.abs(v[:, 1]) < 32) & (v[:, 2] > 135) & (v[:, 2] < 154)
    out[dot] = rgb(paint[3] if len(paint) > 3 else INK)
    return np.clip(out, 0, 1)


def eared(v, weight, ears):
    """The ears shrunk to `size` and drawn up and back by `point` per unit they stick out."""
    size, point = ears
    side = np.abs(v[:, 1])
    out = np.clip((side - 64) / 12, 0, 1) * (weight[:, HEAD] > 0.5)
    middle = np.array([-2.0, 0.0, 165.0], np.float32)
    w = v.copy()
    w[:, 0] = v[:, 0] + out * ((v[:, 0] - middle[0]) * (size - 1) - point * 0.7 * np.maximum(side - 64, 0))
    w[:, 2] = v[:, 2] + out * ((v[:, 2] - middle[2]) * (size - 1) + point * 1.2 * np.maximum(side - 64, 0))
    w[:, 1] = np.sign(v[:, 1]) * (side - out * np.maximum(side - 64, 0) * (1 - size) * 0.8)
    return w


def reshaped(points, weight, joints, shape, skin):
    """The points with what hangs from each bone scaled about its joint, and the joints moved so the
    feet stay on the ground and the limbs on the body. `skin` marks the monkey's own points."""
    scale = np.ones((6, 3))
    for bone, by in shape.items():
        scale[bone] = by
    moved = joints.copy()
    for leg in (LEG_L, LEG_R):
        moved[leg] = joints[leg] * scale[leg]
        moved[leg, 1] = joints[leg, 1] * scale[BODY, 1]
    rise = moved[LEG_L, 2] - joints[LEG_L, 2]
    # The body grows up from where the legs meet it.
    foot = joints[LEG_L, 2]
    up = lambda z: foot + rise + (z - foot) * scale[BODY, 2]
    moved[BODY] = (0, 0, up(joints[BODY, 2]))
    moved[HEAD] = (0, 0, up(joints[HEAD, 2]))
    for arm in (ARM_L, ARM_R):
        moved[arm] = (joints[arm, 0], joints[arm, 1] * scale[BODY, 1], up(joints[arm, 2]))
    # The skin of the body narrows to the head's own width at the neck, so no shelf shows under the chin.
    neck = np.clip((points[:, 2:3] - 78) / 30, 0, 1) * skin[:, None]
    chest = scale[BODY] * (1 - neck) + np.minimum(scale[BODY], scale[HEAD] * 0.96) * neck
    chest[:, 2] = scale[BODY, 2]
    out = np.zeros_like(points)
    for bone in range(6):
        by = chest if bone == BODY else scale[bone]
        out += weight[:, bone:bone + 1] * ((points - joints[bone]) * by + moved[bone]).astype(np.float32)
    return out, moved


_clouds = {}


def cloud_of(kind):
    """The raider's mesh in the layout of player_model.cloud: skin first, then what it wears."""
    if kind in _clouds:
        return _clouds[kind]
    d = np.load(pm.MODEL)
    spec = KINDS[kind]()
    v, n = d["v"].astype(np.float32), d["n"].astype(np.float32)
    w, f = d["w"].astype(np.float32) / 255, d["f"].astype(np.int64)
    w /= np.maximum(w.sum(axis=1, keepdims=True), 1e-6)
    colour = repainted(v, d["c"].astype(np.float32) / 255, w, spec["paint"])
    parts_v, parts_n, parts_c, parts_w, parts_f = [eared(v, w, spec["ears"])], [n], [colour], [w], [f]
    for bone, shapes in spec["dress"].items():
        sv, sn, sc, sf = pm.shape_mesh(shapes)
        own = np.zeros((len(sv), 6), np.float32)
        own[:, bone] = 1
        parts_f.append(sf + sum(len(x) for x in parts_v))
        for into, more in ((parts_v, sv), (parts_n, sn), (parts_c, sc), (parts_w, own)):
            into.append(more)
    v, n, colour, w = (np.concatenate(x).astype(np.float32) for x in (parts_v, parts_n, parts_c, parts_w))
    f = np.concatenate(parts_f)
    v, joints = reshaped(v, w, d["joints"].astype(float), spec["shape"],
                         np.arange(len(v)) < len(d["v"]))
    a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
    face = np.cross(b - a, c - a)
    # The skin's normals after the reshaping: the triangles' own, since the scaling is not even.
    n = np.zeros_like(v)
    for k in range(3):
        np.add.at(n, f[:, k], face)
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
    _clouds[kind] = (v, n.astype(np.float32), colour, w, f, np.full(len(f), 1e9, np.float32), joints)
    return _clouds[kind]


def poses(kind, sheet, column):
    """The player's pose for a cell, the arms of the walk held the way the raider holds them."""
    if sheet == "strike":
        return pc.pose(KINDS[kind]().get("clip", "claw"), column)
    if sheet == "fall":
        return pc.pose("hurt", 0) if column == 0 else pc.pose("fall", column - 1)
    parts = pw.pose(0.0, False) if column == 0 else pw.pose((column - 1) / pw.FRAMES, True)
    hold = math.radians(KINDS[kind]()["arms"])
    for part, _ in parts:
        if pm.bone_of(part) in (ARM_L, ARM_R):
            part.pivot, part.swing = pm.monkey.SHOULDER, part.swing * (0.35 if hold else 1.0) + hold
    return parts


def render_cell(job):
    """One cell: `row` counts the facings of its own sheet, one of every `TURNS` of the player's."""
    kind, sheet, row, column = job
    pm._cloud = cloud_of(kind)
    pm.OUT_SCALE = 0.5 * K
    yaw = pw.facing_yaw(row * TURNS.get(sheet, 1))
    parts = PLAYER_POSES[sheet](column, yaw) if sheet in PLAYER_POSES else poses(kind, sheet, column)
    return row, column, pm.render(parts, yaw, WINDOW, sheet == "idle", sheet == "jump")


# The sheets posed just as the player's are, `sheet: (column, yaw) -> parts`; only the helpers have them.
PLAYER_POSES = {}
# How many of the player's facings each row of a sheet stands for; one when it is not here.
TURNS = {}
COLUMNS = {"walk": pw.FRAMES + 1, "strike": len(pc.CLIPS["claw"]),
           "fall": 1 + len(pc.CLIPS["fall"])}


# The sheets cut to the same window, group by group.
GROUPS = [list(COLUMNS)]


def draw(kind, sheets):
    """The `sheets` of a raider, unlit and as normals, cropped to the one window all of them share."""
    folder = os.path.join(ASSETS, FOLDER % kind)
    os.makedirs(folder, exist_ok=True)
    rows = {sheet: len(pw.FACINGS) // TURNS.get(sheet, 1) for sheet in sheets}
    drawn, box = {}, None
    for mode, suffix in (("unlit", ""), ("normals", ".normal")):
        os.environ["ARMADA_RENDER"] = mode
        with ProcessPoolExecutor(max_workers=4) as pool:
            for sheet in sheets:
                jobs = [(kind, sheet, r, c) for r in range(rows[sheet]) for c in range(COLUMNS[sheet])]
                for row, column, pixels in pool.map(render_cell, jobs, chunksize=4):
                    image = Image.fromarray(pixels, "RGBA")
                    drawn[sheet, suffix, row, column] = image
                    ink = image.getchannel("A").point(lambda a: 255 if a > 8 else 0).getbbox()
                    box = ink if box is None else (min(box[0], ink[0]), min(box[1], ink[1]),
                                                   max(box[2], ink[2]), max(box[3], ink[3]))
    os.environ.pop("ARMADA_RENDER", None)
    box = (box[0] - 3, box[1] - 3, box[2] + 3, box[3] + 3)
    w, h = box[2] - box[0], box[3] - box[1]
    # The window's corner on the template canvas once the figure is K its size about its feet.
    x = CX + (WINDOW[0] - CX) * K + box[0] / 0.5
    y = CY + (WINDOW[1] - CY) * K + box[1] / 0.5
    for sheet in sheets:
        for suffix in ("", ".normal"):
            page = Image.new("RGBA", (w * COLUMNS[sheet], h * rows[sheet]), (0, 0, 0, 0))
            for row in range(rows[sheet]):
                for column in range(COLUMNS[sheet]):
                    page.paste(drawn[sheet, suffix, row, column].crop(box), (column * w, row * h))
            page.save(os.path.join(folder, "%s%s.png" % (sheet, suffix)), optimize=True)
        grid = {"frames": COLUMNS[sheet], "gap": 0.0, "cell": [x, y - pm.CANVAS_TOP, w / 0.5, h / 0.5],
                "facings": pw.FACINGS[::TURNS.get(sheet, 1)]}
        with open(os.path.join(folder, sheet + ".json"), "w", encoding="utf-8") as file:
            json.dump(grid, file, indent=2)
            file.write("\n")
    print("ok", kind, ", ".join(sheets), "%d x %d a cell" % (w, h), flush=True)


def main():
    args = sys.argv[1:]
    if args and args[0] == "--cell":
        kind, sheet, row, column, path = args[1], args[2], int(args[3]), int(args[4]), args[5]
        Image.fromarray(render_cell((kind, sheet, row, column))[2], "RGBA").save(path)
        return
    chosen = [arg for arg in args if arg in COLUMNS]
    for kind in [arg for arg in args if arg in KINDS] or KINDS:
        for group in GROUPS:
            sheets = [sheet for sheet in group if not chosen or sheet in chosen]
            if sheets:
                draw(kind, sheets)


if __name__ == "__main__":
    main()
