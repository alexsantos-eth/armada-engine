# Building

What the player can build besides defences: floors, plants, workshops, decoration and houses. It is the content of `data/building.json` (`schemaVersion` 1), validated against the items and the entities on load. A test requires everything the editor (`/maker`) places to be on the list or be a defence; animals, the ship, mineral veins and flies are left out.

- **Shelves (`BuildGroup`).** The list goes in groups: `paths` (floors), `plants`, `workshops` (shop, smithy…), `decor` and `houses`. A group may ask for a building nearby (`needs`): decoration, a shop (`market_stall`); houses, a smithy (`smithy`). `has_needs` looks for it within `NEEDS_REACH` columns, and both the world's and the ones the player raised count.
- **Entries (`BuildEntry`).** An entry places an entity, with one or several looks (`Raised::Looks`: the sixteen shapes of leafy tree are a single row), changes the ground of a column (`Raised::Surface`) or makes a player tool on the spot (`Raised::Tool`: the compass and the clock of the `gadgets` shelf, which are not placed). All of them cost materials.
- **Where it fits.** `fits_by_hand` uses the editor's rule (`placement_by_hand`) with every chunk the footprint touches; `takes_surface` only accepts dry ground with nothing on it and of another material. `anchor_under` anchors something of any size with the player in the middle and holds it until they move away; `way_out` gives the nearest neighbouring tile they can leave to (better on the level and towards the camera, so that what is built does not cover them), and `is_off` says whether they have cleared all its tiles.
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
- [`BuildingCatalog`](catalog.rs) — The validated content of `data/building.json`.
- [`BuildGroup`](catalog.rs), [`BuildEntry`](catalog.rs), [`Raised`](catalog.rs) — A shelf, an entry (`look`, `looks`) and what it places.

### `plan.rs`

- [`has_needs`](plan.rs), [`NEEDS_REACH`](plan.rs) — Whether what a shelf asks for is nearby.
- [`anchor_under`](plan.rs), [`is_off`](plan.rs), [`way_out`](plan.rs), [`ANCHOR_HOLDS`](plan.rs) — Where it is anchored under the player, whether they have left it and which way they leave.
- [`in_the_way`](plan.rs) — The ids of what stands on the cells `blueprint` would cover anchored on `cell`.
- [`fits_by_hand`](plan.rs), [`takes_surface`](plan.rs) — Whether an entity fits (and at which level) or the ground can be changed.
