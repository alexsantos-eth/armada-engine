# player_walk.py — the monkey's parts for the walk, and the helpers every pose module shares.
#
# `pose(phase, walking)` gives monkey.py's parts at `phase` (0-1) of a two-step walk cycle, or
# standing; the sheet has the standing pose in column 0 and FRAMES poses of the cycle after it.
# `facing_yaw(index)` is the turn of facing `index` of the sixteen points of the compass,
# counter-clockwise on screen from east. A `Part` is a rounded box of the figure with an optional
# swing about a pivot. player_model.py draws the sheets from these poses.
import math
import monkey

FRAMES = 8              # walk poses per cycle (after the standing one)
LEG_SWING = 32          # degrees the legs swing forward and back at the end of a step
ARM_SWING = 40          # degrees the arms swing, opposite to the legs
BOB = 10                # units the body rises at the passing pose
FOOT_LIFT = 14          # units a leg lifts while it swings forward (seen from the front and back)
SQUASH = 4              # units the body flattens as a foot lands
TAIL_SWAY = 30          # units the tail's tip swings to each side over a cycle
# The sixteen points of the compass, counter-clockwise on screen from east.
POINTS = ["east", "east-north-east", "north-east", "north-north-east",
          "north", "north-north-west", "north-west", "west-north-west",
          "west", "west-south-west", "south-west", "south-south-west",
          "south", "south-south-east", "south-east", "east-south-east"]
FACINGS = POINTS


def facing_yaw(index):
    """Yaw (radians, in the figure's x/y) of facing `index`: the index-th of len(FACINGS) equal turns
    counter-clockwise on screen, east first (22.5° apart for sixteen facings)."""
    d = math.radians(360 * index / len(FACINGS))
    right, up = math.cos(d), math.sin(d)
    # screen right = x − y, screen up = −(x + y)
    fx, fy = (right - up) / 2, (-right - up) / 2
    return math.atan2(fy, fx)


def rot_pitch(p, a):
    """Turns `p` about the figure's lateral (y) axis by `a`: positive swings +x (forward) down."""
    x, y, z = p
    c, s = math.cos(a), math.sin(a)
    return (x * c + z * s, y, -x * s + z * c)


def rot_yaw(p, a):
    x, y, z = p
    c, s = math.cos(a), math.sin(a)
    return (x * c - y * s, x * s + y * c, z)


class Part:
    """A clay voxel of the figure, in figure space (+x forward, +y to its side, z up): centre
    (cx, cy, z0 + hz), half sizes, rounding, and an optional swing about a pivot."""

    def __init__(self, cx, cy, z0, hx, hy, hz, color, r, pivot=None, swing=0.0):
        self.c = (cx, cy, z0 + hz)
        self.h = (hx, hy, hz)
        self.color, self.r, self.pivot, self.swing = color, r, pivot, swing
        self.top = z0 + 2 * hz

    def world(self, p, yaw, lift):
        x, y, z = p[0] + self.c[0], p[1] + self.c[1], p[2] + self.c[2]
        if self.pivot is not None and self.swing:
            px, pz = self.pivot
            dx, dy, dz = rot_pitch((x - px, y, z - pz), self.swing)
            x, y, z = dx + px, dy, dz + pz
        x, y, z = rot_yaw((x, y, z), yaw)
        return (x, y, z + lift)

    def normal(self, n, yaw):
        if self.pivot is not None and self.swing:
            n = rot_pitch(n, self.swing)
        return rot_yaw(n, yaw)


def pose(phase, walking):
    """The monkey's parts at `phase` (0–1) of the walk cycle, each with how far it rises."""
    s = math.sin(2 * math.pi * phase) if walking else 0.0
    leg = math.radians(LEG_SWING) * s
    arm = math.radians(ARM_SWING) * s
    lift = BOB * (1 + math.cos(4 * math.pi * phase)) / 2 if walking else 0.0
    squash = SQUASH * (1 - math.cos(4 * math.pi * phase)) / 2 if walking else 0.0
    parts = []
    # legs, side by side across the body, swinging about the hip (opposite to each other); the
    # body rises at the passing pose and squashes as a foot lands, the legs stay on the ground
    for side in (-1, 1):
        # the leg swinging forward (its swing growing) is off the ground
        forward = side * math.cos(2 * math.pi * phase) if walking else 0.0
        raise_by = FOOT_LIFT * max(0.0, forward)
        parts += [(Part(*p, pivot=monkey.HIP, swing=side * leg), raise_by) for p in monkey.leg(side)]
    upper = [Part(*p) for p in monkey.body(squash=squash) + monkey.head(-2 * squash) + monkey.tail(TAIL_SWAY * s)]
    for side in (-1, 1):
        upper += [Part(*p, pivot=monkey.SHOULDER, swing=-side * arm) for p in monkey.arm(side)]
    parts += [(p, lift) for p in upper]
    return parts
