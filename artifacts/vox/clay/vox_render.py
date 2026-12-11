#!/usr/bin/env python3
# vox_render.py — the scene every clay sprite is rendered in with Blender (Cycles): the camera on
# the asset's template canvas, the even light, the clay material and the normal map. mesh_lib.py
# builds the meshes and renders them here. Nothing reads or writes voxel files any more (the
# name stays from when this rendered .vox models).
#
# The sprite comes out on the asset's template canvas, one pixel per skill unit, so it drops
# next to (or in place of) the drawn asset: 1024 x 1194 for a 1x1x2 tree, foot at (512, 938).
# A model fills the volume of its footprint: 128 voxels per tile along x and y, 85 per block of
# height, the anchor tile's foot at the origin.
#
# Camera: orthographic, turned 45° and raised 30°, which is the 2:1 projection of the tiles.
# The game's blocks are 341 units high on a 512 tile, flatter than that camera shows a cube,
# so the model is squeezed to √(2/3) of its height before rendering; with that the render
# lands on the template to the pixel.
# The sprite is rendered *unlit*: no sun, only an even white sky, so what is left is the palette
# colour with the ambient occlusion between the pieces (the albedo). Beside it comes
# `<sprite>.normal.png`, the same view with each pixel's surface normal in the colour,
# `rgb = normal * 0.5 + 0.5` in the scene's axes (x right-down on screen, −y left-down, z up,
# after the height squeeze) and the sprite's own alpha. The game lights the sprite from those
# two, per phase, so the shade of a face follows the sun and the fires (src/rendering/scene_material.rs).
import math
import os

import bpy
from mathutils import Vector


TILE, BLOCK = 128, 85                 # voxels per tile edge and per block of height
UNITS = 4                             # skill units (= template pixels) per voxel
Z_SQUEEZE = math.sqrt(2 / 3)          # see the header

# The clay finish.
CLAY_SKIN = 0.8                       # voxels: fineness of the skin a melted mass is rebuilt as
CLAY_SMOOTH = 8                       # smoothing passes: melts its edges round (mesh_lib.melt)
CLAY_WOBBLE = 0.7                     # voxels: how far the hand-pressed unevenness pushes the surface
CLAY_WOBBLE_SIZE = 22                 # voxels: size of those dents and bulges
CLAY_ROUGHNESS = 0.62                 # matte, with a soft sheen where the sun grazes an edge
CLAY_SHEEN = 0.22                     # strength of that sheen
CLAY_SUBSURFACE = 0.12                # how much light soaks in and softens the shade lines
CLAY_GRAIN = 0.12                     # strength of the fine surface grain


def linear(c):
    c /= 255
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4




def clay_surface(mat, shader, rgba):
    """Soft clay: a little light soaking in and a fine grain in the surface."""
    tree = mat.node_tree
    for name in ("Subsurface Weight", "Subsurface"):
        if name in shader.inputs:
            shader.inputs[name].default_value = CLAY_SUBSURFACE
    if "Subsurface Radius" in shader.inputs:
        shader.inputs["Subsurface Radius"].default_value = (3, 3, 3)       # voxels
    if "Subsurface Color" in shader.inputs:
        shader.inputs["Subsurface Color"].default_value = rgba
    coords = tree.nodes.new("ShaderNodeTexCoord")
    noise = tree.nodes.new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 0.45
    noise.inputs["Detail"].default_value = 5
    bump = tree.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = CLAY_GRAIN
    bump.inputs["Distance"].default_value = 1
    tree.links.new(coords.outputs["Object"], noise.inputs["Vector"])
    tree.links.new(noise.outputs["Fac"], bump.inputs["Height"])
    tree.links.new(bump.outputs["Normal"], shader.inputs["Normal"])


def canvas(nx, ny, nz):
    """Template canvas of a footprint in pixels, and the ground point (model axes, voxels) at its centre."""
    width, height = 512 * (nx + ny), 256 * (nx + ny) + 341 * nz
    diff, total = 256 * (nx - ny), 256 * (nx + ny) - 341 * nz - 512        # x − y and x + y, in units
    x, y = (total + diff) / 2 / UNITS, (total - diff) / 2 / UNITS
    return width, height, Vector((x, -y, 0))


