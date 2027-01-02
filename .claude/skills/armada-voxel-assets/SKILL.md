---
name: "armada-voxel-assets"
description: "Use it to create or change Armada Engine assets by the clay route: sprites are built in code with the kit's pieces (prefabs) and rendered as clay meshes in Blender over the tile's canvas (without .vox). It is the official source of the asset rules (it replaced the SVG/fal.ai flow). It also serves to add new pieces to the kit."
---

# Armada's clay assets: a kit of pieces and meshes in Blender

**Since 0.88.0 no `.vox` exists** (neither a reader nor a writer; the test `no_voxel_model_is_left_anywhere`
watches it). The pieces are shapes (rounded boxes, ellipsoids, cylinders, turned or sheared) that
the engine's tools (`engine/tools/iso_assets`) turn into meshes with the clay finish of `clay.py`. "Voxel" is left only as a unit of measure (4 template units).

An entity is not drawn: **it is built with reusable pieces** (a leaf block, a
stretch of trunk, a fruit) and the assembled model is rendered to a sprite. All the entities
share the same pieces, the same palette and the same light, which is why they look like the same
family. No image model is called and it costs nothing.

This is the only asset flow in the repo.
All the entities (nature, runestones, houses and buildings) are migrated and live in `lib/assets/`, together with the terrain and the two fixed sprites —the cloud pattern and the white texel— (see `lib/docs/ASSET-PIPELINE.md`).

**Where each thing lives:** `lib/assets/` is the source of every asset (sprites, normals, `parts.json`,
`data.json`, sheets, icons, prefabs, typeface). `lib/data/` are the game's catalogs written by hand
(`entities`, `biomes`, `items`, `economy`, `settlements`, `wfc`). `lib/content/` only holds packages and
regenerable outputs (atlas, manifest, `entity-parts.json`, shadows, `ui/`, `sounds/`, `fonts/`): it is never
edited by hand, it is generated again.

```
artifacts/vox/clay/vox_prefabs.py   the kit's pieces              → lib/assets/prefabs/*.glb
artifacts/vox/clay/vox_models.py    assembled nature              → lib/assets/<type>/<name>/{sprite,normal}.png + parts.json
artifacts/vox/clay/vox_buildings.py stones, houses and buildings  → the same
artifacts/vox/clay/vox_icons.py     bare icons of items and tools → lib/assets/item/<id>/bare.png
artifacts/vox/clay/vox_stairs.py    the four stairs (terrain)     → lib/assets/stairs/block_*/
artifacts/vox/clay/terrain_clay.py  grass, earth, sand, snow, ice and roads (terrain)
artifacts/vox/clay/mesh_render.py   Blender: shapes → PNG sprite  → lib/assets/<dir>/<asset>/sprite.png
artifacts/vox/clay/vox_shadow.py    shadow volumes of the shapes  → lib/content/volumes/shadow-volumes.bin
artifacts/vox/space/space_mesh.py   3D models of /space           → lib/content/space/*.mesh
lib/scripts/build-atlas.sh sprite → atlas and manifest   (and rebuild the game)
```

The core they share is the engine's package `engine/tools/iso_assets` (shapes → meshes → scene, render, shadow
volumes and atlas; guide in `engine/docs/ASSETS.md`), so the submodule has to be there
(`git submodule update --init engine`). `artifacts/vox/clay/clay.py` keeps what is only Armada's: the clay finish and
the kit's shapes as the engine's. A change in the look goes in `clay.py`; one in the tools goes in the engine's repo. Blender (or `pip install bpy`) is needed to render.

## 1. The measures that do not change

| Rule | Value |
| --- | --- |
| Scale | 1 voxel = 4 template units (4 px of the canvas) |
| Tile | 128 × 128 voxels |
| Height of a block | 85 voxels (2 blocks: 170; 3 blocks: 255) |
| Module | 28 voxels. Three modules are one block of height |
| Joint | each piece leaves 1 voxel of air per side: two neighbours show a joint of 2 |
| Rounding | a radius of 40 to 45 % of the piece's smallest side |
| Pivot of a piece | the centre of its base |

Axes of the model: **x** goes down to the right on screen, **y** goes down to the left, **z**
goes up. The foot of the anchor tile is `(0, 0, 0)`. The `+x` face is the lit one (bottom
right) and the `+y` face the one left in shadow (bottom left).

**A model takes the whole volume of its footprint**: 128 per tile in x and y, 85 per block
of height (a 1x1x2 tree is 128 × 128 × 170). This way the model says where the entity is planted
inside its tile, and the render lands on the canvas without more data.

## 2. Style

- **Few pieces, big and readable.** The detail comes from the silhouette and from where each
  piece goes, not from the amount. A tree has 15 to 35 pieces.
- **The joints show.** Each piece reads as a separate chunk of clay. The leaves always go
  on the module's grid (centres at multiples of 28, or at ±14 in a 2x2); two blocks are never
  melted into one.
- **Layers that close in.** Crowns are built in layers with the patterns of
  `vox_models.py`: `RING` (3x3 without the front block), `FULL` (3x3), `PLUS` (a cross) and
  `QUAD` (2x2). From bottom to top each layer is equal to or smaller than the previous one, and on top goes a
  block or a tip (`leaf_cap`).
- **The front of the lowest layer stays empty** (`RING`, or `QUAD[:3]`), and the crown is moved
  2 to 6 voxels backwards (negative x and y). Otherwise the front block hides the trunk.
- **A single accent per entity**: fruit, red leaves or mushrooms. It goes **on the face** of a block:
  the centre of the fruit on the plane of the face (`x = centre of the block + 13`, or the same in
  y), at half the block's height. Put further in, it is buried and does not show.
