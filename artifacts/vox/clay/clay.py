# clay.py — the look of Armada over the engine's asset tools (engine/tools/iso_assets): the clay
# finish, and the shapes of the kit (vox_prefabs.py) as the shapes those tools build meshes from.
# The meshes, the scene, the render, the shadow volumes and the packing are the engine's; its guide
# is engine/docs/ASSETS.md.
#
#   import clay                                     (first: it puts iso_assets on the path)
#   clay.render(boxes, tiles, "sprite.png")         the sprite, and its normal map beside it
#   clay.shape(box), clay.mesh_of(boxes)            without Blender
#
# A shape of the kit is a dict as vox_prefabs.box / shape make it: centre `c`, half sizes `h` and edge
# radius `r` in skill units (SCALE per voxel), `color`, and optionally `kind` ("ell" or "cyl"), `rot`
# (3 x 3, its columns the shape's own axes), `shear` (3 x 3, applied before `rot`), `body` (the rounded
# solid its outside follows) and `crisp` (flat faces under smooth shading: the ship's bricks).
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "..", "engine", "tools"))
try:
    from iso_assets import mesh as meshes
    from iso_assets.config import RenderConfig
    from iso_assets.finish import Finish, light_of
    from iso_assets.shapes import BOX, CYLINDER, ELLIPSOID, STRAIGHT, Curve, Shape
    from iso_assets.shapes import extent as _extent
    from iso_assets.template import FACINGS
except ModuleNotFoundError as missing:
    if missing.name != "iso_assets":
        raise
    sys.exit("The engine is not here: run `git submodule update --init engine`.")

SCALE = 4                    # skill units per voxel (vox_prefabs.SCALE)
MIN_EDGE = 0.7               # voxels: even a sharp box is pressed clay, its edges a little round
CORNER = 1 - 1 / math.sqrt(3)      # how far a round edge takes the corner of a box in, per voxel of its radius

WOBBLE = 0.35                # voxels: the hand-pressed unevenness of the surface
WOBBLE_SIZE = 22             # voxels: size of those dents and bulges
ROUGHNESS = 0.62             # matte, with a soft sheen where the sun grazes an edge
SHEEN = 0.22                 # strength of that sheen
SUBSURFACE = 0.12            # how much light soaks in and softens the shade lines
GRAIN = 0.12                 # strength of the fine surface grain
GLASS_ROUGHNESS, GLASS_SHEEN = 0.25, 0.5       # the ship's canopy: glossy


class Clay(Finish):
    """Soft clay pressed by hand: a little light soaking in, a fine grain and an uneven surface."""

    roughness, specular = ROUGHNESS, SHEEN
    facet = math.inf                         # every round shape has the same few sides, whatever its size

    def surface(self, material, shader, color):
        import vox_prefabs
        if color.lower() == vox_prefabs.GLASS.lower():
            shader.inputs["Roughness"].default_value = GLASS_ROUGHNESS
            shader.inputs["Specular IOR Level"].default_value = GLASS_SHEEN
        tree = material.node_tree
        shader.inputs["Subsurface Weight"].default_value = SUBSURFACE
        shader.inputs["Subsurface Radius"].default_value = (3, 3, 3)       # voxels
        if "Subsurface Color" in shader.inputs:
            shader.inputs["Subsurface Color"].default_value = light_of(color)
        coords = tree.nodes.new("ShaderNodeTexCoord")
        noise = tree.nodes.new("ShaderNodeTexNoise")
        noise.inputs["Scale"].default_value = 0.45
        noise.inputs["Detail"].default_value = 5
        bump = tree.nodes.new("ShaderNodeBump")
        bump.inputs["Strength"].default_value = GRAIN
        bump.inputs["Distance"].default_value = 1
        tree.links.new(coords.outputs["Object"], noise.inputs["Vector"])
        tree.links.new(noise.outputs["Fac"], bump.inputs["Height"])
        tree.links.new(bump.outputs["Normal"], shader.inputs["Normal"])

    def form(self, obj):
        import bpy
        clouds = bpy.data.textures.new(obj.name + "_wobble", "CLOUDS")
        clouds.noise_scale = WOBBLE_SIZE
        wobble = obj.modifiers.new("wobble", "DISPLACE")
        wobble.texture, wobble.texture_coords = clouds, "GLOBAL"
        wobble.strength, wobble.mid_level = WOBBLE, 0.5


