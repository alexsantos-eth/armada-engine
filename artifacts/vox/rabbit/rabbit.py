#!/usr/bin/env python3
# rabbit.py — the meadow rabbit NPC: its clay model in every pose, and its three sprite sheets.
#
#   python3 artifacts/vox/rabbit/rabbit.py             writes the sheets' sidecars (.json)
#   python3 artifacts/vox/rabbit/rabbit.py --render    …and renders the sheets with Blender (the `bpy` module)
#   python3 artifacts/vox/rabbit/rabbit.py --preview   …renders two facings (south-east and east) of every pose
#                                                      into lib/target/rabbit-preview.png, to judge the model
#
# The rabbit is built from rounded boxes like every kit piece (vox_prefabs.box), in the palette of
# the kit, facing +x: a round body over big haunches, long hind feet, small front paws, a head
# with a pale muzzle, two long ears and a white scut. It has no slab of its own and stands on
# z = 0. Like the crab it is drawn from sheets: one row per facing (the 16 of PLAYER_FACINGS,
# east first, counter-clockwise) and one column per pose, every cell a clay render of the same
# model turned on its foot so the sun stays where it is.
#
#   idle  8 poses   sitting up: the nose twitches, the ears flick, the flanks breathe (one cycle of
#                   the client's idle period, 0.9 s)
#   walk  9 poses   column 0 sits; 1–8 are two little hops, four poses each: gather, push off
#                   the hind feet, stretched in the air, land on the front paws. The hop is low
#                   and lives in the sprite: the game keeps the rabbit's feet on the ground.
#   jump  5 poses   takeoff, rise, apex, fall, landing: the bigger hop the game lifts off the
#                   ground now and then (the client's jump phases, in the player's order)
#
# Out: lib/assets/rabbit/{idle,walk,jump}.png (the rendered sheets, cut into cells
# by the packer) and lib/assets/rabbit/{idle,walk,jump}.json (their sidecars). Rebuild
# the atlas afterwards (lib/scripts/build-atlas.sh) and recompile the game.
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
CLAY = os.path.join(HERE, "..", "clay")
sys.path.insert(0, CLAY)

import clay  # noqa: E402
from iso_assets.template import FACINGS  # noqa: E402
from iso_assets.tree import write_grid  # noqa: E402
from vox_prefabs import FUR, PINK, SOOT, WHITE, box  # noqa: E402

ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
ASSETS = os.path.join(ROOT, "lib", "assets")

BELLY, EAR, EYE, GLINT = WHITE, PINK, SOOT, WHITE

# The cell of every pose on the 1x1x1 template canvas (1024 x 853, the foot at 512, 597), in
# canvas pixels: x, y, width, height. Wide enough for the stretched body in every facing and
# tall enough for the ears of a rabbit at the top of a sprite hop.
CELL = (352, 357, 320, 300)
# It is rendered at half the canvas resolution, twice what the atlas keeps (320 px a tile).
SAMPLES = 48


def rabbit(lift=0.0, gather=0.0, stretch=0.0, rear=0.0, front=0.0, ears=0.0, flick=0.0,
           nose=0.0, breathe=0.0, look=0.0):
    """The rabbit facing +x in one pose. Every argument is in kit units (a block is 28).
    lift: the whole body off the ground (a sprite hop); gather: the body bunched over its feet;
    stretch: the body drawn out, hind feet back and front paws forward (in the air);
    rear: the hind feet off the ground; front: the front paws off the ground;
    ears: the ears laid back; flick: one ear dropped a little; nose: the nose up a little;
    breathe: the flanks swelling; look: the head turned up."""
    z = lift
    long = 13 + 3 * stretch - 2 * gather
    tall = 9 - 1.5 * stretch + 1.0 * gather + breathe
    head_x = 7.5 + 2.5 * stretch - 1.5 * gather
    head_z = z + 7.5 - 1.2 * stretch + 0.8 * gather + look
    out = [
        box(-2, 0, z + 2.5, long, 11 + breathe, tall, FUR, 4.6),               # the body
        box(1.5 + stretch, 0, z + 3, 5, 8, 6, BELLY, 2.4),                     # the chest
        box(-9.5 - 1.5 * stretch + gather, 0, z + 6 - stretch, 4, 4, 4, WHITE, 2.0),  # the scut
    ]
    for s in (-1, 1):
        out.append(box(-5.5 + gather, s * 4.5, z + 1.5, 8, 4, 7.5, FUR, 3.4))        # haunch
        out.append(box(-5 - 3 * stretch + 2 * gather, s * 4, z + rear, 8, 3, 2.5, FUR, 1.2))  # hind foot
        out.append(box(5 + 2.5 * stretch - gather, s * 2.5, z + front, 3, 2.5, 4.5, FUR, 1.2))  # front paw
        out.append(box(head_x + 3, s * 3.6, head_z + 3.2, 1.4, 1.2, 1.8, EYE, 0.6))  # eye
        out.append(box(head_x + 3.5, s * 3.6, head_z + 4.2, 0.6, 0.6, 0.6, GLINT, 0.3))  # its glint
        lean = ears + (0.8 * flick if s > 0 else 0.0)
        ear_x = head_x - 0.5 - lean
        out.append(box(ear_x, s * 2, head_z + 7, 2.5, 3, 5, FUR, 1.2))               # ear, low
        out.append(box(ear_x - 1.2 * lean, s * 2.2, head_z + 11, 2.5, 3, 5, FUR, 1.2))  # ear, high
        out.append(box(ear_x + 1.2, s * 2, head_z + 8, 0.8, 2, 4, EAR, 0.4))         # inside, low
        out.append(box(ear_x + 1.2 - 1.2 * lean, s * 2.2, head_z + 11, 0.8, 2, 4, EAR, 0.4))  # inside, high
    out.append(box(head_x, 0, head_z, 9, 8, 8, FUR, 3.6))                            # the head
    out.append(box(head_x + 4, 0, head_z + 0.5 + nose * 0.4, 3, 5, 3.5, BELLY, 1.4))  # the muzzle
    out.append(box(head_x + 5.2, 0, head_z + 2.8 + nose, 1, 1.6, 1, EAR, 0.4))       # the nose
    return out