- **No ground of its own.** No entity carries a slab, platform, bed of gravel or base of any
  kind: it stands directly on the terrain of its tile, and its pieces start at z = 0. (Alex's
  rule, 2026-11-16. A stone plinth under a wall is wall, not ground.)
- **No shadow on the ground.** The game draws each entity's shadow; the model carries
  no piece that imitates it.
- **Trees measure two blocks**: they reach z = 164–170. A "small" tree is a tree of
  two blocks with less crown, never a shorter one. Bushes, rocks, stumps and props do not have
  that rule.
- **Two-tile entities**: they are written once in local axes (`u` along, `v`
  across, from the centre of the footprint) and the two orientations are generated from there, as
  `grove(axis)` does. A sprite is never mirrored: the mirror swaps the lit face for the
  one in shadow.

## 3. Palette

A single palette for the whole kit, flat material colours. The model **carries no painted
light**: the render puts it there. A colour variant is another index of the same piece, not a
new piece.

| Material | Colour | Use |
| --- | --- | --- |
| `LEAF` | `#80c034` | leaf of almost every tree and of the bush |
| `LEAF_DARK` | `#4c8f3a` | conifers |
| `LEAF_AUTUMN` | `#f0a830` | autumn birch |
| `ROSETTE` | `#6fb81e` | leaves at ground level, stems, sprouts |
| `WOOD` | `#8a5a30` | trunks and branches |
| `BIRCH` / `BIRCH_MARK` | `#f1ece1` / `#4a4038` | birch bark and its marks |
| `BARK` | `#7a5a3a` | fallen log |
| `CUT` | `#d9b98a` | freshly cut wood (stump, ends of the log) |
| `MOSS` | `#6f8f4a` | moss over rock or wood |
| `RED` / `WHITE` / `YELLOW` / `PINK` | `#d9463a` / `#f4f1e6` / `#f4bd43` / `#f7a8c9` | fruit, petals, flower centre, cherry crown (`blossom`) |
| `CAP` / `STEM` / `DOT` | `#b5473a` / `#eee8d8` / `#fff2dc` | mushroom |
| `OCHRE` / `RUST` | `#d9a441` / `#c9702e` | fallen leaves |
| `ROCK` / `ROCK_DARK` | `#9a9a96` / `#7c7c7a` | stone |
| `STONE_SAND` / `STONE_CLAY` | `#d8c9a3` / `#c8694a` | light stone and red stone |
| `GRAVEL` / `DIRT` | `#b8ae9c` / `#a8794f` | unused since entities carry no ground |
| `RUNE_BLUE` / `RUNE_CYAN` / `RUNE_DARK` | `#3f8fd9` / `#49c8c0` / `#8a3a2a` | runes (the red ones use `RED`) |
| `PLANK` / `TIMBER` / `PLASTER` | `#a8713d` / `#5e3d24` / `#eadfc4` | plank, dark wood, plaster |
| `DOOR` | `#b98345` | door leaf |
| `THATCH` / `TURF` / `TILE` | `#e3c56a` / `#69a83c` / `#d9703a` | thatch, turf, roof tile |
| `SHINGLE` / `SHINGLE_DARK` | `#9a5b2e` / `#8a3f2c` | light and dark shingle |
| `GLOW` / `IRON` / `FIRE` / `BREW` | `#ffd66b` / `#4a4a52` / `#f7802a` / `#5fd03a` | lit window, iron, fire, cauldron |
| `STEP` / `STEP_DEEP` / `TREAD` | `#a79e8d` / `#8f8777` / `#c6bfae` | mass, foundation and tread of the stairs |
| `PEAT` / `BOG` / `REED` / `CATTAIL` / `WELL_WATER` | `#5b4532` / `#4f6b5c` / `#b3a85a` / `#73472a` / `#2f5470` | peat, puddle water, reed, cattail, well water |
| `BONE` / `ASH` / `SOOT` / `RUSTED` | `#e6dab8` / `#9b968e` / `#3b3632` / `#9c5a36` | bone, ash, soot and dark mouth, rusty iron |
| `THISTLE` / `THISTLE_HEAD` / `AMBER` / `STEEL` | `#8c6b45` / `#9a7096` / `#eda23a` / `#b9bec6` | dry thistle and its flower, amber, steel and iron vein |
| `SOIL_DEEP` / `SOIL_WET` / `CRACK` / `DEADWOOD` | `#8f8a3e` / `#7a7536` / `#55512a` / `#8e8576` | looks of the earth (deep, damp; `CRACK` unused) and dead wood |

A new material is added as a constant in `vox_prefabs.py` **and to the `PALETTE` list**
(when it is missing, the script stops), **always at the end**: the indices `parts.json` and the volumes already keep do not move. Choose medium, saturated tones: the render darkens them on
the faces in shadow by itself. At most 255 colours.

## 4. The kits

Sizes in voxels, width × depth × height. The variants are the piece's suffix
(`leaf_block_dark`) and the `variant` argument when building.

### Kit 1: nature

