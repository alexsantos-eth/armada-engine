# Asset pipeline

How an Armada asset is made, from the clay pieces to the pixel on screen. Everything
cited here is in the repository: the models, the pieces and the clay look in `artifacts/`. The tools under them,
from shapes to meshes, renders, shadow volumes and the packed atlas, are the engine's
(`engine/tools/iso_assets`, with their guide in `engine/docs/ASSETS.md`), so the submodule `engine/` has to be there.

The official flow is **the clay route**: the asset is built in code with reusable kit pieces and
rendered to a sprite as meshes in Blender. It calls no image model and costs nothing. The only things that do not go
through that route are two fixed sprites —the cloud pattern and the white texel of the shadows—, which
live in `assets/` like any other sprite.

## Where each thing lives

- **`lib/assets/` is the source of every asset**: sprites, normals, `parts.json`, `data.json`,
  animation sheets, item icons, the prefabs and the typeface (`assets/fonts/`). It is edited here (or
  with the generators of `artifacts/`) and never by hand in `content/`.
- **`lib/data/` are the game's catalogs, written by hand**: `entities.json`, `biomes.json`, `items.json`,
  `economy.json`, `combat.json`, `building.json`, `settlements.json` and `wfc.json`. The engine includes them with `include_str!`.
- **`lib/content/` only holds packages and outputs**, all of it regenerable and committed (the deployment regenerates
  nothing): `images/` (atlas, normals, sheets, `cloud-shadow.png`), `json/` (`assets.manifest.json` and
  `entity-parts.json`), `volumes/`, `ui/` (`export-ui.cjs`), `sounds/` (`tools/sound-export`) and `fonts/`
  (a copy of `assets/fonts/`). It is not edited: it is generated again.

```
artifacts/vox/clay/vox_prefabs.py              the kit's pieces (shapes)     → lib/assets/prefabs/*.glb (meshes, to look at them)
artifacts/vox/clay/vox_models.py, vox_buildings.py  the assembled entities   → parts.json + data.json
artifacts/vox/clay/vox_turrets.py  the towers that aim: body and machine in 16 turns → assets/turret/
artifacts/vox/clay/terrain_clay.py             grass, earth, sand, snow, ice, roads → lib/assets/<ground>/block*/sprite.png
artifacts/vox/clay/grass_clay.py               clay ornaments over the grass → lib/assets/grass/block_*/sprite.png
        │
        ▼
artifacts/vox/clay/mesh_render.py + clay.py over iso_assets (Blender)   shapes → clay meshes → sprite over the template canvas
        │
        ▼
lib/assets/<type>/<name>/{sprite.png, normal.png, data.json}
        │
        ▼
lib/scripts/build-atlas.sh            pack-assets.py → iso_assets.pack → atlas.png + assets.manifest.json
        │
        ▼
cargo build                           the manifest goes inside the binary (include_str!)
```

**An asset is a folder.** `lib/assets/<type>/<name>/` keeps everything of its own: `sprite.png` (the colour,
without light), `normal.png` (its normal map), `data.json` (`id`, `name` —what the maker shows— and
`tiles`, the footprint, e.g. `"2x1x2"`) and, for an assembled entity, `parts.json` (the pieces it was
built from, with the shape and the turn of each one).

