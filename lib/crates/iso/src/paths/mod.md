# Paths

This domain solves deterministic routes over the grid. It exposes the structures and the search needed to cross the world without knowing the scene, the controls or the renderer.

Costs, neighbourhoods and what can be walked must be declared as data or explicit dependencies. A computed route must be reproducible for the same inputs and must not change the world's state while it is asked for.

It neither animates characters nor decides what the player intends; those consumers read the resulting route from their own domains.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `astar.rs`

#### Functions and methods

- [`find_path`](astar.rs) — Find a cheapest side-neighbour path inside an inclusive rectangle.
  - Signature: `pub fn find_path<G, C, H>( area: WorldRect, starts: &[WorldCoord], mut is_goal: G, mut cost: C, mut heuristic: H, ) -> Option<Vec<WorldCoord>> where G: FnMut(WorldCoord) -> bool, C: FnMut(WorldCoord, WorldCoord) -> f64, H: FnMut(WorldCoord) -> f64, {`

#### Constants

- [`PATH_STEPS`](astar.rs) — Side neighbours in the same order as the game contract: +x, +y, -x, -y.
  - Declaration: `pub const PATH_STEPS: [WorldCoord; 4] = [ WorldCoord { x: 1, y: 0 }, WorldCoord { x: 0, y: 1 }, WorldCoord { x: -1, y: 0 }, WorldCoord { x: 0, y: -1 }, ];`

### `roads.rs`

#### Functions and methods

- [`new`](roads.rs) — Creates a structure connector with all of its candidate access cells.
  - Signature: `pub fn new(anchor: WorldCoord, access_cells: impl IntoIterator<Item = WorldCoord>) -> Self {`
- [`access_cells`](roads.rs) — Candidate cells that can become the structure's road entrance.
  - Signature: `pub fn access_cells(&self) -> &[WorldCoord] {`
- [`connect_roads`](roads.rs) — Lays a deterministic road tree between connectors, without crossing water, occupied tiles or steps above one block, and turns into stairs every block left one level over the road next to it. Every road already paved (a village's streets) enters the network from the start, so a building that already touches a street draws nothing.
  - Signature: `pub fn connect_roads(columns: &mut [TerrainColumn], connectors: &[RoadConnector], occupied: &[WorldCoord]) -> usize {`
- [`pave`](roads.rs) — Paves every land column `streets` marks, in column order, and lays the stairs of its climbs; returns how many it paved. Water and what cannot be walked stay as they were.
  - Signature: `pub fn pave(columns: &mut [TerrainColumn], streets: &[bool]) -> usize {`
- [`place_stairs`](roads.rs) — Turns into stairs every road block left one level over the road beside it, and returns how many it laid. The rule is `terrain::stairs_direction`, read over a snapshot of the road before any change, so a climb of several levels comes out the same in any walking order.
  - Signature: `pub fn place_stairs(columns: &mut [TerrainColumn]) -> usize {`
- [`level_widenings`](roads.rs) — Keeps of the main road's extra columns only those on level ground: the cell, the street cell it widens.
  - Signature: `pub fn level_widenings( columns: &[TerrainColumn], streets: &[bool], widenings: &[bool], ) -> Vec<bool> {`

#### Types

- [`RoadConnector`](roads.rs) — One structure that needs one of its free neighbouring cells connected to the road network.
  - Declaration: `pub struct RoadConnector { ... }`

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `astar.rs`

#### Internal functions

- [`eq`](astar.rs) — Equality by the cost/coordinate of the queue entry.
  - Signature: `fn eq(&self, other: &Self) -> bool {`

- [`partial_cmp`](astar.rs) — Partial order by cost for the queue (the reverse of the natural one).
  - Signature: `fn partial_cmp(&self, other: &Self) -> Option<Ordering> {`

- [`cmp`](astar.rs) — Total order by cost for the queue (the reverse of the natural one).
  - Signature: `fn cmp(&self, other: &Self) -> Ordering {`