| Piece | Size | Variants | Use |
| --- | --- | --- | --- |
| `leaf_block` | 26 × 26 × 26 | green, dark, autumn, blossom | the crown block; one cell of the module |
| `leaf_block_small` | 20 × 20 × 20 | green, dark, autumn, blossom | narrower high layers (cell of 22) |
| `leaf_cap` | 32 × 32 × 24 | green, dark, autumn, blossom | wide finish of a crown |
| `leaf_slab` | 36 × 36 × 12 | green, dark, autumn, blossom | flat crown (cell of 38, layers every 13) |
| `leaf_tuft` | 20 × 20 × 11 | green, dark, autumn, blossom | low clump, branch pad (cell of 21) |
| `trunk` | 14 × 14 × 28 | brown, birch | trunk; stacks every 28 |
| `trunk_thin` | 9 × 9 × 28 | brown, birch, timber | vertical branch, sapling; in `timber`, a post |
| `branch` | 26 × 8 × 8 | brown, birch | horizontal arm (along x; `turn=True` for y) |
| `stump` | 16 × 16 × 14 | — | stump with a light cut |
| `log` | 30 × 12 × 13 | — | fallen log with moss |
| `firewood` | 30 × 12 × 12 | — | cut log, without moss (campfire) |
| `fruit` | 7 × 7 × 7 | — | the red accent |
| `flower_big` | 17 × 17 × 11 | white, red, yellow, pink | flower over its rosette |
| `wildflower` | 11 × 11 × 16 | red, white | stemmed flower |
| `mushroom` | 10 × 9 × 11 | — | mushroom |
| `sprout` | 14 × 14 × 13 | — | three blades |
| `fallen_leaf` | 15 × 11 × 2 | ochre, rust | leaf on the ground |
| `pebble_s` / `_m` / `_l` | up to 12 × 10 × 6 | — | pebbles |
| `rock_s` | 14 × 12 × 8 | — | loose stone |
| `rock_l` | 30 × 26 × 19 | — | rock with a slab of moss |

### Kit 2: stone

| Piece | Size | Variants | Use |
| --- | --- | --- | --- |
| `stone_block` | 26 × 26 × 26 | grey, dark, sand, clay | ashlar: one cell of the module (walls, tower, steps of a shrine) |
| `stone_half` | 26 × 26 × 12 | grey, dark, sand, clay | plinth, step, low wall |
| `stone_small` | 14 × 14 × 14 | grey, dark, sand, clay | chimney course, plinth, brazier |
| `standing_stone` | 22 × 16 × 54 | grey, sand | runestone |
| `standing_stone_tall` | 24 × 17 × 78 | grey, sand | the tall one: almost the whole block (85) |
| `standing_stone_small` | 16 × 13 × 30 | grey, sand | the short one, or the foot of a broken one |
| `stone_lying` | 54 × 20 × 10 | grey, sand | fallen stone (along x) |
| `moss_patch` | 10 × 8 × 3 | — | loose moss over stone, roof tile or ground |
| `rune` | 2 × 9 × 12 | blue, cyan, red, dark | glyph pressed into a `+x` face (`turn=True` for `+y`) |
| `rune_flat` | 12 × 9 × 2 | blue, cyan, red, dark | the same glyph lying on a top face |

### Kit 3: construction

