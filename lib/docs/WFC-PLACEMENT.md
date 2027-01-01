# Entity placement by Wave Function Collapse

`iso::entities::wfc` places the entities no biome claims (buildings, boathouses, bushes, runes, ground decoration, lights and emitters) with local coherence and full determinism. Trees are ruled by `iso::biomes`; the solver rules everything else and checks overlaps against what is already placed in the same `SpatialIndex`.

## Guarantees

- **Determinism from the seed.** The same seed and the same coordinates give the same world, whatever the order chunks are discovered in. The solver uses a stream derived with `derive_seed` and breaks ties with `lattice_at`; neither global randomness nor the order of a `HashMap` enters a decision.
- **Self-contained chunk.** The constraints come from the terrain (surface and elevation) and from the content's rules, never from the entities of neighbouring chunks. A chunk comes out the same alone as next to its neighbours, and nothing propagates across chunk borders.
- **No contradictions.** Leaving a column empty is always a possibility and is never removed, so the mosaic needs neither backtracking nor restarts.

## Decision model

1. Each column of the chunk opens with the set of blueprints whose footprint and surface admit it (whole footprint inside the chunk, uniform elevation on dry cells), plus leaving it empty.
2. On assigning a cell, the cells of its footprint are claimed: the possibilities of the other cells whose footprint touches the claimed one disappear, and so do those of the same blueprint within one Chebyshev cell (a gap of 1 between equals).
3. The undecided cell of lowest entropy is observed; the choice weighs each blueprint by its weight, plus `emptyWeight` for leaving it empty. Ties are broken by `lattice_at`.
4. Entities of several tiles (docks, long buildings) enter as anchors with their whole footprint, and the cells in between are claimed for the mosaic.

A village zone multiplies the weight of each blueprint in its columns (a `0` takes it out of the possibilities), and the `wilderness` profile rules outside every village; see [SETTLEMENT-ZONES.md](SETTLEMENT-ZONES.md). A village's buildings are not dealt by the solver: `iso::entities::lots` raises them on fixed lots and the solver only fills in.

## Content: `data/wfc.json` (`schemaVersion` 2)

```jsonc
{
  "schemaVersion": 2,
  "emptyWeight": 380.0,
  "weights": { "mead_hall_x": 1.2, "boathouse_x": 1.0, "bush": 4.0 },
  "families": { "mead_hall": ["mead_hall_x", "mead_hall_y"], "boathouse": ["boathouse_x", "boathouse_y"] },
  "maxPerChunk": { "mead_hall": 1, "stave_temple": 1, "watchtower": 2, "market_stall": 6 }
}
```

- `weights`: a finite, positive weight for each blueprint no biome claims. Blueprints claimed by biomes get no weight.
- `emptyWeight`: how much leaving the tile empty weighs; it sets the overall density.
- `families`: groups of blueprints that share a limit (for instance `mead_hall` joins `mead_hall_x` and `mead_hall_y`). A family cannot repeat a blueprint's id.
- `maxPerChunk`: limit per chunk, by blueprint or by family; finite and above zero.
- `clusters` (optional): clustering rules by name. Each one lists `members` (blueprints that grow in the same clusters), `scale` (cells per cycle of the noise: the size of the cluster), `threshold` (noise value from which the cell is inside a cluster, in `[0, 1]`), `inside` and `outside` (multipliers of the weight inside a cluster and between clusters). Members share a noise field, so bushes and grass come out in small mixed clusters instead of evenly spread.

`parse_wfc` validates the content against the entity catalog and the biomes with the same gates as `biomes.json`: finite and positive weights, cited blueprints that exist, known keys and a weight for each unclaimed blueprint, so that nothing is silently left out of the world. Surface and elevation live in the entity catalog and are not duplicated here.

## Integration

- `ChunkManager::set_wfc(WfcCatalog)` is called on start, before the first discovery, like `set_biomes` and `set_settlements`. It touches neither the streaming nor the save.
- `place_entities_with_content(columns, catalog, rules, PlacementContent { biomes, wfc, seed })` joins the passes over the same `SpatialIndex`: biomes first, village lots next and wfc last. Without a wfc catalog (`wfc: None`) what remains is the biome pass with the density roll, which is what the domain's tests exercise.
- Terrain, surfaces and elevation do not change, and neither does the save: a saved entity is a blueprint and a position.

## Cost

A 32 × 32 chunk has 1024 cells, and each one keeps a set of possibilities bounded by the catalog. One pass per chunk on discovery is cheap; before optimising anything, measure with `iso_engine::perf`.

## Outside the design

- Declarative neighbourhoods in the content (today only the gap of 1 between equals and the limits per family).
- Crossing chunks: a `maxPerChunk` limit does not know about villages that straddle two chunks.