# The height (voxels, the scene's unit) the front view of an icon looks at: icons are built up to 56 voxels tall.
FRONT_MIDDLE = 56 / 2


def setup_scene(nx, ny, nz, samples, lit=False):
    """The camera, canvas and even sky of a footprint's sprite (`lit` is no longer offered)."""
    assert not lit, "the baked sun is gone: sprites are unlit, lit in the game from their normal maps"
    scene = bpy.context.scene
    width, height, centre = canvas(nx, ny, nz)
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = True
    scene.cycles.max_bounces = 3
    scene.render.resolution_x, scene.render.resolution_y = width, height
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.view_settings.view_transform = "Standard"              # palette colours stay what they are
    scene.view_settings.look = "None"

    toward = Vector((math.cos(math.radians(30)) * math.sqrt(.5),
                     -math.cos(math.radians(30)) * math.sqrt(.5), math.sin(math.radians(30))))
    view = os.environ.get("VOX_VIEW")
    if view == "front":
        # The icons of the HUD are seen straight on, not from the tiles' camera: level, looking down -x
        # (the lit face, +x, towards us) at the middle of the shapes' height.
        toward = Vector((1, 0, 0))
        centre = Vector((0, 0, FRONT_MIDDLE))
    cam = bpy.data.cameras.new("camera")
    cam.type = "ORTHO"
    cam.ortho_scale = max(width, height) * math.sqrt(.5) / UNITS  # a template pixel is √½ / 4 voxels across
    cam.clip_start, cam.clip_end = 1, 5000
    eye = bpy.data.objects.new("camera", cam)
    eye.location = centre + toward * 1500
    eye.rotation_euler = (-toward).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(eye)
    scene.camera = eye

    world = bpy.data.worlds.new("sky")
    world.use_nodes = True
    back = world.node_tree.nodes["Background"]
    back.inputs["Color"].default_value = (1, 1, 1, 1)
    back.inputs["Strength"].default_value = 1.0          # unlit: a face in the open is its colour
    scene.world = world


def show_normals(model, samples=8):
    """Turns the scene's model into its normal map: every surface shows its normal as a colour,
    nothing lights it, the view transform is Raw and nothing is denoised, so the pixels stay
    exactly `normal * 0.5 + 0.5`. Whatever is rendered next (any pose, any turn) is a map."""
    scene = bpy.context.scene
    for slot, mat in enumerate(model.data.materials):
        if mat is None:                      # an empty slot would render black: give it a material
            mat = bpy.data.materials.new("normals")
            mat.use_nodes = True
            model.data.materials[slot] = mat
        tree = mat.node_tree
        tree.nodes.clear()
        geometry = tree.nodes.new("ShaderNodeNewGeometry")
        scale = tree.nodes.new("ShaderNodeVectorMath")
        scale.operation = "MULTIPLY_ADD"
        for socket in (1, 2):
            scale.inputs[socket].default_value = (0.5, 0.5, 0.5)
        emit = tree.nodes.new("ShaderNodeEmission")
        out = tree.nodes.new("ShaderNodeOutputMaterial")
        tree.links.new(geometry.outputs["Normal"], scale.inputs[0])
        tree.links.new(scale.outputs["Vector"], emit.inputs["Color"])
        tree.links.new(emit.outputs["Emission"], out.inputs["Surface"])
    scene.world.node_tree.nodes["Background"].inputs["Strength"].default_value = 0
    for light in [o for o in scene.objects if o.type == "LIGHT"]:
        bpy.data.objects.remove(light)
    scene.view_settings.view_transform = "Raw"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = False



def normal_path(sprite):
    """Where the normal map of `sprite` goes: `tree/block/sprite.png` → `tree/block/normal.png` (an
    asset's folder holds both), any other `block.png` → `block.normal.png`."""
    if os.path.basename(sprite) == "sprite.png":
        return os.path.join(os.path.dirname(sprite), "normal.png")
    return sprite[: -len(".png")] + ".normal.png"


