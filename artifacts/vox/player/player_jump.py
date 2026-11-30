# player_jump.py — the poses of the jump sheet, one column per part of a jump, in the order of POSES:
# taking off (crouched, arms back), rising (stretched, arms up), at the apex (legs tucked forward,
# arms up and out), falling (arms up, legs reaching down) and landing (crouched, arms forward).
# The engine lifts the feet (the jump's height in the simulation), so every pose keeps its feet
# where the walk sheet's are; a crouch lowers the body onto the legs and squashes it, a stretch
# makes it taller, and the tail swings.
import math
import monkey
from player_climb import HIP, SHOULDER, ClimbPart

# Poses of a jump, in order (degrees; a negative swing takes a limb forward, a positive lean takes
# the body forward; `drop` lowers the body onto the legs and `squash` flattens it, a negative one
# stretching it, in the figure's units; `tail` swings the tail's tip):
# (name, lean, left arm, right arm, left leg, right leg, drop, squash, tail).
POSES = [
    ("takeoff", 12, 44, 38, 18, 10, 9, 8, -12),        # crouched, pushing off, arms swung back
    ("rise", -2, -160, -150, 18, 28, -3, -5, 12),      # stretched up, arms reaching, legs trailing
    ("apex", 4, -130, -120, -28, -18, 0, 0, 26),       # legs tucked forward, arms up and out
    ("fall", -4, -165, -155, -8, 14, 0, -3, -18),      # arms up for balance, legs reaching down
    ("landing", 10, -30, -36, -14, 8, 11, 10, 6),      # crouched on landing, arms forward
]
FRAMES = len(POSES)


def pose(index):
    """The figure's parts in jump pose `index`, each with how far it rises (the body drops in a crouch)."""
    _, lean, arm_l, arm_r, leg_l, leg_r, drop, squash, sway = POSES[index]
    body = (*HIP, math.radians(lean))

    def turned(*args, swing=None):
        turns = ((*swing[0], math.radians(swing[1])), body) if swing else (body,)
        return (ClimbPart(*args, turns=turns), -drop)

    parts = []
    for side, leg in ((-1, leg_l), (1, leg_r)):
        parts += [(ClimbPart(*p, turns=((*HIP, math.radians(leg)),)), 0.0) for p in monkey.leg(side)]
    parts += [turned(*p) for p in monkey.body(squash=squash) + monkey.head(-2 * squash) + monkey.tail(sway)]
    for side, arm in ((-1, arm_l), (1, arm_r)):
        parts += [turned(*p, swing=(SHOULDER, arm)) for p in monkey.arm(side)]
    return parts
