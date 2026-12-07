# vox_lib.py — the shape math of the kit: where a point lies against a shape (its signed
# distance) and the box a shape fills. The shadow volumes (vox_shadow.py), the footprint checks
# and the icons measure the kit's shapes with it; nothing is turned into voxels any more.
#
# A shape is a dict: c (centre), h (half-sizes), r (corner radius), color ('#rrggbb'), and
# optionally kind, rot and shear (see mesh_lib.py). Lengths are in skill units.
# Standard library only.
import math


# ---------------------------------------------------------------- shapes

def _local(box, p):
    """p relative to the box centre, in the box's own axes (its `rot` columns, if it is turned)."""
    d = [p[a] - box["c"][a] for a in range(3)]
    rot = box.get("rot")
    if not rot:
        return d
    return [sum(rot[a][j] * d[a] for a in range(3)) for j in range(3)]


def _world(box, n):
    rot = box.get("rot")
    if not rot:
        return tuple(n)
    return tuple(sum(rot[a][j] * n[j] for j in range(3)) for a in range(3))


def _sdf(box, p):
    """(distance to the surface, outward normal) at world point p. A shape is a rounded box by
    default; `kind` "ell" makes it an ellipsoid with half-axes h and "cyl" a cylinder along its own
    x (half-length h[0], radius h[1]) with edges rounded by r. `rot` (3 x 3, its columns the shape's
    own axes in the world) turns or tilts any of them."""
    q0 = _local(box, p)
    h, r, kind = box["h"], box["r"], box.get("kind")
    if kind == "ell":
        k = [q0[a] / h[a] for a in range(3)]
        m = math.sqrt(sum(v * v for v in k)) or 1e-9
        g = [q0[a] / (h[a] * h[a]) for a in range(3)]
        gm = math.sqrt(sum(v * v for v in g)) or 1e-9
        return (m - 1) * min(h), _world(box, [v / gm for v in g])
    if kind == "cyl":
        radial = math.hypot(q0[1], q0[2])
        dx, dr = abs(q0[0]) - (h[0] - r), radial - (h[1] - r)
        out = math.hypot(max(dx, 0.0), max(dr, 0.0))
        d = min(max(dx, dr), 0.0) + out - r
        if dx > dr:
            n = [math.copysign(1.0, q0[0]), 0.0, 0.0]
        else:
            n = [0.0, q0[1] / (radial or 1e-9), q0[2] / (radial or 1e-9)]
        return d, _world(box, n)
    q = [abs(q0[a]) - (h[a] - r) for a in range(3)]
    out = [max(v, 0.0) for v in q]
    m = math.sqrt(sum(v * v for v in out))
    if m > 0:
        n = [math.copysign(out[a] / m, q0[a]) for a in range(3)]
        return m - r, _world(box, n)
    a = max(range(3), key=lambda i: q[i])       # inside the core: nearest face decides
    n = [math.copysign(1.0, q0[i]) if i == a else 0.0 for i in range(3)]
    return q[a] - r, _world(box, n)


def _extent(box):
    """Half-size of the shape's world-aligned bounding box."""
    rot = box.get("rot")
    if not rot:
        return box["h"]
    return [sum(abs(rot[a][j]) * box["h"][j] for j in range(3)) for a in range(3)]
