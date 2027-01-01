# NPC

This domain holds the non-player characters: who is born in each chunk (by the rules of the `ai` domain), the wandering that moves them and the set of those alive. It reuses the player's ground (`iso::player::PlayerGround`, the engine's `actors::Ground`) to ask for columns and occupants, so a character sees the same world as the player.

A character goes from tile to tile (stairs and climbing are for a logic whose `NpcGait::climbs` is true), and how it reaches the next one is decided by the ground (`plan_npc_step`):

- **It walks** over dry ground on its same level, in the eight directions, without cutting a closed corner.
- **It goes up and down stairs**: only along the flight's axis, and it crosses it whole to the tile beyond (a step of two tiles), with the same steps and little hops as the player (`get_stairs_rise`, `get_stairs_hop`). It never stands still on a stair.
- **It climbs** a block exactly one level higher, straight ahead: it walks to the wall, hauls itself up with the player's curve (`get_climb_rise`/`get_climb_advance`, `PLAYER_CLIMB_TICKS`) and walks on to the centre.
- **It drops** to ground exactly one level lower, straight ahead: it walks past the edge (`NPC_DROP_EDGE`) and falls with the player's gravity.

It does not swim; a step of two blocks or more, water and solid things close its way, and it never goes farther than `NpcGait::leash` columns from the tile it was born on. The AI is a wandering: it rests for a while, picks an open neighbour (all eight, starting at a random one), strolls a few tiles that way and rests again. How much, at what pace and whether it hops, flees or goes sideways is set by the `NpcGait` of its logic (`ai` domain). Nobody enters the player's tile or one another character takes, crosses or is heading to.

Everything is deterministic: who is born comes from the seed, the chunk and its ground (`derive_seed` + `lattice_at`), and each character decides with its own stream (`RandomStream` seeded with its id, which is the key of its home tile). They only advance in the fixed step. **They are not saved**: when a chunk comes back, its characters are born again at home.

Each character also has a **look** (`npc_look(logic, id)`): a tint from its logic's palette and a size within its range. It comes from its id with a stream apart from the one it wanders with, so nothing is saved and it comes back looking the same.

Each catalog entity decides its logic with `"npc": "basic"` in `entities.json` (`NpcLogic`); without that key it has no NPC behaviour, and the WFC and placement ignore it. Each logic (`ai`) sets its pace (`NpcGait`), its body (`NpcLogic::body_size`), its look (`NpcLogic::look_rule`) and its birth rule; the step machinery of `wander.rs` is shared.

The **`basic`** logic (`ai/basic.rs`) is that of the crab and of future simple animals: it is born on the beach's dry sand (`basic::spawn`, up to `PER_CHUNK` per chunk, with its own stream, and its id carries `ID_BIT`), scuttles on a short leash, **neither climbs nor takes stairs** (it only treads ground of its level or one lower; it falls like anyone), turns round when halfway through a stroll it meets a higher block, water or its leash, and walks sideways: it looks across its path (`facing_for`), to the side it was already looking at, or towards the camera when both sides tie. Villagers were removed for now.

Which animal it is is decided by the entity's `id` (`NpcKind::of_entity`): `crab`, `rabbit` and `chicken` (the white hen and the brown one of the villages: they stroll through streets and gardens, stop to peck and flee from a player running next to them) are the ones that exist, and each brings its pace, body, look and birth rule (`basic::Animal`). The **rabbit** (`basic::rabbit`) is born on grass (up to 2 per chunk), wanders on a 5-tile leash, looks where it is going and, like the crab, neither climbs nor takes stairs; unlike it, **it does not go down a block either** (`NpcGait::drops` false), so any step closes its way. It takes small hops: on each step over flat ground, with probability `NpcHop::chance`, `step_npc` marks it as a hop (`NpcStep::hop`) and its feet rise `NpcHop::per_step` parabolas of `NpcHop::height` blocks (each little hop covers part of the tile; `Npc::hopping`, `NpcMotion::Hopping`). It is only for show: it lands on the tile it was going to, on the same level, and collision and planning do not see it. The view picks the phases of the hop (`hop_phase`) from the `jump` sheet.