| Piece | Size | Variants | Use |
| --- | --- | --- | --- |
| `wall_block` | 26 × 26 × 26 | plank, timber, plaster | one cell of wall |
| `wall_half` | 26 × 26 × 12 | plank, timber, plaster | gable filling, counter, tower gallery, railing |
| `roof_block` | 26 × 26 × 12 | thatch, turf, tile, shingle, dark, red, white | one course of roof; `red`/`white` are canvas |
| `ridge` | 26 × 8 × 6 | timber, plank | ridge beam |
| `trunk_thin` (`timber`) | 9 × 9 × 28 | — | post and corner of a timber frame (kit 1's piece in another colour) |
| `door` | 5 × 20 × 32 | — | door with a frame, on a face |
| `window` | 5 × 16 × 16 | lit, dark | window with a frame: lit or an arrow slit |
| `shield` | 5 × 15 × 15 | red, white | round shield |
| `dragon` | 16 × 6 × 20 | timber, plank | carved head that finishes the ridge (looks at `+x`) |
| `banner` | 3 × 12 × 18 | — | banner |
| `barrel` / `crate` / `loaf` | up to 13 × 13 × 15 | — | props for a door and a market |
| `anvil` / `fire` / `cauldron` | up to 14 × 14 × 12 | — | smithy, brazier, healer |
| `boat` | 45 × 14 × 14 | — | beached boat |

### Pieces of the open field

| Piece | Size | Variants | Use |
| --- | --- | --- | --- |
| `toadstool` | 27 × 25 × 27 | red, tan | big spotted mushroom |
| `grass_tuft` | ~34 × 34 × 34 | green, light, dry | fan-shaped clump of tall grass |
| `reed` / `puddle` | 5 × 5 × 36 / 52 × 40 × 4 | — | reed with a cattail; peat puddle (a flat piece, not ground) |
| `log_long` / `root_plate` | 150 × 20 × 19 / 10 × 46 × 50 | — | two-tile fallen log and its torn-out root |
| `turf_block` | 26 × 26 × 26 | turf, moss | cell of a grass mound |
| `wheel` / `wheel_flat` | 32 × 7 × 32 | — | cart wheel standing (facing `+y`) or lying |
| `spear` / `shovel` | up to 11 × 11 × 80 | — | planted spear; shovel |
| `chest` / `coin` / `clod` | 34 × 25 × 25 / 5 / 14 × 12 × 7 | clod: earth, dark | chest, coin, clod |
| `totem` | 22 × 22 × 28 | timber, wood, plank | carved stretch of a totem (facing `+x`), stacks every 28 |
| `bucket` / `sack` / `well_water` | — | — | bucket, sack, well water |

A box has its radius limited by its thinnest side, so **nothing round comes out of a single
box**: `disc(d, t, color, plane)` in `vox_prefabs.py` builds a disc in rows (wheels, root).
The field entities (`lib/assets/field/`) only grow on grass outside villages: families
`meadow`, `barrow`, `ruins` and `cart` of `wfc.json`, with a weight in `settlements.json` →
`wilderness.weights`. The tall grass carries `drawUnderPlayer` and
collision 0; the others (mushrooms and puddle included), a collision of 0.2 to 0.6.

### Pieces of the earth ground

| Piece | Size | Variants | Use |
| --- | --- | --- | --- |
| `bone` / `rib` / `skull` / `skull_horned` | 24 × 7 × 5 / 3 × 30 × 18 / 12 × 11 × 13 / 22 × 31 × 16 | — | long bone, arched rib (across y), skull and ox skull (they look at `+x`) |
| `helmet` / `sword` / `shield_flat` | 17 × 17 × 11 / 50 × 12 × 4 / 26 × 26 × 5 | helmet: iron, rusted; shield_flat: red, white | helmet (pivot on the rim, nasal 5 below), dropped sword, shield face up |
| `link` / `link_up` | 12 × 8 × 3 / 12 × 3 × 8 | rusted, iron | links lying and on edge; alternated every 9 they form a chain |
| `pickaxe` | 23 × 20 × 51 | — | resting pickaxe, leaning towards `+x` (`spun` for other directions) |
| `thistle` / `thistle_short` | ~23 × 22 × 52 / 38 | — | dry thistle with spiky leaves and three heads |
| `vein` / `ore` | 3 × 20 × 16 / 8 × 7 × 6 | iron, amber | vein pressed into a `+x` face (pivot on the face) and loose nugget |
| `flat_stone` / `flat_stone_small` | 32 × 26 × 8 / 22 × 18 × 8 | grey, dark, sand, clay | slabs of a cairn, they stack every 9 |
| `menhir` | 32 × 22 × 150 | grey, sand | granite menhir of almost two blocks |
| `ash` / `pit` / `mouth` | 22 × 18 × 9 / 50 × 44 × 3 / 6 × 30 × 54 | — | heap of ash, bottom of a pit (a flat piece, not ground), dark mouth of a door |
| trunks and branches in `dead` | — | `dead` (`DEADWOOD` `#8e8576`) | dead wood: dead tree, split stump, dry scrub |

The entities of the earth ground (`lib/assets/barren/`) only grow on the `ground` surface
(`placement.surfaces: ["ground"]`, without `additionalSurfaces`), outside villages: families
`thistle`, `remains`, `outcrop`, `diggings`, `barrow_entrance`, `deadwood` and `debris` of
`wfc.json`, with a weight in `wilderness.weights`. All of them have a collision (0.15 to 0.5) except the
chain and the dry grass, which carry `drawUnderPlayer` and collision 0; the barrow entrance
blocks its two tiles (1.0).

Earth also has its **terrain looks** (`ground/block_dark`, `_stones`,
`_damp`, `_dry`): whole blocks of `terrain_clay.py` (`GROUND_TOPS`) with the edges of the plain one
and something of their own inside (`SOIL_DEEP` patches, sunk slabs,
`BOG` water over `SOIL_WET`, dry clumps). The engine deals them out tile by tile, ~30 % of
the earth (`GROUND_TOPS` in `src/terrain/terrain_view_appearance.rs`).

The face pieces (`door`, `window`, `shield`, `rune`, `banner`) have their pivot **on the
plane of the face**: they are placed with `x` equal to the wall's plane and half stays pressed
inside, the same as the fruit.

### Which kit to use and how they combine

| I want to make… | Kit | Where | Base pieces |
| --- | --- | --- | --- |
| tree, bush, grove | 1 | `vox_models.py` | `trunk` + layers of `leaf_*` + one accent |
| ornament of the grass top | 1 | `grass_clay.py` | `flower_big`, `wildflower`, `sprout`, `mushroom`, `pebble_*` |
| runestone, ruin, menhir | 2 | `vox_buildings.py` | `standing_stone*` + `rune` + `moss_patch` |
| stonework (tower, shrine, plinth) | 2 | `vox_buildings.py` | `stone_block` / `stone_half` with `walls` or `pyramid` |
| house, hall, shed, stall | 3 (+2) | `vox_buildings.py` | `wall_block` + `roof_block` + face pieces + props |
| stairs | 2 | `vox_stairs.py` | straight mass of its own + `stone_small`, `pebble_*`, `moss_patch` |
| ground: grass, earth, sand, roads | — | `terrain_clay.py` | straight mass of its own + round lumps; a periodic pattern that joins (section 9) |

The kits **mix**: they share module (28), joint and palette. A house carries a plinth and
chimney from kit 2, posts (`trunk_thin` in `timber`) and a clump (`leaf_tuft`) from kit 1; a
runestone carries pebbles and rocks from kit 1. What does not mix are the roles: a
leaf piece does not act as a roof, nor a `wall_block` as a rock.

Heights that make the pieces fit together (all in voxels):

| What stacks | Rises per piece | Example |
| --- | --- | --- |
| `wall_block`, `stone_block`, `leaf_block`, `trunk`, `trunk_thin` | 28 | two courses of wall = 56; two posts = 56 |
| `wall_half`, `stone_half`, `roof_block` | 12 | plinth of 12 + two courses = 68 |
| `stone_small` | 14 | chimney of three = 42 |
| one course of `gable` or `pyramid` | 12 up, 14 in | roof over 3 cells: 4 courses = 48, plus the ridge 6 |

With that the height is worked out before building: a house of 3 cells with a plinth = 12 + 56 − 4 + 48 +
6 = 118 of 170. What rests on another piece starts **exactly** at its top height: a
flat roof over two posts goes at z = 56, not "more or less on top" (the market's awning floated
because of that).

`python3 artifacts/vox/clay/vox_prefabs.py` exports each piece as a `.glb` (`lib/assets/prefabs/`), to
look at them in any 3D viewer; `vox_models.py` does not read them, it uses the same definitions directly.
The export is not deterministic: restore with git the `.glb` files of the pieces you did not change.

### Creating a new piece

Do it when an entity needs a shape no piece gives. Check first that it is not
solved with an existing one turned, stacked or in another colour.

1. Add an entry to `PIECES` in `vox_prefabs.py`: `"name": (builder, variants)`.
   The builder receives the colour and returns a list of `box(x, y, z0, width, depth, height,
   color, radius)` in voxels, with the pivot at the centre of the base. The variants are
   `{name: colour}`, or `{"": colour}` when there is only one.
2. **Size**: when the piece goes on the grid, it measures the module minus 2 (26 in a module of 28,
   54 in two). When it is a loose prop, whatever size it asks for, a whole number.
3. **Radius**: 40–45 % of the smallest side. Below 30 % it reads as a cube; above
   48 %, as a cushion. Walls and ashlars go straighter (15–20 %) to read as masonry.
4. Details in another colour (the stump's cut, the birch's marks) are small boxes
   **after** the main one: the last box wins where they overlap.
5. A face piece (door, shield, glyph) has its pivot on the plane of the face and looks at
   `+x`; for `+y` it is turned when placed.
6. Regenerate the kit and look at the piece before using it (section 6).

Keep the kit short: a new piece has to serve more than one entity or be what makes one
recognisable. No ground pieces (slab, platform) are created: entities carry none.

## 5. Building an entity

In `vox_models.py` (nature) or `vox_buildings.py` (what is built), one function per entity
that returns the list of boxes, and an entry in `MODELS`: `"name": (function, (tiles_x,
tiles_y, blocks), "dir/asset.png")`. The path is the PNG the render replaces, under
`lib/assets/`.

Helpers available (positions in voxels):

- `put(piece, x, y, z, variant="", turn=False)` — a piece with its base at z.
- `layer(cells, x, y, z, variant="green", name="leaf_block", cell=28)` — a layer of leaves
  over a pattern (`RING`, `FULL`, `PLUS`, `QUAD`) around (x, y).
- `trunk(x, y, stretches, variant="brown", name="trunk")` — stretches stacked from the ground.
- `fruits([(x, y, z), …])` — the accents.

Recipe of a tree, from bottom to top:

```python
def fruit_tree():
    c = -6                                              # the crown, backwards
    return (trunk(0, 0, 3)                              # 3 stretches: 84 of trunk
            + layer(RING, c, c, 84)                     # 3x3 without the front block
            + layer(PLUS, c, c, 112)                    # a cross
            + layer([(0, 0)], c, c, 140)                # one block on top: it reaches 166
            + fruits([(35, 1, 94), (-11, 35, 101)]))    # on the faces x = c+28+13, y = c+28+13
```

The heights are matched to the module: visible trunk + 28 per layer + the tip = 164 to 170.
When a model leaves the volume of its footprint, the script stops and says by how much.

`python3 artifacts/vox/clay/vox_models.py` writes every model; with names after it, only those.

**How it is built, as JSON.** Each model also writes `parts.json` in its asset's folder: the
kit pieces it was built from (name, colour, the voxel where it is planted and its boxes), which is what
the game uses to make the entity burst into those pieces when harvested. `--parts` writes only
those JSON files, without rendering. The entities with a harvest rule in `items.json` are packed into
`lib/content/json/entity-parts.json` with `python3 artifacts/vox/clay/vox_parts_pack.py`, and
`python3 artifacts/vox/clay/vox_debris.py` renders with Blender the sprite of each different piece (`lib/assets/debris/`); then atlas and rebuild.

### Building a building (`vox_buildings.py`)

Buildings, houses and runestones live in `artifacts/vox/clay/vox_buildings.py`, with its
own `MODELS` and the same use (`python3 artifacts/vox/clay/vox_buildings.py --render smithy`).
A building is written **once with its ridge along x**, around `(0, 0)`:

- `walls(nu, nv, z, courses, variant, name="wall_block", rise=28, skip=())` — the perimeter of
  a rectangle of `nu × nv` cells. `skip` leaves cells open (a gate). The inside is
  hollow: the roof covers it.
- `gable(nu, nv, z, variant, fill=None, ridge="timber")` — a gabled roof: each course
  goes in 14 and up 12, the eaves overhang 14 on all four sides and `fill` closes the gables with
  `wall_half`. It starts 4 below the top of the wall.
- `pyramid(sizes, z, variant, name="roof_block", rise=12)` — square courses; repeating a
  size (`[4, 4, 3, 3, 2, 2, 1]`) gives a steeper cone. With `stone_block` and `rise=28` it is
  a pyramid of ashlars.
- `face_x(piece, plane_x, y, z, variant)` / `face_y(piece, x, plane_y, z, variant)` — a
  face piece; `side(n)` gives the outer plane of `n` cells (`n · 14 − 1`).
- `along(boxes, axis)` — places a two-tile building over its footprint in x or in y.
- `cells(n)` — the centres of `n` cells around 0 (`cells(3)` = −28, 0, 28), to
  spread shields, windows or posts over the grid.
- `stack(piece, x, y, z, count, variant, rise)` — the same piece stacked: posts
  (`rise` 28), a chimney of `stone_small` (`rise` 14).

Rules of the buildings:

- **One tile admits 3 cells of wall** (84) plus the eaves (112 of 128). A two-tile
  footprint, up to 7 long. With 4 cells the eaves stick out and the script stops.
- **Door and accent on the `+x` face** (the lit one), window or shields on the `+y`. What is
  put on `−x` or `−y` is never seen.
- At most **one wall material and one roof material** per building, plus the stone plinth.
- A building takes the volume of its footprint like any model: 1 block for stalls and
  stones, 2 for houses, 3 for the tower and the temple.
- **No ground of its own**: walls, posts and props start at z = 0 over the grass.

Recipes, one per kind (those of `vox_buildings.py`, shortened):

```python
def runestone_pair():            # kit 2: loose stones over the grass, no ground of its own
    return (put("standing_stone_tall", -14, -12, 0, "grey")
            + face_x("rune", -2, -12, 53, "red")            # plane = centre −14 + half the width 12
            + put("standing_stone", 20, 14, 0, "sand") + face_x("rune", 31, 14, 31, "red")
            + put("moss_patch", -4, 6, 0) + put("rock_s", -26, 26, 0))

def cottage_tile():              # kit 3 + 2: a one-tile house, two blocks
    top = 12 + 56                                           # plinth + two courses
    out = walls(3, 3, 0, 1, "grey", name="stone_half") + walls(3, 3, 12, 2, "plaster")
    for x, y in ((41, 41), (41, -41), (-41, 41)):           # visible corners: timber frame
        out += stack("trunk_thin", x, y, 12, 2, "timber", M)
    out += gable(3, 3, top - 4, "tile", fill="plaster")     # the roof bites 4 of the wall
    out += stack("stone_small", -28, -22, top + 20, 3, "grey", 14)      # chimney, behind
    return out + face_x("door", side(3), 0, 12) + face_y("window", -14, side(3), 34, "lit")

def smithy():                    # an open shed: posts instead of walls
    out = [b for x in (-40, 40) for y in (-40, 40) for b in stack("trunk_thin", x, y, 0, 2, "timber", M)]
    out += gable(3, 3, 56, "shingle")                       # rests at the height of the posts
    return out + put("stone_block", 0, -28, 0, "dark") + put("fire", 0, -28, 26) + put("anvil", 16, 14, 0)

def watchtower():                # three blocks: a shaft of ashlars, a gallery and a hut
    deck = 5 * M
    out = walls(2, 2, 0, 5, "grey", name="stone_block") + pyramid([4], deck, "plank", name="wall_half")
    return out + walls(2, 2, deck + 12, 1, "plank") + gable(2, 2, deck + 36, "turf", fill="plank")

def mead_hall(axis):             # two tiles: written along x and `along` places it
    out = walls(7, 3, 0, 1, "grey", name="stone_half") + walls(7, 3, 12, 2, "timber")
    out += gable(7, 3, 64, "shingle", fill="timber", ridge="plank") + face_x("door", side(7), 0, 12)
    for n, x in enumerate(cells(7)[1:-1]):                  # the row of shields, on the +y face
        out += face_y("shield", x, side(3), 34, "red" if n % 2 == 0 else "white")
    return along(out, axis)      # MODELS: "mead_hall_2x1" with "x" and (2, 1, 2); "_1x2" with "y" and (1, 2, 2)
```

What gives each building its character with the same pieces: the **material** (one wall and one
roof), the **shape of the roof** (a low `gable`, a steep `pyramid`, a flat canvas), **a
piece of its own** (dragon, chimney, cauldron, boat, anvil) and the props next to the door.

The colours of `GLOWING` in `vox_prefabs.py` glow in the sprite (the fire of the ship's engine).

## 6. Rendering

```sh
python3 artifacts/vox/clay/vox_models.py --render tree_3 bush        # builds and renders over their assets
python3 artifacts/vox/clay/vox_buildings.py --render smithy          # the same for what is built
python3 artifacts/vox/clay/mesh_render.py shapes.json sprite.png [--below]   # a JSON of shapes
```

Either Blender or the pip module will do (`pip install bpy`). It takes 10 to 60 s per sprite on a CPU
(32 samples with a denoiser; `VOX_SAMPLES=N` changes it).

What the engine's scene and `clay.py` do, and why it is not touched lightly:

- **Camera**: orthographic, turned 45° and raised 30° (the tiles' 2:1), with the model
  **flattened to √(2/3) of its height**: a block of the game measures 341 over a tile of 512,
  lower than that camera shows a cube. With that the render lands on the template's canvas
  to the pixel: 1024 × 1194 for 1x1x2, foot at (512, 938).
- **Light**: by default the sprite comes out **without directional light**: only a uniform white sky,
  that is, the palette's colour with the ambient occlusion between pieces (the albedo). Next to it
  comes `normal.png` in the same folder, the same view with each pixel's normal as its colour
  (`rgb = normal * 0.5 + 0.5`, the model's axes after the flattening) and the sprite's alpha. The game
  lights the sprite from those two, per phase: the engine's scene shader (`iso_engine::scene`) computes
  `AMBIENT + sun * max(n·sun, 0)` with the same sky (`SKY` = 0.375) and a sun that reproduces
  the usual tones at noon (top 1, right face 0.93, left 0.64), and adds the light
  of the campfires. `SKY` holds for the shader too: when it changes, set `ShadingConfig::ambient` in
  the `SceneConfig` of `Game::new` (a test checks the tones).
- **Colour**: the "Standard" view transform. With AgX or Filmic the palette's colours turn
  dull.
- **Clay finish**: each shape is a rounded mesh (the pieces do not melt: each one is a
  loose chunk, the one that comes out as debris), with a slight irregularity of kneaded clay and a
  matt material with some shine and some light that soaks in. The constants of `clay.py` (`WOBBLE`, `ROUGHNESS`, `GRAIN`…) grade each effect; change them for the whole game at
  once, not for one entity, and render them all again.
- **Transparent background and no ground**, so there is no cast shadow in the sprite.

Always look at the PNG before going on. What usually fails: a front block that hides the
trunk, buried fruit, a crown that does not reach the top, pieces that overlap (they melt into a
lump without a joint) or that float without support (a roof above its posts).

## 7. Putting it in the game

1. An asset is a folder, `lib/assets/<type>/<name>/`: `sprite.png`, `normal.png`, `data.json`
   (`id`, `name` for the maker and `tiles`, the footprint, e.g. `"1x1x2"`) and `parts.json`
   (`asset_tree.py` says where each one goes; the generators write them). Its entry in
   `lib/data/entities.json` declares the sprite `/assets/<type>/<name>.png`: the folder does not
   change that path.
2. `lib/scripts/build-atlas.sh`.
   And `python3 artifacts/vox/clay/vox_shadow.py`: the shadow the entity casts on the ground
   is baked from its shapes, not from the sprite. Without a volume, the entity falls back to the sprite's
   cut-out, which leaves the shadow detached.
3. **Rebuild the game** (`cargo build --locked --bin iso-core`). The binary carries the
   manifest inside: with a new atlas and an old binary the sprites come out cut and mixed up.
4. Check it running with the skill `armada-visual-check`: a `blank` scene with the
   entity one tile away from the player, by day. See that it is planted on its tile, that the
   game's shadow leaves its foot and that its size matches its neighbours.
5. `cargo test --workspace --locked`. When adding entities or assets there are counters by hand in
   `manifest.test.rs`, `entities_catalog_test.rs` and `wfc_catalog_test.rs`.
6. When the pieces, the rules or the render change, update in the same change this skill and
   `lib/docs/ASSET-PIPELINE.md`.

The commit and the push are only made by `armada-commit`, when the user invokes it, unless the
user has asked to work directly on the branch.

An entity with a flame (`campfire`, `"fire": true` in its blueprint) carries in its model only stones, logs and embers (`fire`): the flames, the sparks and the smoke are animated by the client (`src/effects/fire.rs`), not by the atlas.

The same holds for the animated entities of `lib/assets/animated/` (`"effect"` in the blueprint:
`torch`, `brazier`, `lantern`, `flies`, `geyser`, `leaves`, `candles`): the model carries only what
is still and `src/effects/emitters.rs` draws what moves. Their anchors (cup, bowl, hook,
wicks, geyser mouth) are noted in the model's comment and in `emitters.rs`; when a
piece moves, both move. Pieces: `torch_cup`, `bowl`, `rod` (stacks every 21), `candle`,
`candle_tall`, `candle_short` (wax, red), `wax`, `sinter`/`sinter_small`, `hot_pool`,
`fish_flat`; colours `WAX` `#f3e6c2`, `SINTER` `#d9d0b6`, `HOT_WATER` `#5fb8c8`.

### A new entity, from start to finish

The complete list of what a new entity touches (`my_thing`, type `beach`). Skip the steps that do not apply.

1. **Pieces** (only when the kit falls short): a colour constant at the end of `PALETTE` and a piece in
   `PIECES` of `vox_prefabs.py` (section 4); `python3 artifacts/vox/clay/vox_prefabs.py` writes
   `lib/assets/prefabs/`. Do not touch the order of the palette.
2. **Model**: a function that returns boxes and its entry in `MODELS` of `vox_models.py` (nature)
   or `vox_buildings.py` (what is built): `"my_thing": (my_thing, (1, 1, 1), "beach/block_my_thing.png")`.
   An `NxM` footprint with N>1 asks for two models, `_NxM` (axis `x`) and `_MxN` (axis `y`), generated, not mirrored.
   No ground of its own, pieces from z = 0.
3. **Generate and look**: `python3 artifacts/vox/clay/vox_models.py --render my_thing` (or `vox_buildings.py`).
   It creates the folder `lib/assets/beach/block_my_thing/` with `parts.json`, `data.json`
   (`id`, `name` for the maker, `tiles`), `sprite.png` and `normal.png` (the normal map: the render always writes it and `build-atlas.sh`
   packs it into the atlas pages, so the entity receives the game's light without extra steps). Open the PNG before going on.
4. **Catalog**: a blueprint in `lib/data/entities.json`:
   `{"id": "my_thing", "asset": {"sprite": "/assets/beach/block_my_thing.png"}, "shape": {"height": 1,
   "length": 1, "axis": "x", "collision": [1]}, "placement": {"surfaces": ["grass"]}}`. `height` in
   blocks, `length` and `axis` come from the footprint, `collision` is the solid side per tile, measured over what touches the ground (0.3 a fence, 0.5 a tower, 0.7 to 0.9 a house), and `arms` (`px`, `mx`, `py`, `my`) stretches it to those sides on what runs on, like fences and walls.
   Extras of `asset`: `sway` (trees), `fire` or `effect` (animated ones, see above).
5. **Where it grows**: either a biome claims it in `lib/data/biomes.json`, or it receives a weight in
   `weights` of `lib/data/wfc.json` (required when no biome claims it: the test demands it);
   `families`/`maxPerChunk` limit how many per chunk. For villages, `settlements.json`.
6. **When it is harvested**: add its blueprint to `harvest` in `lib/data/items.json` (tool,
   `tier`, `ticks`, `yields`) and, when it drops a new item, the item with its `pieces`. Then
   `vox_models.py --parts` (and `vox_buildings.py --parts`), `vox_parts_pack.py`, `vox_debris.py`
   (new pieces) and `lib/scripts/ink-debris.py` (outline of the `collect` ones). A new item
   also needs `vox_icons.py --render <id>` and `lib/scripts/build-ui-icons.py` (see icons).
7. **Pack**: `python3 artifacts/vox/clay/vox_shadow.py` (volume shadow),
   `lib/scripts/build-atlas.sh`, and `cargo build --locked --bin iso-core`: the manifest goes inside the binary.
8. **See it in the game**: a scene in `lib/scenes/` that frames it (skill `armada-visual-check`);
   the PR runs it and comments the screenshots.
9. **Tests and version**: `cargo test --workspace --locked`. Counters by hand that go up:
   `entities_catalog_test.rs` (blueprints), `manifest.test.rs` (manifest entries) and
   `wfc_catalog_test.rs` when weights change. `asset_tree_test.rs` checks the folder by itself (`data.json`,
   `parts.json`) and that no `.vox` comes back. Bump `version` in `lib/Cargo.toml` and update this skill and
   `lib/docs/ASSET-PIPELINE.md` when something of the flow changes.

What is **not** done: drawing the sprite by hand or with an image model, writing by hand what comes out of a generator, or adding per-entity branches in `scene` or `render` (the content is data).

### The icons of items and tools (`vox_icons.py`)

What drops on felling something are the entity's **pieces** marked `collect` (see
`vox_parts_pack.py`). An item's icon (HUD, shop) is its own mesh model in `ITEMS` or, without one, that same
`collect` piece, enlarged to fill the tile; a tool's, its leaning model of `vox_tools.py`.
`python3 artifacts/vox/clay/vox_icons.py --render [<id> …]` leaves them **bare** in
`lib/assets/item/<id>/bare.png` (`FACE` picks another piece when the first of `pieces` is not a good face).
The ink outline is not baked: `lib/scripts/build-ui-icons.py` draws it the same for all when
trimming to `content/ui/items/`, and then `node lib/scripts/export-ui.cjs` (see `lib/docs/ASSET-PIPELINE.md`).

## 8. Before delivering

- [ ] The model takes the volume of its footprint and the script writes it without complaint.
- [ ] Only kit pieces and palette colours; new pieces follow section 4.
- [ ] Leaves on the module's grid, visible joints, the front of the low layer empty.
- [ ] Trees at two blocks (z 164–170); a single accent, placed on a face.
- [ ] Buildings: 3 cells per tile, door on `+x`, one wall and one roof, nothing floating.
- [ ] No ground of its own (neither slab nor platform) and no shadow of its own on the ground; two orientations generated, not mirrored.
- [ ] You saw the rendered sprite and the entity inside the game, and you attach both images.
- [ ] Atlas regenerated, game rebuilt and tests green.
- [ ] You deliver the sprite, `parts.json` and the changes to `vox_prefabs.py` / `vox_models.py` / `vox_buildings.py`.
- [ ] When it is harvested: `vox_models.py --parts` (and `vox_buildings.py --parts`), `vox_parts_pack.py` and `vox_debris.py` up to date, atlas regenerated and `entity-parts.json` in the commit.

## 9. The grass top with ornaments

`artifacts/vox/clay/grass_clay.py` generates the variants of the grass block (`block_flowers.png`,
`block_flowers_2.png`, `block_wildflowers_red.png`, `block_wildflowers_white.png`,
`block_leaves.png`, `block_pebbles.png`, `block_mushrooms.png`). The plain block
`assets/grass/block.png` comes from `artifacts/vox/clay/terrain_clay.py` (which also makes the earth,
the sand and the 16 roads, see `lib/docs/ASSET-PIPELINE.md`), with three siblings
(`block_2..4.png`) the terrain alternates tile by tile: terrain like the stairs (mass from edge to edge, a clay render over
that of hard cubes), with the grass dripping over the earth and round tufts; the lawn stays at
z = 79 and the tufts reach 85. **They join without a break**: what crosses one edge reappears at the
opposite one (a periodic pattern) and comes from a seed common to all four, so any pair matches;
only the inside changes. The clay is modelled over a margin of the neighbours and then cut to
the tile with a boolean box (`blender.carve`): the top with a margin all around, the sides
with a margin only behind, and they are composed through the mask of the lawn's rhombus.
The block is redone first and the variants afterwards. What is built with kit pieces in
`grass_clay.py` is only the ornament, standing on a 1x1x1 volume with its base at z = 0, and the
render is composed over the block with a vertical offset of −(341 − 6 · 4) px of the
canvas: one block less the 6 voxels the lawn stays below the top, so that the ornament stands on
the lawn and not on the tips of the tufts. On the
1x1x1 canvas the ornament's ground plane and the block's top face fall in the same
place, so the two fit to the pixel.

The ornaments stay low and inside the block's silhouette, so that the ink box of
each variant is that of the plain block: the atlas measures the ornament like the block and the terrain
draws it where it draws the block. Regenerate: `python3 artifacts/vox/clay/grass_clay.py` (it writes the PNGs over the block). When the pieces an
ornament uses, the kit or the render change, all of them are redone and the atlas is rebuilt as always.

## 10. The stairs (terrain by the clay route)

`artifacts/vox/clay/vox_stairs.py` generates `lib/assets/stairs/block_{px,py,nx,ny}.png`. A flight of stairs is **terrain**, and that changes three rules of the entities:

- **It fills the tile.** The mass is boxes of radius 0 from edge to edge (128 voxels), without air at
  the sides: with joints, the column would show a slit against its neighbours. Only the ornament
  (`stone_small` kerbs, pebbles, `moss_patch`) is kit pieces with their rounding.
- **Four bands 32 deep that rise to 21, 42, 64 and 85**: the last tread is flush
  with the ground of the tile above, and nothing goes over z = 85. When the bands change,
  `stairs.steps` of `iso::player::PLAYER` has to move.
- **The trodden strip** is 66 wide and sunk by 5, the same as the earth strip of a
  road, so that the road enters and leaves without a jump.

The mass melts into a single skin (`blender.melt`: Remesh + Smooth, recoloured by the nearest
face) so that no grooves are left between boxes; the ornament goes as a separate object and stays round.
The sprite composes that render over the one of hard cubes of the mass alone, which fills the slit at the
edge with the same stone. It comes out at 512 × 427, like all the terrain.
The flight is written once rising towards `−y` and placed for the other three directions
(`LAYOUT`); each one is rendered in its orientation, the sprite is never mirrored.