def idle_poses():
    """One cycle of sitting about: the nose twitches twice, an ear flicks, the flanks breathe."""
    out = []
    for n in range(8):
        t = n / 8
        out.append(rabbit(nose=0.6 * max(0.0, math.sin(2 * math.tau * t)),
                          breathe=0.5 * math.sin(math.tau * t),
                          flick=1.0 if n in (5, 6) else 0.0,
                          look=0.4 * (1 - math.cos(math.tau * t))))
    return out


def hop(phase):
    """One of the four poses of a little hop: gather, push off, stretched in the air, land."""
    return [
        dict(gather=1.0, ears=0.6),
        dict(lift=1.0, stretch=0.6, front=1.5, ears=1.2, look=-0.3),
        dict(lift=2.5, stretch=1.0, rear=1.0, front=0.6, ears=1.6),
        dict(lift=0.6, stretch=0.3, rear=1.8, ears=1.0, look=-0.6),
    ][phase]


def walk_poses():
    """Sitting, then two little hops of four poses each."""
    return [rabbit()] + [rabbit(**hop(phase)) for _ in range(2) for phase in range(4)]


def jump_poses():
    """The five phases of the bigger hop, in the player's order: takeoff, rise, apex, fall,
    landing. The game lifts the rabbit off the ground; the poses only bend its body."""
    return [
        rabbit(gather=1.4, ears=0.8, look=-0.4),                      # takeoff: bunched to spring
        rabbit(stretch=1.0, front=2.0, ears=1.8, look=0.8),           # rise: drawn out, ears back
        rabbit(stretch=0.6, rear=1.5, front=1.5, ears=1.4, look=0.4),  # apex: tucked a little
        rabbit(stretch=0.8, rear=2.5, ears=1.0, look=-0.8),           # fall: paws reaching down
        rabbit(gather=0.8, rear=0.8, ears=0.4, look=-0.4),            # landing: the haunches give
    ]


SHEETS = {"idle": idle_poses, "walk": walk_poses, "jump": jump_poses}



def models():
    """Every pose's shapes; returns {sheet: [shapes of each pose]}."""
    return {sheet: list(poses()) for sheet, poses in SHEETS.items()}


def preview(written):
    """Every pose of every sheet in two facings, side by side: a quick look at the model."""
    target = os.path.join(ROOT, "lib", "target", "rabbit-preview.png")
    poses = [boxes for poses in written.values() for boxes in poses]
    clay.render_sheet(poses, CELL, target, SAMPLES, ("south-east", "east"))
    print(f"ok {target}")


def main():
    written = models()
    if "--preview" in sys.argv:
        preview(written)
    for sheet, poses in written.items():
        write_grid(ASSETS, f"rabbit/{sheet}", len(poses), CELL, FACINGS)
        if "--render" in sys.argv:
            target = os.path.join(ASSETS, "rabbit", f"{sheet}.png")
            clay.render_sheet(poses, CELL, target, SAMPLES)
            print(f"ok {target}: {len(poses)} poses x {len(FACINGS)} facings", flush=True)


if __name__ == "__main__":
    main()
