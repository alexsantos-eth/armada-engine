# NPC

This client domain animates the characters of `iso::npc` with the sheets of the player's monkey. Each character keeps the same animation books as the player (`PlayerAnimation`: smooth turning between the sixteen facings, walk cycle by distance, resting dance by time), fed with what a character does: walking (on stairs too), standing, hauling itself up a block and falling off one. From the player's sheets it uses `walk`, `idle`, `climb` and the falling pose of `jump`; never `swim` or `flip`.

It decides nothing about the wandering: `iso::npc` is the authority. Queuing its sprites (`Game::collect_npcs`, in `src/game/scene.rs`) needs the atlas and the baked shadows, so it lives with the rest of the scene and draws each character like the player: its shadow on the ground, the pose, the shadows that fall on it and its reflection. That part is checked by looking, with a scripted run over the procedural world (`armada-visual-check`, village of `(267, 204)`).

Characters only exist in the streamed world (`Game::streams`): neither the editor nor a `blank` scene have them.

Each character is drawn with its look (`iso::npc::npc_look`): the size scales the sprite's ink around the feet and the shadow on the ground, and the tint multiplies the drawing (`SpriteDraw::tinted_by`), also under baked shadows. The reflection in the water takes the size but not the tint.

## Public API

### `npc_view.rs`

#### Functions and methods

- [`npc_moment`](npc_view.rs) — What a frame of `npc` is to the player's animation: walking or resting on the ground, hauling up a ledge or falling off a block; never a jump of its own, a swim or a run.
  - Signature: `pub fn npc_moment(npc: &Npc, moved: f64, elapsed_ms: f64) -> PlayerMoment {`

- [`npc_sheets`](npc_view.rs) — The sheets a character is drawn from: the walk, the idle and the climb ones, and the jump sheet.
  - Signature: `pub fn npc_sheets(sheets: PlayerSheets) -> PlayerSheets {`

- [`NpcViews::begin`](npc_view.rs) — Marks every view unseen; the ones not drawn before [`NpcViews::finish`] are dropped.
  - Signature: `pub fn begin(&mut self) {`

- [`NpcViews::advance`](npc_view.rs) — Takes one frame of `npc`, drawn at `at`, into account and answers with its pose.
  - Signature: `pub fn advance( &mut self, npc: &Npc, at: GridPoint, elapsed_ms: f64, sheets: PlayerSheets, ) -> PlayerPose {`

- [`NpcViews::finish`](npc_view.rs) — Drops the view of whoever was not drawn since [`NpcViews::begin`].
  - Signature: `pub fn finish(&mut self) {`

- [`coat_color`](npc_view.rs) — The colour a character's artwork is multiplied by, from its coat as `0xRRGGBB`.
  - Signature: `pub fn coat_color(tint: u32) -> macroquad::color::Color {`

- [`scaled_shadow`](npc_view.rs) — The ground shadow of a character `scale` times the player's size: as wide and as deep as its body.
  - Signature: `pub fn scaled_shadow(shadow: PlayerShadow, scale: f64) -> PlayerShadow {`
- [`hop_phase`](npc_view.rs) — Which of the five jump phases a hop is in, `at` of the way through it (`0` takes off, `1` lands).
  - Signature: `pub fn hop_phase(at: f64) -> PlayerJumpPhase {`

#### Types

- [`NpcViews`](npc_view.rs) — The animation of every character drawn lately, by id.
