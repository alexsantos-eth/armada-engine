# player_flip.py — the poses of the front flip sheet: FRAMES columns of one whole somersault
# forward, the figure turning a full 360° about its own middle. Column 0 is the take-off, upright;
# the ones after it carry the body over head first, in equal steps of the turn. The flip is posed
# and not rotated on screen because a screen turn is a cartwheel sideways, the same for every
# facing, while this pitches the figure about its own lateral axis before the yaw of the facing, so
# someone walking towards the camera goes over towards the camera.
#
# The monkey tucks for the turn: the legs come up in front, the arms close in, and it opens out
# again for the landing. The engine lifts the feet (the jump's height in the simulation), so the
# cell only holds the turn.
import math
import monkey
from player_climb import HIP, SHOULDER, ClimbPart, ease

FRAMES = 12                 # columns of one whole turn, 30° of the somersault apart
CENTRE = (0, 120)           # what the figure turns about: its own middle (x forward, z up)
TUCK_SHARE = 0.22           # share of the turn spent closing into the tuck, and opening out of it
LEG_TUCK = -98              # degrees the legs come up in front at the tightest of the tuck
ARM_TUCK = -62              # degrees the arms close in
TAIL_TUCK = -26             # units the tail's tip swings while the body is closed
SQUASH_TUCK = 6             # units the body flattens in the tuck


def tuck_at(share):
    """How closed the tuck is (0 to 1) `share` of the way through the turn: closing at the start,
    held through the middle, opening again for the landing."""
    return ease(min(1.0, share / TUCK_SHARE, (1.0 - share) / TUCK_SHARE))


def pose(index):
    """The figure's parts in flip pose `index`: every part turned about CENTRE by its share of the
    somersault, the limbs tucked in first."""
    share = index / FRAMES
    turn = (*CENTRE, 2 * math.pi * share)
    closed = tuck_at(share)
    leg = math.radians(LEG_TUCK) * closed
    arm = math.radians(ARM_TUCK) * closed
    parts = []
    for side in (-1, 1):
        parts += [(ClimbPart(*p, turns=((*HIP, leg), turn)), 0.0) for p in monkey.leg(side)]
    upper = monkey.body(squash=SQUASH_TUCK * closed) + monkey.head(-2 * SQUASH_TUCK * closed)
    upper += monkey.tail(TAIL_TUCK * closed)
    parts += [(ClimbPart(*p, turns=(turn,)), 0.0) for p in upper]
    for side in (-1, 1):
        parts += [(ClimbPart(*p, turns=((*SHOULDER, arm), turn)), 0.0) for p in monkey.arm(side)]
    return parts
