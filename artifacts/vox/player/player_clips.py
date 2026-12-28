# player_clips.py — poses taken from recorded clips, for the player and for the raiders shaped from
# it. player_clips.json keeps only the frames the sheets draw, each with the turn of the chest, the
# hips and the head, the direction of each arm (shoulder to hand) and leg (hip to ankle), and how
# far the hips went up (`lift`, a share of their height):
#
#   throw  6  an overhand throw of the right hand: cocked, whip, RELEASE, follow through, settles
#   cast   6  a spell pushed out with the right palm: wound back, turn, PUSH, held, lowers, guard
#   claw   5  a raider's swipe: guard, wound back, HIT, across the body, the way back
#   hurt   1  doubled over by a hit
#   fall   4  thrown on its back: off its feet, over, lands, lies flat
#
# `throw_walk` keeps the arms of the throw over the stride of the walk, for a player on the move.
#
#   python3 player_model.py throw throw_walk cast   -> lib/assets/player-16/*.png
#   python3 ../enemies/enemy_model.py               -> the raiders' strike and fall sheets
import json
import math
import os

import monkey
from player_gather import TurnedPart, aim, damp, mat_mul, mat_vec
from player_walk import BOB, FOOT_LIFT, LEG_SWING

HERE = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(HERE, "player_clips.json"), encoding="utf-8") as _file:
    CLIPS = json.load(_file)["clips"]

NECK = (0, 0, monkey.HEAD)
HIP = (0, 0, monkey.HIP[1])
# How much of each clip's turns is kept: a head this big on a body this short hides the face when
# it hunches as far as a person does. `legs` closes the stance to what the short legs can stand and
# `lift` is how much of the hips' way up or down is kept.
STANDING = dict(body=0.6, head=0.4, legs=0.55, lift=0.6)
SWIPE = dict(body=0.7, head=0.35, legs=0.6, lift=0.7)
DOUBLED = dict(body=0.75, head=0.45, legs=0.6, lift=0.8)
FLYING = dict(body=0.95, head=0.95, legs=0.9, lift=0.8)
KEPT = {"throw": dict(STANDING, body=0.85), "cast": STANDING, "claw": SWIPE, "hurt": DOUBLED, "fall": FLYING}
# The figure is rounder than a person: lying down, its middle stays this far over the ground.
FLAT = -26.0


def stride(index, frames):
    """The legs of the walk, a stride over the `frames` columns of a clip."""
    out, phase = [], index / frames
    for side in (-1, 1):
        swing = side * math.radians(LEG_SWING) * math.sin(2 * math.pi * phase)
        rise = FOOT_LIFT * max(0.0, side * math.cos(2 * math.pi * phase))
        spread = (-math.sin(swing), side * 0.05, -math.cos(swing))
        out += [(TurnedPart(*p, turn=aim(spread), pivot=(0, side * 38, HIP[2])), rise)
                for p in monkey.leg(side)]
    return out


def pose(name, index, walking=False):
    """The figure's parts in column `index` of the clip `name`, each with how far it rises."""
    f, kept = CLIPS[name][index], KEPT[name]
    body, head = damp(f["body"], kept["body"]), damp(f["head"], kept["head"])
    hips = damp(f["hips"], kept["body"])
    lift = max(f["lift"] * HIP[2] * kept["lift"], FLAT)
    if walking:
        lift = BOB * (1 + math.cos(4 * math.pi * index / len(CLIPS[name]))) / 2

    def carried(point, turn=body):
        """Where a point of the standing figure goes with the body (turned about the hips)."""
        q = tuple(point[i] - HIP[i] for i in range(3))
        return tuple(a + b for a, b in zip(mat_vec(turn, q), HIP))

    parts = stride(index, len(CLIPS[name])) if walking else []
    for side in () if walking else (-1, 1):
        dx, dy, dz = f["leg%+d" % side]
        k = kept["legs"]
        hip = (0, side * 38, HIP[2])
        # Off the ground the legs go with the hips; on it the feet stay where they stand.
        flies = name == "fall"
        to, rise = (carried(hip, hips), lift) if flies else (hip, 0.0)
        turn = aim((dx * k, dy * k, dz if flies else dz - (1 - k)))
        parts += [(TurnedPart(*p, turn=turn, pivot=hip, to=to), rise) for p in monkey.leg(side)]
    parts += [(TurnedPart(*p, turn=body, pivot=HIP), lift) for p in monkey.body() + monkey.tail()]
    parts += [(TurnedPart(*p, turn=head, pivot=NECK, to=carried(NECK)), lift) for p in monkey.head()]
    # An arm keeps its place against the chest, whose turn was damped.
    loose = mat_mul(body, transposed(f["body"]))
    for side in (-1, 1):
        shoulder = (0, side * 58, monkey.SHOULDER[1])
        turn = aim(mat_vec(loose, f["arm%+d" % side]))
        parts += [(TurnedPart(*p, turn=turn, pivot=shoulder, to=carried(shoulder)), lift)
                  for p in monkey.arm(side)]
    return parts


def transposed(m):
    return [[m[j][i] for j in range(3)] for i in range(3)]
