# Plan: explorable planets with procedural biological diversity

> Status: **plan only**. There is no new code or asset behind this document. Nothing here is
> started until it is asked for; the first phase (more combinable prefabs) is the only one it would
> start with.

## Goal

That the game has explorable planets and that each one has its own biological diversity, without
having to design a new asset set by hand per planet and **without losing the current graphic
quality** (Blender clay finish, shader light, shadows, outline).

Today the world already looks good, but all the variety comes from a fixed catalog: `lib/data/biomes.json`
(`temperate_forest`, `taiga`, `autumn_forest`, `savanna`) deals out ready-made trees
(`tree`, `tree_2`, `tree_6`…) with weights. Another planet would need another catalog drawn. The
idea is that **each planet is a recipe over what already exists**.

## Principle

> The procedural side decides **what to combine**. The quality still comes from the pieces and the render.

Nothing is generated without being reviewed inside the game: the generator produces a batch in the Blender
pipeline, a person picks what is worth it, and only curated, already rendered sprites go into the game
(normal atlas). This avoids what sometimes happens in real time with an odd mix.

## How No Man's Sky does it (and what we take from it)

- **Creatures and plants by pieces.** Artists model interchangeable parts by hand (heads,
  legs, tails, leaves) on base skeletons. A seed picks which pieces are combined and with what
  proportions, and some rules avoid absurd combinations.
- **Palettes per planet.** Each planet takes its colour range from a list of curated palettes;
  that is why two planets with the same flora look very different.
- **Terrain by layers of noise.** The relief comes from noise (mountains, plateaus, caves) and the biome
  decides which pieces and colours to use.
- **Everything from a seed.** The planet is not saved: it is regenerated the same from its number.

**The difference with us:** they combine on the spot. We will bake the batch beforehand and keep
the good part, which suits a clay style where each sprite is reviewed better.

## What we already have (starting point)

- **Kit pieces:** shapes of `artifacts/vox/clay/vox_prefabs.py` (exported to `lib/assets/prefabs/*.glb`)
  (module of 28 voxels, 1 of air per side, flat palette without light). Families that already exist in
  several colours:
  - Leaves: `leaf_block`, `leaf_block_small`, `leaf_slab`, `leaf_cap`, `leaf_dome`, `leaf_drop`,
    `leaf_beam`, `leaf_column`, `leaf_tuft` in `green`, `dark`, `autumn`, `blossom`, `dry`.
  - Trunks and branches: `trunk`, `trunk_thin`, `trunk_thick`, `trunk_root`, `branch`, `branch_long`
    in `brown`, `birch`, `timber`, `char`, `dead`; also `palm_trunk`, `frond*`, `stump`, `log`.
  - Rock and mineral: `stone_block/half/small`, `flat_stone*`, `standing_stone*`, `menhir`, `rock_l/s`,
    `pebble_*`, `sinter*`, `ore_*`, `vein_*`.
  - Undergrowth: `grass_tuft*`, `flower_big_*`, `wildflower_*`, `toadstool_*`, `mushroom`, `reed`,
    `thistle*`, `sprout*`, `moss_patch`, `fruit`.
- **Assembly:** `artifacts/vox/clay/vox_models.py` builds each entity with those pieces (today by hand,
  one by one) and writes `parts.json` + `data.json` in `lib/assets/<type>/<name>/`.
- **Render:** `mesh_render.py` (clay meshes in Blender) → `sprite.png` + `normal.png`; `build-atlas.sh`
  packs it. The light comes from the scene's shader, not from the sprite.
- **Catalogs:** `lib/data/biomes.json` (which trees/plants per biome, with weights) and `entities.json`.
- **Harvesting:** `parts.json` + `vox_parts_pack.py` + `vox_debris.py` make each entity
  burst into its pieces; a generated entity has to go on meeting that contract.

This is just the base that is needed: well-made pieces, a single palette, and an assembler.
What is missing is (a) more variety of pieces and (b) going from manual assembly to one **with rules and
a seed**.

## Layers of the plan (from cheapest to dearest)

### 1. Palette and light per planet

The clay finish comes from Blender and the light from the game (`rendering::scene_material`, day phases in
`PhaseGrade`). Changing the colour ramp and the light gives another planet **without touching a single shape**:
purple leaves, amber water, a reddish sun.

- A **planet palette** maps the kit's materials (leaf, trunk, rock, earth, grass,
  water, sky) to other colours. It is applied when rendering (shapes carry palette colours, so
  a palette change does not force remodelling) or as a tint in the shader for the cheap part.
- A **planet grade** replaces or modulates that of the day phases: tone of the sun, ambient,
  fog, colour of the sky.
- Palettes are **curated** (a small list reviewed by hand, not random colours), as in NMS.
- Pending decision: baked (more quality, more atlas per planet) or by tint in the shader (no
  extra atlas, less control). Probably a tint for soft variations and baked for
  large changes.

### 2. Flora and rocks built from pieces, with rules and a seed

A **species generator** that replaces the manual assembly of `vox_models.py` for flora:

