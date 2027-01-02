# Building

What the player can build besides defences: floors, plants, workshops, decoration and houses. It is the content of `data/building.json` (`schemaVersion` 1), validated against the items and the entities on load. A test requires everything the editor (`/maker`) places to be on the list or be a defence; animals, the ship, mineral veins and flies are left out.

The list (`BuildCatalog`), what is in hand and the way out (`Placing`) are those of the engine's [`building`](../../../../../engine/crates/iso-engine-core/src/building/mod.md); what there is to build and the ground it needs are the game's.

- **Shelves (`BuildGroup`).** The list goes in groups: `paths` (floors), `plants`, `workshops` (shop, smithy…), `decor` and `houses`. A group may ask for a building nearby (`needs`): decoration, a shop (`market_stall`); houses, a smithy (`smithy`). `has_needs` looks for it within `NEEDS_REACH` columns, and both the world's and the ones the player raised count.
- **Entries (`BuildEntry`).** An entry places an entity, with one or several looks (`Raised::Looks`: the sixteen shapes of leafy tree are a single row), changes the ground of a column (`Raised::Surface`) or makes a player tool on the spot (`Raised::Tool`: the compass and the clock of the `gadgets` shelf, which are not placed). All of them cost materials.
- **Where it fits.** `fits_by_hand` uses the editor's rule (`placement_by_hand`) with every chunk the footprint touches; `takes_surface` only accepts dry ground with nothing on it and of another material. `PLACING` is how it goes along with the player and how they get out: to the nearest neighbouring tile, better on the level and towards the camera (the smaller `x + y`), so that what is built does not cover them.
- **Dismantling.** `teach_dismantling` teaches the item catalog what each look gives back when dismantled: the same as a defence (`combat::refund_of`). Only what the player raised is dismantled (`Entity::is_built`); what could already be gathered (trees, rocks) keeps its rule.

The names are in the texts: `building.<id>` and `building.group.<id>.{name,about}`; what is missing nearby, in `build.needs.<blueprint>`.

## Format of `building.json`

```json
{
  "schemaVersion": 1,
  "groups": [
    { "id": "paths", "entries": [
      { "id": "road", "surface": "path", "cost": [{ "item": "stone", "amount": 2 }] }
    ] },
    { "id": "houses", "needs": "smithy", "entries": [
      { "id": "hut", "looks": ["hut", "hut_2"], "cost": [{ "item": "wood", "amount": 30 }] }
    ] }
  ]
}
```

## Public API

### `catalog.rs`

- [`parse_building`](catalog.rs) — Parses `json` and checks it against the items and the entities it names.
- [`teach_dismantling`](catalog.rs) — Has the items know what taking down each thing gives back.
- [`BuildingCatalog`](catalog.rs) — The validated content of `data/building.json`.
- [`BuildGroup`](catalog.rs), [`BuildEntry`](catalog.rs), [`Raised`](catalog.rs) — A shelf, an entry and what it places (`look`, `looks`).

### `plan.rs`

- [`has_needs`](plan.rs), [`NEEDS_REACH`](plan.rs) — Whether what a shelf asks for is nearby.
- [`PLACING`](plan.rs) — How what is being placed goes along with the player and which way they leave.
- [`in_the_way`](plan.rs) — The ids of what stands on the cells `blueprint` would cover anchored on `cell`.
- [`fits_by_hand`](plan.rs), [`takes_surface`](plan.rs) — Whether an entity fits (and at which level) or the ground can be changed.