def finish():
    """The clay finish, with the palette's glowing colours (vox_prefabs.GLOWING)."""
    import vox_prefabs
    return Clay(glow=dict(vox_prefabs.GLOWING))


# ------------------------------------------------------------------ the kit's shapes

def _voxels(values):
    return tuple(v / SCALE for v in values)


def shape(b, least=MIN_EDGE):
    """A shape of the kit as the engine's. `least` is the smallest radius of its edges, in voxels: clay
    has none sharper than MIN_EDGE, and where a model is solid is measured with 0."""
    body, curve, flat = b.get("body"), None, 0
    if body:
        curve = Curve(_voxels(body["c"]), _voxels(body["h"]), tuple(body["ex"]), body["ey"], body["ez"],
                      tuple(body.get("plane") or (0, 1, 2)), bool(body.get("keep")))
    if b.get("crisp"):
        flat = (20 if curve and body.get("plane") else 6) if curve else 1
    return Shape(_voxels(b["c"]), _voxels(b["h"]), b["color"], {"ell": ELLIPSOID, "cyl": CYLINDER}.get(b.get("kind"), BOX),
                 max(b.get("r", 0) / SCALE, least), b.get("rot") or STRAIGHT, b.get("shear"), curve, flat)


def _hard(b):
    """A box with eight corners, each where the round edge of the kit's box has its own."""
    r = b.get("r", 0) / SCALE
    half = tuple(h - max(min(r, *_voxels(b["h"])) - meshes.SHARP, 0) * CORNER for h in _voxels(b["h"]))
    return Shape(_voxels(b["c"]), half, b["color"], turn=b.get("rot") or STRAIGHT, shear=b.get("shear"))


def extent(b):
    """Half-size of the box, along the axes of the model, that holds a shape, in skill units."""
    return [float(side) * SCALE for side in _extent(shape(b, 0))]


def mesh_of(boxes):
    """One mesh with every shape."""
    return meshes.mesh_of([shape(b) for b in boxes], Clay.facet)


def solid(boxes, planes=(), sharp=False, own=None):
    """The mesh of the shapes, each cut by `planes` and by those `own(box)` gives it. `sharp` makes plain
    hard boxes: the mass of a terrain block, melted afterwards or left bare."""
    mesh = meshes.Mesh()
    for b in boxes:
        cuts = list(planes) + list(own(b) if own else ())
        mesh.extend(meshes.solid([_hard(b) if sharp else shape(b)], cuts, facet=Clay.facet))
    return mesh


# ------------------------------------------------------------------ Blender

def paint(obj, boxes=(), extra=None, only=None):
    """`iso_assets.blender.paint` with shapes of the kit and the clay's materials."""
    from iso_assets import blender
    solids = [shape(dict(b, r=min(b.get("r", 0), *b["h"])), 0) for b in boxes]
    blender.paint(obj, solids, finish(), extra, only)


def render(boxes, tiles, sprite, samples=32, below=False, front=False):
    """The sprite of a model and its normal map. `below` is what the water shows of it, and `front` the
    level view of the HUD's icons."""
    from iso_assets import blender
    blender.render([shape(b) for b in boxes], tiles, sprite, finish(), RenderConfig(samples=samples, front=front), below)


def render_sheet(poses, cell, target, samples, facings=FACINGS):
    """The sheet of someone who moves, each pose a list of shapes that looks along x: a row per facing and a
    column per pose, with its normal map. `cell` is the part of the canvas of one tile that is kept."""
    from iso_assets import blender
    poses = [[shape(b) for b in boxes] for boxes in poses]
    blender.render_sheet(poses, cell, target, facings, finish(), RenderConfig(samples=samples))