**Since 0.87.0 the kit's pieces are meshes, not voxels.** Each shape of a piece (rounded box,
ellipsoid, cylinder, turned or leaning) becomes a clay solid directly in Blender (`clay.py` gives it the clay look over the engine's tools); the
entities, their reflections, the debris, the icons and the grass ornaments are rendered this way (`mesh_render.py`,
32 samples with denoise). The volume shadows (`vox_shadow.py`) are sampled from the same shapes.
For a curved piece use `rod` (a standing or lying cylinder), `ball` (ellipsoid) or `shape`/`rot`/`posed`. Never build a shape with rows of little cubes or a run of dots: a branch, a stem or a blade of grass is `stick` (a stick between two points, at any angle) or `bent` (several sticks that go into each other along a curve); an arch, a hoop or a disc is `arc`, `ring` or `disc` (a whole cylinder); a leaf or frond is `leaf_arc` (flattened ellipsoids on a curve) and a turned stone is `posed` with `rot_z` (this is how the round rim of the well is built). The ship hulls come from `hull`/`strake` in `vox_buildings.py`: overlapping curved planks.
**Since 0.88.0 no `.vox` is left** (neither a reader nor a writer): the terrain, the stairs, the crab,
the rabbit, the tools and the /space models also come from meshes (section 2, "Without voxels").
The game looks a sprite up by `/assets/<type>/<name>.png`
(the folder and `sprite.png` are the packer's business: `engine/tools/iso_assets/tree.py`), so
`entities.json` and the manifest do not change. `artifacts/vox/clay/asset_tree.py` says where each
file goes; the generators use it. The animation sheets (player, rabbit,
crab, chickens) are not sprite folders: only their grid `<sheet>.json` next to the type. The icons live in
`lib/assets/item/<id>/` (`bare.png`, their bare render, and `data.json`, with the piece they come from). The kit's
pieces are exported to `lib/assets/prefabs/` (as `.glb`) to look at them. Folders without `sprite.png`
are not sprites: the packer ignores them. The test `no_voxel_model_is_left_anywhere` fails when a `.vox` comes back.

The sprites that do not come from a generator (the water, the white shadow and the cloud pattern) are fixed: the PNG in `assets/` is the source, and it is changed by replacing it. The others are regenerated with `artifacts/vox/clay/vox_models.py --render` / `vox_buildings.py --render` or with their generator.

## 1. The template canvas

Every asset is drawn over the same canvas, which depends only on its footprint `along x across x high`
(tiles along, tiles across and blocks high):

- width = `512 * (along + across)`
- height = `256 * (along + across) + 341 * high`

A 1x1x1 terrain block measures 1024 × 853: the top is the rhombus `(512,0) (1024,256) (512,512)
(0,256)` and the faces go down 341. The engine measures the ink box over that canvas
(`iso_assets/template.py`), so **an asset that does not respect the canvas comes out shifted or at another size**.
The atlas keeps 320 px per tile; the resolution of the source file does not matter as long as it keeps
the canvas's proportion. (Exception: water reflections, which do not fill a block but
a band under the water line — see section 4.)

The footprint is declared in a `<name>.json` next to the file: `{"tiles": "2x1x2"}`. Required
when the footprint is not 1x1x1 (or when the footprint declares `reflection`).

**Footprints of n×m tiles.** An entity can take a rectangle: `shape.length` tiles along
`axis` by `shape.width` rows across (towards `+y` with the `x` axis, towards `+x` with the `y` axis),
with the anchor tile at a corner. `collision` and `placement.surfaces` carry one value per tile
along the axis (repeated on each row) or one per tile of the whole footprint, row by row from
the anchor's (the house with a garden: `[1, 1, 1, 1]`). The sprite's `tiles`
is `<tiles in y>x<tiles in x>x<height>` (`3x2x2` = 2 in x, 3 in y); the canvas and the
model are drawn from the far corner (`x+nx-1, y+ny-1`), and the engine cuts the drawing into one
strip per screen column the footprint covers (`nx + ny - 1`), each with the depth
key of the farthest tile of that column. Today no footprint goes over 2 tiles per side
(the limit of 256 voxels per axis belonged to `.vox`, which no longer exists).

## 2. The clay route (the official flow)

An entity is not drawn: **it is built with reusable kit pieces** (a leaf block, a
stretch of trunk, a fruit), and the assembled model is rendered to a sprite. All the entities
share the same pieces, the same palette and the same light, which is why they look like the same
family. The complete specification (measures, style, palette, kit and how to create pieces) is in
the skill `armada-voxel-assets`; here goes the operational summary.

### Pieces

`artifacts/vox/clay/vox_prefabs.py` defines the pieces (and exports them to `lib/assets/prefabs/*.glb`): leaf block, trunk, branch,
fruit, flower… The unit of measure is still called a voxel: it is 4 template units (a tile, 128 voxels; a block of height,
85), the pieces fit a module of 28 voxels and leave 1 voxel of air per side, and all
of them use the same palette (one colour per material, flat, without baked light).

### Model

`artifacts/vox/clay/vox_models.py` builds the entities with the pieces (the thirteen trees, the bush, the
three groves in their two orientations, the three small rocks `rock_small*` and the two
medium rocks `rock_medium` and `rock_medium_2`); their sprites stay in `lib/assets/<type>/<name>/`. The model takes
**the whole volume of its footprint** (128 × 128 × 170 for a 1x1x2 tree), with its foot at the
centre of the ground of the anchor tile.

### How it is built, as JSON (`parts.json`)

Each piece carries `collect`: whether it stays floating as an item when the entity is harvested. By default that is every piece some item of `items.json` declares in `pieces`; to leave one as an ornament, `put(..., collect=False)` in the model (the small mushrooms of `mushrooms`) and `vox_models.py --parts` + `vox_parts_pack.py`.

Each model of `vox_models.py` and `vox_buildings.py` writes in its folder a
`parts.json` (in the asset's folder) with **the kit pieces it was built from**: per piece,
its name (`trunk`, `leaf_block`…), the voxel where it is planted (`at`: the middle of its footprint, over its
lowest point, in voxels from the foot of the anchor tile) and its boxes (`c` centre and `h` half
sizes, in voxels from `at`, and `color`). `vox_prefabs.piece()` marks each instance and `parts_of`
groups them once placed with `moved`, `turned` and `spun`; a loose box of the model counts as a
piece called `box`. `python3 vox_models.py --parts` writes only these JSON files.

`python3 artifacts/vox/clay/vox_parts_pack.py` gathers those of the entities with a harvest rule in
`items.json` into `lib/content/json/entity-parts.json` (per piece: name, where it is, its sprite `debris/p_<hash>`, the hash of its boxes, and `collect` when it stays floating as an item on felling), which the game reads (`iso::debris::parse_parts`) to
make the entity burst into its pieces when harvested. It is looked up by the sprite (`tree/block_2`). `python3 artifacts/vox/clay/vox_debris.py` renders with Blender (clay, 32 samples, some 7 s each) one sprite per different piece missing in `lib/assets/debris/` (with names, those even if they exist), with the piece's origin at the foot of the tile; a piece wider than a tile goes on a 2x2 canvas and moved by 64 voxels (`shift` in the JSON). The `collect` pieces are rendered the same, without an outline, and `python3 lib/scripts/ink-debris.py` draws on them the same ink outline as the icons (`build-ui-icons.py`) from their own `p_<hash>/sprite.png` into `lib/assets/debris/i_<hash>/`, to tell what can be gathered from the debris. Then `build-atlas.sh` and rebuild. When
adding a harvestable entity everything has to be regenerated; the test
`the_packed_entities_read_and_cover_every_harvestable_sprite` fails when one is missing.

`artifacts/vox/clay/vox_buildings.py` does the same with what is built (the five runestones,
the three houses and the buildings, the two-tile ones in their two orientations) with the pieces of
stone and construction: walls and roofs over the same module of 28.

`artifacts/vox/clay/vox_icons.py` renders the **bare** icons of each item and tool to `lib/assets/item/<id>/bare.png`: an item's icon is its own mesh model in `ITEMS` (logs, pebbles, leaves, mushroom…, with curved pieces: `stick`, `blob`, `rod`, `ball`), enlarged until it fills the tile; an item without a model uses the `collect` piece the game drops for it (`FACE` fixes another). A tool's icon is its model (`vox_tools.py`: a round handle, curved heads with `arc`) turned whole, without steps. That same model is the one the player carries in hand: `player_model.py` builds it with the geometry of `clay.py`, so after changing a tool its sheet `chop_<id>` has to be drawn again (some 3 min each). The **ink outline** (`#1a120d`, the kit's `--ac-ink`) is not baked into those renders: `lib/scripts/build-ui-icons.py` draws it on trimming, the same for all (items and tools), with its width and wobble as constants (`OUTLINE`, `WOBBLE`), so changing the line never forces a new render. After changing an icon or the outline: `python3 lib/scripts/build-ui-icons.py` and `node lib/scripts/export-ui.cjs`.

The **guide's glove** is the only animated icon: `artifacts/vox/clay/vox_glove.py` poses the same hand in eight frames of a tap (`lib/assets/hand/glove/tap_<n>.png`) and `python3 lib/scripts/build-ui-icons.py glove` inks them into the sheet `lib/content/ui/items/glove.png`, with the fingertip always at the same point of the cell (`GLOVE_HOT`, repeated in `src/ui/glove_draw.rs`).

`artifacts/vox/clay/terrain_clay.py` generates all the ground terrain: grass
(`grass/block.png` and `block_2..4.png`), earth (`ground/block.png`, `block_2..3.png`), sand
(`sand/block.png`, `block_2..3.png`) and the 16 roads (`path/block_0..15.png`, one per connection
mask). Grass that borders earth also uses the 15 blocks `groundedge/block_1..15.png`
(class `GroundEdge`): a corner Wang set, where each corner of the tile touches earth or not and the
earth bed follows the bilinear field of those four corners, with a jitter periodic per tile;
two tiles that share a side share its two corners, so their beds match
(`ground_edge_mask` in `iso::terrain`, `BlockSet::with_blend` in the engine, filled by `TerrainFrames::new`). Roads that border earth have no variant of their own: over their block goes a transparent
earth patch (`groundedgelayer/block_1..15.png`, class `GroundEdgeLayer`, the same corner field
but with a slightly shorter bed so as not to enter the road's), which the client puts with
`BlockSet::with_road_patches`. The patch sticks out a hair over the tile's edge and carries clods of earth
over the grass tufts that cross the edge, so that no green seam is left. They are terrain like the stairs: mass from edge to edge of the tile, a clay render
over that of hard cubes. The grass drips over the earth and carries tufts (lawn at z = 79); the
earth, clods and pebbles (z = 81); the sand, a lighter crust, low ripples and the odd
shell (z = 81); the road is the grass with an earth bed sunk to z = 78 that reaches the
centre of each joined edge at 66 wide. Nothing goes over z = 85.

**They join without a break**: the pattern is periodic (what leaves by one edge enters by the opposite one) and
what crosses the edges comes from one seed per material, shared by all its variants; only the
inside changes. The terrain alternates the variants tile by tile where there is no ornament
(`PLAIN_LOOKS` in `src/terrain/terrain_view_appearance.rs`). The clay is modelled over a margin
of the neighbours and cut to the tile with a boolean box (`blender.carve`): the top with a
margin on all four sides, the sides with a margin only behind, composed through the mask of the
surface's rhombus.

Earth also has four **looks of its own** that come from the same script with the same edges
(`GROUND_TOPS`): `ground/block_dark.png` (patches of deeper earth), `block_stones.png` (half-sunk slabs and
gravel), `block_damp.png` (a damp hollow with water and a clump of reed) and `block_dry.png`
(clumps of dry grass). As each one is a whole block, its ink box is that of the plain
block; the terrain deals them out tile by tile (`GROUND_TOPS` in
`src/terrain/terrain_view_appearance.rs`, ~30 % of the earth), not by patches of noise like
grass: earth comes out in small patches, and noise left some without any variant. New colours: `SOIL_DEEP`, `SOIL_WET` (`CRACK` was left unused when the cracked earth was removed).

`artifacts/vox/clay/grass_clay.py` builds the variants of the grass top over that block
(it is redone after it): what is built with kit pieces is the ornament (flowers, fallen leaves,
pebbles, mushrooms), standing at z = 0 of a 1x1x1 volume, and its render is composed over the block
with an offset of −(341 − 24) px of the canvas: one block less the 6 voxels the lawn
stays below the top.
Its sprites replace the block's variants.

### Sprite

`artifacts/vox/clay/mesh_render.py` renders a model's shapes (a JSON with its boxes, in kit
units) as clay meshes with Blender (Cycles) over the template canvas; `vox_models.py`,
`vox_buildings.py`, `vox_debris.py` and `vox_icons.py` write that JSON and call it for each sprite:

```sh
python3 artifacts/vox/clay/vox_models.py --render tree_7      # builds, renders and writes the folder
python3 artifacts/vox/clay/mesh_render.py shapes.json sprite.png [--samples N] [--below]
```

Either Blender or the pip module will do (`pip install bpy`). On macOS having
`/Applications/Blender.app` is enough. The meshes, the scene and the normals pass are the engine's (`iso_assets/mesh.py` and `blender.py`); `clay.py` keeps
what is Armada's: the clay finish (`Clay`, a `Finish` of the engine) and the kit's shapes as the engine's. An orthographic camera at 45° and 30°
(the tiles' 2:1) with the model flattened to √(2/3) of its height, because a block of the game
measures 341 over 512; no shadow on the ground, which the game draws.

**Without light and with a normal map.** The sprite comes out without sun —only a uniform white sky, that is,
the palette's colour with the ambient occlusion between pieces— and next to it `normal.png` (`<sprite>.normal.png` when the PNG is not in an asset folder), the
same view with each pixel's normal as its colour (`rgb = normal * 0.5 + 0.5`, in the model's
axes: x down and to the right on screen, −y down and to the left, z up, after the
flattening) and the sprite's alpha. The game provides the light: the scene's shader
(`iso_engine::scene`) lights each pixel with `AMBIENT + sun * max(n·sun, 0)`, where the sun
is the phase's (the same that gives the direction of the shadows: `rendering::grade::PhaseGrade::sun`)
and the equation is calibrated so that at noon it gives what used to come out baked (top 1, right
face 0.93, left 0.64); nearby campfires also lighten the faces that look at them and
darken those behind. The terrain (`terrain_clay.py`, `grass_clay.py`, `vox_stairs.py` compose the map the same
as the colour), the debris and the outlined pieces (`ink-debris.py` copies the piece's map) also carry a
map,
and so do the sheets of the player (`player_model.py`), the rabbit, the crab and the chickens
(`chicken_render.py`): those sheets are drawn without light and leave `<sheet>.normal.png` next to them.
The packer widens the texture of each sheet that has a map (colour on the left, normals on
the right; the vertex carries `normal.x = SHEET_NORMALS` and the shader reads at `uv + 0.5`). What has no
map is drawn as it is (`normal.x = UNLIT`). It takes each `.normal.png` to the atlas's resolution and
packs them in each page of the atlas (`atlas.png`, `atlas-1.png`…), below that page's colour and at
half size (it costs a quarter of memory; a pixel with alpha 0 says "without a map"). A page
is 4096 px wide and has 2730 rows of colour; the colour takes the upper two thirds, and the normal of the
texel (x, y) is at (x / 2, 2730 + y / 2), so the shader reads it with `(u / 2, 2/3 + v / 2)` on
any page. No page goes over 4096 px per side, the texture limit of the most modest phone
GPUs. On loading, when the GPU admits a texture of at least 8192 px (`GL_MAX_TEXTURE_SIZE`),
the pages are stuck together in a single texture (`iso::assets::atlas_grid`: 2 × 2 for four) and the whole atlas
is drawn in one batch, as when it was one image; otherwise each page is its texture. The shader receives
how much of the texture a page takes (`PageUV`) to find the normals in either case. The manifest addresses the atlas as a single tall image (a frame's `y`
says which page it is on; it never crosses two).
`VOX_SAMPLES=N` sets the Cycles samples without touching the command (32 by default: with the
denoiser, 96 does not change even 1/255).

Clay finish: each shape is a rounded mesh with a slight irregularity of kneaded clay and
a matt material with some shine and some light that soaks in; the pieces do not melt into each other (each one
is still a loose chunk, the one that comes out as debris). Each sprite takes from 10 to 60 s on a CPU.

### Without voxels (0.88.0)

What in 0.87.0 still went through `.vox` is a mesh too:

- **Terrain** (`terrain_clay.py`): the block's mass is hard slabs (`clay.solid(sharp=True)`, without
  rounding), the reliefs of the faces (drips of grass, crusts) stick out by `RELIEF` (0.8) and are
  cut at the tile's planes; the sunk beds (roads, puddles) are `Sink`: a
  smooth outline of their mask (`meshes.outlines`) subtracted with a boolean and filled with its
  layers. Then `melt` (Remesh + Smooth, recoloured by the nearest face), `paint` (colours by
  rounded box and patches), the boolean cut to the tile and the clay irregularity.
- **Stairs** (`vox_stairs.py`): the mass melted with `melt` and the ornament's stones as a separate object,
  so that they stay round.
- **Crab and rabbit** (`crab.py`, `rabbit.py`): `models()` gives the shapes of each pose, and they are
  rendered by the engine's `render_sheet` with the clay finish; there is no `states/` any more.
- **Tools in hand**: `player_model.py` builds them from `vox_tools.py` (a library only).
- **/space** (`artifacts/vox/space/`): `space_models.py` builds ship, meteors, planet, clouds,
  star and gate with kit shapes; `space_mesh.py` turns them into a mesh with Blender (one
  material per colour, triangulated and decimated to its budget) and writes the `.mesh` files (AMSH) of
  `lib/content/space/`. The ship is the same `vox_prefabs.ship()` as the crashed ship at the spawn.

The mathematics of the shapes (signed distance and box) is the engine's `iso_assets/shapes.py`.

### Engine

Like any PNG: `scripts/build-atlas.sh` (section 4), and rebuild: the binary carries the
manifest inside, and with a new atlas and an old binary the sprites come out cut wrong.

## 3. The sprites: `assets/`

Every sprite is a PNG, and its footprint is declared in a `.json` next to it when it is not 1x1x1. Everything lives in a single folder:

- `lib/assets/` — the terrain (grass, earth, sand, roads, water), the sprites
  created by the clay route (trees, bush, groves, the grass block and its
  variants with ornaments, the runestones, the houses and the buildings,
  `artifacts/vox/clay/vox_buildings.py`; the ground terrain —grass, earth, sand and roads— comes from
  `artifacts/vox/clay/terrain_clay.py`) and the two fixed sprites that do not go through the clay route: the
  cloud pattern (`assets/cloud/cloud-shadow.png`) and the white texel the water and the shadows
  need (`assets/shadow/white.png`).

The four stairs (`assets/stairs/block_{px,py,nx,ny}.png`) come from
`artifacts/vox/clay/vox_stairs.py`. They are terrain, not an entity: the mass is straight prisms from
edge to edge of the tile (with neither rounding nor air at the sides), with kit pieces on top; the
sprite composes the clay render over the render of hard cubes of the mass alone, so that the
silhouette is the whole tile and the blocks join.

An asset is built in code with `artifacts/vox/clay/vox_models.py` (`vox_buildings.py` for something built, `artifacts/vox/clay/grass_clay.py` for an ornament of the grass top), rendered to a PNG in its folder, and the atlas is regenerated (`scripts/build-atlas.sh`). The generator is the source and the PNG its output.

## 4. Into the engine

```sh
scripts/build-atlas.sh
```

1. `scripts/pack-assets.py` runs the engine's packer (`iso_assets.pack`) with Armada's settings (`CONFIG`).
   It rescales each PNG to 320 px per tile and cuts the player's sheets
   cell by cell; the ones pre-rendered with `artifacts/vox/player/player_render.py` or
   `artifacts/vox/player/player_model.py` live next to their grid, in `lib/assets/player-16/<sheet>.png` (with `<sheet>.normal.png`).
2. It trims each sprite to its ink, places them on shelves in
   `content/images/atlas.png`, `atlas-1.png`… (pages 4096 px wide, each within the texture limit of a phone's GPU) and writes
   `content/json/assets.manifest.json` with the frame and the `InkBox` of each one. The footprint
   always comes from the `.json` next to it (or is 1x1x1 by default); the ink is measured from the opaque
   silhouette over the declared canvas — the asset's canvas for ordinary ones, the edge of the
   artwork for reflections (`reflection`).
3. It packs everything again at half size for phones (see below).
4. `content/images/cloud-shadow.png` (the cloud pattern) is copied as it is on packing;
   it is a committed PNG, not generated by the packing, because the packer trims each sprite's
   transparent border and a trimmed pattern would stop repeating.

#### The phones' art and what happens when it grows

A phone draws a tile at some 176 px and the atlas keeps 320, so it loads a half-size copy:
`content/images/lite/` (atlas and sheets) with its frames in `content/json/assets.lite.json`. It takes a
quarter of the GPU memory, and the atlas fits in a single page of 4096 px, that is, one batch on
any GPU. `iso::assets::wants_lite_atlas` picks it: a touch pointer, or a desktop whose GPU cannot
join the full atlas's pages in one texture. A scene asks for it with `"lite": true`.

In the copy the ground blocks lose the one-texel bevel of their outline, which at half size drew
a line at each joint.

When the art grows:

- `build-atlas.sh` says how full the light page is and warns past 95 %.
- When it does not fit in one, it opens another and sends there what is drawn least (`lite_last` in `pack-assets.py`: debris,
  turrets and defences). Where the maximum texture is 8192 px or more, the pages are joined and there is still one
  batch; only the 4096 px GPUs change texture, and only when something of the second page is drawn.
- The limit is four light pages (joined in 8192 px): a test of `iso::assets::lite` fails when it is
  exceeded, and then it is time to load by biome or by moment of the game instead of everything on start.
- The animation sheets weigh more than the atlas and each one is its own texture: a new tool, helper or
  enemy adds memory even when the atlas does not move.

The atlas and `content/` are committed: the deployment regenerates nothing. When you change a sprite or a
model, regenerate the atlas, commit `atlas.png` + manifest and rebuild (`cargo build`): the
binary carries the manifest inside, and with a new atlas and an old binary the sprites come out
cut wrong.

### The reflection in the water

Each placed entity that comes from a model carries in its folder `reflection.png` and `reflection.normal.png`: the view of
its underside, which is what the water shows. They come from `python3 artifacts/vox/clay/vox_reflections.py`
(`mesh_render.py --below`: the model turned upside down over its base and seen by the same camera, over the asset's
own canvas). The packer takes them as a separate asset, `<type>/<name>-reflection`, with the original's
footprint, and lowers its ink box by one asset height so that it hangs from the water line. The game
draws that sprite (`reflect_entity`) and, when an entity does not have it (player, animals, NPCs), goes back to flipping the sprite.
On changing a model, run `vox_reflections.py <type>/<name> --force` again.

### A new entity, from start to finish

1. A new kit piece, only when needed: `vox_prefabs.py` (colour at the end of `PALETTE`), which writes `lib/assets/prefabs/`.
2. Model: a function + an entry in `MODELS` of `vox_models.py` or `vox_buildings.py`
   (`"name": (function, (x, y, blocks), "<type>/block_<name>.png")`); `NxM` footprints with N>1 take two models, one per axis.
3. `python3 artifacts/vox/clay/vox_models.py --render <name>`: creates `lib/assets/<type>/block_<name>/` with
   `parts.json`, `data.json`, `sprite.png` and `normal.png` (the last one goes into the atlas pages on its own with `build-atlas.sh`).
4. Blueprint in `lib/data/entities.json` (`id`, `asset.sprite`, `shape`, `placement`).
5. Where it grows: a biome of `biomes.json` or a weight in `wfc.json` (required when no biome claims it); villages in `settlements.json`.
6. When it is harvested: `harvest` and items in `items.json`, then `vox_parts_pack.py`, `vox_debris.py`, `ink-debris.py` and, for a new item, `vox_icons.py --render` + `build-ui-icons.py`.
7. `vox_shadow.py`, `build-atlas.sh` and rebuild `iso-core`.
8. A scene in `lib/scenes/` for the PR's screenshots, `cargo test --workspace --locked`, counters by hand
   (`entities_catalog_test.rs`, `manifest.test.rs`, `wfc_catalog_test.rs`) and bump `version` in `lib/Cargo.toml`.

## 5. Verification

- `cargo test --workspace --locked`: the counters of `manifest.test.rs`,
  `entities_catalog_test.rs` and `wfc_catalog_test.rs` have to be moved by hand when adding assets.
  `terrain_view_appearance.rs` checks that each grass top measures the same as the plain
  block — the composition of `artifacts/vox/clay/grass_clay.py` respects it by construction (the ornaments stay
  inside the block's silhouette).
- The skill `armada-visual-check` (a `blank` scene with the entity one tile away from the player,
  by day) is the real visual check: that the sprite is planted on its tile, that the
  game's shadow leaves its foot and that its size matches its neighbours.

## 6. The player's pipeline

The player's sheets are a 3D render of the model, neither a drawing nor voxels:

- The model lives in `artifacts/vox/player/model.npz` (extracted from `artifacts/vox/player/model.glb` with `build_player_model.py`, which runs inside Blender or with the `bpy` module and, without arguments, reads and writes next to itself), with a colour and a weighting of six bones per vertex
  (body, head, two arms, two legs).
- `artifacts/vox/player/player_model.py` draws it with numpy and Pillow (without Blender), bone by bone in its place:
  it composes the render of each cell of each sheet (walk, idle, jump, climb, flip, swim, jetpack, gather, chop, throw, throw_walk, cast) into
  `lib/assets/player-16/<sheet>.png` and `<sheet>.normal.png`, at the grid's exact positions. The jetpack's sheet
  draws the pack of `monkey.jetpack()` over the standing body and keeps only what the body does not cover.
- The pose modules (`player_walk.py`, `player_idle.py`, …) and `monkey.py` are the library of poses and
  geometry: `player_model.py` and `player_render.py` import them. They draw nothing by themselves.
- The packer cuts the cells of each sheet, reading the grid from the `.json` files of
  `assets/player-16/` (`cell`, `frames`, `facings`, `poses`).
- It puts each cell in `content/images/player-16_<sheet>.png` (a texture per sheet, not the
  shared atlas), with the grid described in the manifest, schema 2: `facing * columns + pose`.

### The recorded clips (throw, spell, claw, hit and fall)

`artifacts/vox/player/player_clips.json` keeps, per chosen frame, how far the bones turn and shift in
five capture clips: `throw`, `cast`, `claw`, `hurt` and `fall`. `player_clips.py` passes it to the monkey's six bones:
the monkey has arms and legs of one piece, so each limb points from its root to its tip, and `KEPT` says
what share of the body's turn stays so that it remains planted. From there come the player's sheets `throw`, `throw_walk` (the throw's
torso over the legs of `walk`) and `cast`, and the enemies' `strike` and `fall`. To change a
pose another frame is chosen in the JSON; the sheets are redone with `player_model.py throw throw_walk cast` and
`enemy_model.py`.

### The crab (beach NPC)

The crab goes in sheets too, by the clay route: `artifacts/vox/crab/crab.py` builds it
with kit boxes (`vox_prefabs.box`, the kit's palette, without ground of its own) and, with `--render`
(Blender or the `bpy` module), renders the meshes of each pose in the 16 directions with the
clay finish of `clay.py`, turning the model over
its foot with the sun fixed. Out come `lib/assets/crab/{idle,walk}.png` and their grids
`lib/assets/crab/{idle,walk}.json`: `idle` (8 poses, claws and breathing) and `walk` (column 0
standing and two strides of 4 poses: the crab scuttles sideways). The packer cuts any
`<type>/<sheet>.png` with its `<sheet>.json` next to it, and gives each sheet its texture
(`content/images/crab_<sheet>.png`). It is drawn at its sheet's scale (not at `PLAYER_SCALE`).
It takes ~2 min on 4 cores.

### The rabbit (meadow NPC)

The rabbit follows the crab's route: `artifacts/vox/rabbit/rabbit.py` builds it with kit boxes
(fur `FUR`, white belly, pink ears) and, with `--render`, renders the 16 directions with the clay finish.
`--preview` renders only one direction of each pose into `lib/target/rabbit-preview.png` to judge
the model in seconds. Out come `lib/assets/rabbit/{idle,walk,jump}.png` and their grids
`lib/assets/rabbit/*.json`: `idle` (8 poses, sitting: nose, ears, flanks), `walk` (column 0 sitting and
two little hops of 4 poses) and `jump` (the five phases of the big jump, in the player's order:
takeoff, rise, apex, fall, landing). Unlike the crab, it looks where it goes. It takes ~2 min.

### The enemies of the hordes

`artifacts/vox/enemies/enemy_model.py` takes them from the **player's body** (`player/model.npz` with its bone
weights): it scales what hangs from each bone, repaints fur, face and eyes and hangs kit shapes on them (horns,
crest, fangs and rock plates, crown). They use the player's poses: `walk` (column 0 standing and 8 of the step)
and those of the recorded clips: `strike` (guard, feint, claw ×2 and back) and `fall` (cower, lose footing,
fly, touch the ground and lie down), in 16 directions and at 0.8 of its resolution; the game
enlarges them (`RAIDER_SCALE`). `python3 enemy_model.py --cell grunt walk 14 3 out.png` paints one cell to look at it;
without arguments every sheet comes out in `lib/assets/raider-<kind>/`. Then, `scripts/build-atlas.sh`.

`helper_model.py`, next to it, does the same for the **helpers** of the hut (slinger, healer and mason): the monkey's eyes and
ears, clothes of their trade, at 0.6 of the player's resolution (`lib/assets/helper-<kind>/`,
`HELPER_SCALE`): `walk` and `strike` in 16 directions, and `idle`, `jump`, `climb` and `swim`, with the player's
poses, in 8 (`TURNS`). `python3 helper_model.py idle jump` makes only those sheets.

### The chicken and the brown hen (village NPCs)

The chickens are drawn with the player's clay renderer (`artifacts/vox/player/player_render.py`,
rounded boxes melted into a single smooth mass), not with the Blender flow: `artifacts/vox/chicken/chicken_render.py`
replaces the monkey's pieces (egg-shaped body, head, beak, comb, wattle, folded wings, tail, yellow legs)
and uses the player's grids, so its sidecars are those of the player's `idle` and `walk`. Out come
`lib/assets/chicken/{idle,walk}.png` (white, `NpcKind::Chicken`) and, with `--colour brown`,
`lib/assets/hen/{idle,walk}.png` (brown, `NpcKind::Hen`), plus `lib/assets/{chicken,hen}/*.json`. In `idle` the
head goes down to peck the ground (8 poses); in `walk` go the player's (column 0 still and 8 strides).
`--cell <sheet> <row> <column> out.png` draws a single cell to look at it (5 s). It needs numpy and Pillow; it takes ~10 min per colour on 4 cores. It is drawn at the player's scale (`SCALE_RANGE` 1.1–1.3 of its sheet).

### Decoration of the open field

`lib/assets/field/` keeps the entities that fill the grass outside villages: mushrooms, two
patches of tall grass, a peat puddle with reeds, a fallen log (2 tiles), a burial mound
(2 tiles, 2 blocks), a collapsed wall, an old well, a grave with shield and spear, an abandoned cart
(2 tiles), a half-buried chest and a totem. They come from `vox_models.py` (the natural ones) and
`vox_buildings.py` (ruins and objects) with the field pieces of `vox_prefabs.py` (`toadstool`,
`grass_tuft`, `reed`, `puddle`, `log_long`, `root_plate`, `turf_block`, `wheel`, `spear`,
`chest`, `totem`…). They are placed by the families `meadow`, `barrow`, `ruins` and `cart` of
`wfc.json`, with a multiplier in `settlements.json` → `wilderness.weights` (the village zones
do not list them, so they never come out inside one). Only the tall grass carries `drawUnderPlayer` and collision 0.

### Decoration of the earth ground

`lib/assets/barren/` keeps the entities that only grow on the `ground` surface (bare
earth): an ore vein (iron and amber), a heap of bones, a cairn of slabs, a menhir (2 blocks),
a barrow entrance (2 tiles, it blocks), a ruined forge, a digging pit with a pickaxe, a dry
thistle, a rusty chain and a helmet over a skull, a dead tree (2 blocks), a split
stump, dry scrub, dry grass (two), rubble, the spears of a battle, a burrow and a post with an
ox skull (2 blocks), in dead wood (`dead` of the trunks, colour `DEADWOOD`). They come from
`vox_models.py` (bones, thistle, dead wood and dry grass) and
`vox_buildings.py` (the rest) with the ground pieces of `vox_prefabs.py` (`bone`, `rib`,
`skull`, `helmet`, `link`, `pickaxe`, `thistle`, `vein`, `flat_stone`, `menhir`, `ash`, `pit`…).
Their blueprint asks for `"surfaces": ["ground"]`, and they are placed by the families `thistle`, `remains`,
`outcrop`, `diggings`, `barrow_entrance`, `deadwood` and `debris` of `wfc.json`, with a multiplier
in `settlements.json` → `wilderness.weights`. With the current weights an earth tile
carries an entity 28 % of the time. All of them
have a collision except the rusty chain and the dry grass, which carry `drawUnderPlayer` and
collision 0.

### Animated entities

`lib/assets/animated/` keeps the entities the game animates in real time: a torch on a post,
an iron brazier, a hanging lantern, a swarm of flies (over a puddle on grass, bones on
earth or dead fish on sand), a geyser (earth only), leaf litter that receives falling leaves (grass)
and ritual candles on an altar slab. The model (`vox_buildings.py`) carries only what is
still —the post with its cup of embers, the bowl, the arm with the hook, the candles with their wick,
the sinter cone with its pool—; the flames, the lantern, the flies, the steam, the water and the leaves
are drawn by the client (`src/effects/emitters.rs`) by `"effect"` in the blueprint (`torch`,
`brazier`, `lantern`, `flies`, `geyser`, `leaves`, `candles`). The anchors of each effect are
written next to each model and repeated in `emitters.rs`: when one moves, so does the other.
`"light"` (1 by default, a campfire's; up to 7) says how much a burning entity lights its surroundings
(`torch`, `brazier`, `lantern`, `candles` and `fire`): the reach and brightness of its light at night.
New pieces: `torch_cup`, `bowl`, `rod`, `candle*`, `wax`, `sinter*`, `hot_pool`, `fish_flat`;
colours `WAX`, `SINTER`, `HOT_WATER`. They are placed by the families `lights` and `flies` of
`wfc.json` (plus `geyser`, `leaf_emitter`, `ritual_candles`), in `wilderness.weights` and in the
village zones (centre, market, workshops, edge and verge for the lights).

## 7. Cost

Zero. The clay route calls no image model. Neither does the post-processing: adjusting strength,
tone or joints is done over the render or over the pipeline's constants.

## Tundra (snow)

The biome `tundra` (`data/biomes.json`, `"snowy": true`) uses three snow blocks (`assets/snow/block*`, class `Snow` of `terrain_clay.py`) instead of grass, and its roads are the sixteen `assets/snowpath/block_*` (`SnowPath`): the terrain deals them out tile by tile (`SNOW_LOOKS` in `src/terrain/terrain_view_appearance.rs`, `snow_path()` in `terrain_view_blocks.rs`). Its pines, bushes, rocks and snowdrifts come from `vox_models.py` (`tundra_*`, `assets/tundra/`) with the `snow` variants of the leaves and the pieces `rock_s_snow`, `rock_l_snow` and `snow_drift`.

The frozen lakes are terrain: `WorldBiomes::frozen` (the patches `LAKES`, a share of the snowy columns) turns the grass into `TerrainMaterial::Ice` when placing the chunk (`world/placement_task.rs`, outside villages). Ice can be walked on and admits no entities, and the player keeps a fifth of their grip (the `grip` of the material, in the engine) when speeding up and braking, so they slide. Its block is `assets/ice/block*` (`IceBlock`).

Ambient snow: `AmbientKind::Snow` (`src/effects/ambient.rs`) falls over the snowy biomes at any hour. Footsteps: `Footing::Snow` (grass, roads and stairs of a snowy biome) with `walk-snow` / `run-snow` (`music/*.strudel`, `tools/sound-export`).