Each character has a **body** (`Npc::body`): a square centred on its feet this tick, which follows it through every step, climb and fall, with the side and height of its class (`NpcLogic::body_size`: a low and wide shell for `basic`) scaled by its look. The player neither collides with them nor bounces: they go through, and it is the character that gives way. `Npcs::set_presser` gives the position and level of the player's feet, and the character whose body they touch (`NpcBody::pressed_by`, with `PLAYER_RADIUS`) and that is not halfway through a step takes a one-tile step the opposite way (`Npc::shove`, `away_step`). The sides of the bodies follow each animal's real size. Among themselves they keep apart by the tiles they claim.

It draws nothing and knows no sprites: the view lives in the client (`src/npc`).

## Public API

### `wander.rs`

#### Functions and methods

- [`Npc::new`](wander.rs) — A character of `kind` born on `home`, at `elevation`, resting for a first while drawn from its own stream.

- [`Npc::pose`](wander.rs) — Where its feet are now. A cell's centre is its integer pair, as for the player.

- [`Npc::position`](wander.rs) — Where it is on the ground now.

- [`Npc::render_pose`](wander.rs) — Where it is drawn at `alpha` of the way between the previous tick and this one; on crossing an edge the ground changes at once and the feet do not.

- [`Npc::target`](wander.rs) — The cell it is on its way to, when a step is in flight.

- [`Npc::claims`](wander.rs) — Whether it holds `cell`: it stands there, is on its way in, or is crossing it.

- [`Npc::climbing`](wander.rs) — How far into the pull over a ledge it is, or `None` when it is not on a wall.

- [`Npc::motion`](wander.rs) — What it does this tick: `Idle`, `Walking`, `Climbing` or `Falling`.

- [`NpcStep::span`](wander.rs) — Cells the step covers: two through a flight of stairs, one otherwise.

- [`get_npc_climb`](wander.rs) — A climb at `progress` of its whole step: share of the tile advanced, share of the block climbed and, while on the wall, how far into the haul it is.

- [`get_npc_fall`](wander.rs) — Blocks a body has fallen `ticks` ticks after it walked off an edge, a block at most.

- [`can_npc_stand`](wander.rs) — Whether a character can stand on `cell`: dry ground that is not a flight of stairs, with nothing solid on it.

- [`plan_npc_step`](wander.rs) — The step `npc` would take from its cell towards `heading`, or `None` when that way is closed.

- [`step_npc`](wander.rs) — One tick of `npc`: rest, or set off on a stroll.
- [`Npc::with_gait`](wander.rs) — The same character moving with `gait` instead of its logic's own.
  - Signature: `pub fn with_gait(mut self, gait: NpcGait) -> Self {`
- [`Npc::speed`](wander.rs) — Columns it advances per tick now: its gait's pace, or the bolt's while it is scared.
  - Signature: `pub fn speed(&self) -> f64 {`
- [`Npc::hopping`](wander.rs) — How far into the hop it is in the air on (`0` takes off, `1` lands), or `None` when it is not hopping.
  - Signature: `pub fn hopping(&self) -> Option<f64> {`
- [`facing_for`](wander.rs) — The way a character of `gait` faces while it heads for `heading`, having faced `before`.
  - Signature: `pub fn facing_for(gait: NpcGait, heading: (i32, i32), before: GridPoint) -> GridPoint {`

#### Constants

- [`NPC_SPEED`](wander.rs) — Reference walking pace, in columns per simulated second.
  - Declaration: `pub const NPC_SPEED: f64 = 1.2;`

- [`NPC_STEP`](wander.rs) — Columns a character advances per tick at the reference pace.
  - Declaration: `pub const NPC_STEP: f64 = NPC_SPEED / TICKS_PER_SECOND as f64;`




- [`NPC_BLOCKED_REST_TICKS`](wander.rs) — The rest a character takes when every way out of its cell is closed, in ticks.
  - Declaration: `pub const NPC_BLOCKED_REST_TICKS: i32 = 20;`

- [`NPC_CLIMB_APPROACH`](wander.rs) — Share of a cell a character walks up to the wall before it pulls itself onto a block.
  - Declaration: `pub const NPC_CLIMB_APPROACH: f64 = 0.3;`

- [`NPC_CLIMB_SETTLE`](wander.rs) — Share of a cell it walks on to the centre after the pull.
  - Declaration: `pub const NPC_CLIMB_SETTLE: f64 = 0.25;`

- [`NPC_DROP_EDGE`](wander.rs) — Share of the step at which a character walking off a block leaves its edge and falls.
  - Declaration: `pub const NPC_DROP_EDGE: f64 = 0.6;`

#### Types

- [`NpcMotion`](wander.rs) — What a character is doing, for whoever draws it.