- **Skeleton** of the plant (trunk + branches) and **fillings** (leaf crown, fruits, flowers)
  combined with parameters: height, thickness, curvature, symmetry, number and angle of branches, which
  leaf family, whether it carries fruit or flower.
- **Compatibility rules** (which crown goes with which trunk, height limits per 1x1x2 footprint,
  that the model fits in the volume of its tile, that it leaves no floating pieces) to avoid
  absurd results, as in NMS.
- **Seed**: a species is `(family, seed)` and always comes out the same; a planet's batch is
  a list of seeds.
- The same for **rocks and crystals**: stacking and shifting `stone_*`, `rock_*`, `ore_*`,
  `sinter_*`, with leaning and cracking.
- The output is the same as today: sprite + `parts.json` + `data.json` (footprint), so the
  render, the atlas and harvesting by pieces do not change.

### 3. Mutations per biome

Modifiers applied to an already assembled species, chosen by the rules of the planet's
biome:

- scale and stretch (taller, flatter, wide crown);
- parts that **glow at night** (reusing the point light system and the emissive
  materials already in the campfire/lamps);
- thorns, horns, bulbs, exposed roots;
- rules per planet on **which combinations exist** (a planet without tall trees, another with only
  low flora and large mushrooms).

`lib/data/biomes.json` already deals entities by weight; the mutation would be added as data of the biome
(allowed families, range of parameters, palette, density), not as new code in the engine.

### 4. Bake offline and curate

The production flow of a planet:

1. Choose/define the planet's recipe (palette, grade, families, mutations, rules).
2. Generate a **batch** (e.g. 40–80 candidates) with numbered seeds.
3. Render them with the Blender pipeline (clay, `mesh_render.py`) and put together a **contact
   sheet** to see them side by side and in the game's light (the `armada-visual-check` skill already
   serves to see them in a scene).
4. **Pick by hand** which seeds are worth it and drop the others.
5. Only the chosen ones go in: sprite + normal + `data.json` + `parts.json` in `lib/assets/`, and the
   atlas and `entity-parts.json` are regenerated.

The chosen seed is recorded in the planet's catalog, so the result is
reproducible and anyone can regenerate the batch.

## First phase: widen the combinable prefabs

Before the generator more combinable material is needed; it is the most useful part on its own, because
it also improves the current world without planets. Each variant is added to `vox_prefabs.py` (at the end
of the palette when it carries a new colour: existing indices do not move) and respects the module of 28.

Proposed pieces:

- **Leaves:** with holes (light goes through), with notches, frayed/torn, with a serrated edge,
  hanging leaves, fan and spiral leaves, plume crowns.
- **Trunks:** misshapen, twisted, with a bump or knot, hollow, split, branching in a Y,
  with aerial roots, a two-strand trunk.
- **Branches:** curved, elbowed, with a shoot, with a thorn.
- **Fruits and flowers:** clusters, pods, bulbs, flowers with more petals, hanging flower.
- **Rocks and crystals:** basalt columns, leaning flakes, geodes, crystals in groups,
  small arches.
- **Undergrowth:** giant mushrooms, ferns, lianas, hanging vines, dry coral.

Acceptance criteria of each piece:

- it fits the module and looks good **in the five palettes** of the leaf/trunk kit;
- it combines with at least 3 existing pieces without leaving ugly gaps;
- it looks clean with the clay render and with the harvest outline;
- a test in a scene (`lib/scenes/<name>.json`) shows it in the PR.

## Phases and order

1. **New prefabs** (this is the one that would be done first): widen the kit with the pieces above and
   redo 2–3 current trees with them to check that they combine well.
2. **Palette/grade per planet:** a prototype with a second planet changing only colour and light.
3. **Flora generator by rules and seed:** one family (e.g. trees) from end to end,
   up to the atlas.
4. **Mutations per biome and rocks/crystals.**
5. **Terrain by layers of noise** per planet (today's world comes from WFC and biomes; see
   `WFC-PLACEMENT.md`): it fits later, once the flora already varies.
6. **Batch and curation process** turned into a repeatable command.

A short test before committing: two different planets made only with the current kits
(palette + combination rules), to see how much diversity comes out without new pieces.

## Risks and open questions

- **Atlas memory:** each baked species is a sprite; many planets with many sprites
  inflate the atlas (limits on phones). It has to be decided how many
  species per planet and whether they are loaded per planet.
- **Harvesting by pieces:** each new piece that is `collect` needs its debris sprite
  and icon (`vox_debris.py`, `ink-debris.py`); the test of packed entities fails when it is missing.
- **Baked palette vs. tint:** define the limit between both (layer 1).
- **Footprint and collision:** a generated species has to declare its footprint (`tiles`) and not
  stick out of it.
- **Fauna:** this plan covers flora, rocks and colour. Creatures by pieces (as in NMS) is separate
  work, on the animated models of the rabbit, crab and chicken.
- **Determinism:** the seed must give the same result in Python (generation) and in what the
  engine reads from the catalog; keep the seed in the data, do not depend on an RNG of the engine.