- [`NpcMove`](wander.rs) — How a step reaches the next tile: `Walk`, `Stairs`, `Climb` or `Drop`.

- [`NpcStep`](wander.rs) — A step in progress: where to, of what kind and how many levels it gains.

- [`NpcPose`](wander.rs) — Where a character's feet are: its point of the grid, the level of the ground or the tread under it.

- [`Npc`](wander.rs) — A character: its home, the tile it stands on, its level, the step in progress, which way it faces, how much rest it has left and how many steps it has settled (`footfalls`, which the client hears as footsteps).

### `body.rs`

#### Functions and methods

- [`Npc::body`](body.rs) — Its body this tick: a square centred on its feet, scaled by its look, that follows it through every step.


- [`NpcBody::covers`](body.rs) — Whether its square reaches into `cell`.


- [`Npcs::set_presser`](crowd.rs) — Tells the crowd where the player's body is and its feet's level (`None` when it does not push anybody).
- [`NpcBody::pressed_by`](body.rs) — Whether a player body at `point` with its feet at `feet` presses on it: their squares overlap.
  - Signature: `pub fn pressed_by(&self, point: GridPoint, feet: f64) -> bool {`

#### Constants


#### Types

- [`NpcBody`](body.rs) — Where a character's body is right now and how big it is.

### `spawn.rs`

#### Functions and methods

- [`spawn_npcs`](spawn.rs) — The characters born in `chunk`: for each `NpcLogic` the catalog declares (`"npc"` in `entities.json`), the ones its birth rule gives. The same seed, chunk, ground and catalog always give the same ones.
  - Signature: `pub fn spawn_npcs<G: PlayerGround>( seed: u64, chunk: ChunkCoord, ground: &G, in_village: impl Fn(i32, i32) -> bool, ) -> Vec<Npc> {`
- [`logics_in`](spawn.rs) — The NPC logics `catalog` uses, once each, in the order they first appear.
  - Signature: `pub fn logics_in(catalog: &EntityCatalog) -> Vec<NpcLogic> {`
- [`kinds_in`](spawn.rs) — The animals `catalog` declares: every entity with an `npc` logic whose id names one the game knows.
  - Signature: `pub fn kinds_in(catalog: &EntityCatalog) -> Vec<NpcKind> {`
- [`spawn_npcs_in`](spawn.rs) — [`spawn_npcs`] for a world with settlements: `in_village` says whether a column is inside one.
  - Signature: `pub fn spawn_npcs_in<G: PlayerGround>( seed: u64, chunk: ChunkCoord, ground: &G, catalog: &EntityCatalog, in_village: &dyn Fn(i32, i32) -> bool, ) -> Vec<Npc> {`

#### Constants





### `crowd.rs`

#### Functions and methods

- [`Npcs::sync`](crowd.rs) — Matches the crowd to the chunks in `live`: the characters at home in a chunk that left are dropped.
  - Signature: `pub fn sync( &mut self, live: &[ChunkCoord], mut spawn: impl FnMut(ChunkCoord) -> Vec<Npc>, ) -> bool {`

- [`Npcs::step`](crowd.rs) — Advances everybody `ticks` ticks, in id order; nobody enters the tile of `player` or that of another.
  - Signature: `pub fn step<G: PlayerGround>(&mut self, ground: &G, player: WorldCoord, ticks: u32) {`

- [`Npcs::iter`](crowd.rs) — Everybody, in id order.
  - Signature: `pub fn iter(&self) -> impl Iterator<Item = &Npc> {`

- [`Npcs::len`](crowd.rs) — How many characters are alive.
  - Signature: `pub fn len(&self) -> usize {`

- [`Npcs::is_empty`](crowd.rs) — Whether nobody is alive.
  - Signature: `pub fn is_empty(&self) -> bool {`
- [`Npcs::set_threat`](crowd.rs) — Tells the crowd where a running player is (`None` when nobody runs).
  - Signature: `pub fn set_threat(&mut self, threat: Option<WorldCoord>) {`

#### Types

- [`Npcs`](crowd.rs) — The characters of the chunks that are live, in the order of their ids.

### `look.rs`

#### Functions and methods

- [`npc_look`](look.rs) — The look of the character `id` of `kind`: always the same for the same character.
  - Signature: `pub fn npc_look(id: u64) -> NpcLook {`

#### Constants



#### Types

- [`NpcLook`](look.rs) — How one character looks.
