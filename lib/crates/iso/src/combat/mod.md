# Combat

The game's combat: hordes of clay enemies that rise from the ground around the player (survivor) and the defences they build (tower defence). It is all pure rules, deterministic per tick; the client ([`src/combat`](../../../../src/combat/mod.md)) only draws them, gives them sound and pays what they give. The numbers live in [`data/combat.json`](../../../../data/combat.json).

**How it plays.**

- **Hordes** (`waves.rs`). There is a horde only right at a change of the day's phase (`Sky::shift`): the warning sounds `WARNING_TICKS` (12 s) before the change and the horde comes out when it arrives; the first one waits for `FIRST_CALM` (75 s). Each one brings more enemies (`crowd_of`, 35% more at night), tougher (`toughness_of`), that hit harder (`fury_of`) and walk faster (`tempo_of`). Every fifth brings the king. No more than `ALIVE_MAX` stand at once; the rest wait their turn. Beating it gives coins (double with a beacon nearby) and the sparks fly to the player.
- **The first horde waits.** `Raids::hold` keeps the calm while a new player learns ([`iso::guide`](../guide/mod.md)); once released, `HELD_CALM` ticks remain and the horde waits for the next change of phase. Whoever reaches the horde step with their defence ready does not wait for the clock: `Raids::summon` warns at once and the horde starts when `WARNING_TICKS` ends.
- **Enemies** (`raider.rs`). `grunt` (normal), `runner` (fast and weak, from the 2nd), `brute` (slow and tough, from the 3rd) and `king`. They rise 7 to 10 columns from the player where there is a way, chase, and strike with a wind-up that can be dodged (`STRIKE_LANDS`). A blow squashes them (`HURT_TICKS`); the last one knocks them on their back in the direction of the blow (`FALL_THROW`, `FALL_TICKS`), and their experience pops out in up to seven sparks that fall around before they can be picked up (`HANG_TICKS`). Dazed, they do not strike.
- **Ailments** (`ailments.rs`). The same three for enemies and player (`Ailments`): **burn** (bites often and is short; water puts it out), **venom** (bites slowly for long, slows down and keeps wounds from closing) and **daze** (twists every step; it delays the player's blows and keeps an enemy from striking). Only one is shown: daze, venom, burn. After a daze there is a respite (`DAZE_STEADY`), and on the king it lasts a third. They never kill the player: they leave them at 1 life.
  - *Who gives them to the player* (`ail` in `combat.json`): the runner burns, the brute poisons and the king dazes.
  - *What gives them to enemies*: the flame, the fireballs, the trail of sparks and the brazier burn; "Bitter sap" and darts of level 2 and 3 poison; "Stun" and the amber spire of level 2 and 3 daze.
  - *What cures them*: fruit and the beacon's light.
- **Way** (`field.rs`). `ArenaMap` reads the terrain around the player and `FlowField` floods it from the prey (player, towers, beacon): every enemy walks down the same field, so a hundred cost the same as one. They do not cross water or jump more than one level.
- **The player** (`hero.rs`). Attacks on their own (`blows.rs`): stones at the nearest and, depending on the upgrades, fireballs that circle and burn. `winds_up` tells where the next stone is going so that the arm can wind up. While gathering (`HeroAt::busy`) they do not throw; the flame and the fireballs go on by themselves. Choosing an upgrade lets out a wave (`NOVA_RADIUS`) that pushes back those nearby. Each level offers three random upgrades (from a seeded [`RandomStream`](../../../../../engine/crates/iso-engine-core/src/random/mod.md), like the waves) out of fifteen, with five ranks. They heal on their own after a while without blows, or next to a beacon. "Keen eye" makes some of their blows hit much harder (`LandedHard`), and "Thorns" returns the blow to whoever hits them.
- **What acts by itself** (`powers.rs`). "Storm" drops a bolt on one of those nearby, which splashes the ones next to it (`STORM_RADIUS`); "Trail of sparks" burns whoever follows: every few steps a stretch is left (`Ember`) that lasts as long as its sparks in the air, less than a second and a half, and is not drawn; whoever crosses it burns.
- **The player's flame** (`wisp.rs`). It fights from the start: it winds up (`POISE_TICKS`), leaps on an enemy, bursts, sets it on fire and comes back, or chains more leaps depending on the rank of "Living flame". Each state is a `WispAct`; the client only draws it where `shown` says.
- **What flies** (`shots.rs`). Stones, darts and boulders go in an arc and slowly, so they can be seen coming (`ShotKind::speed`, `lob`). They follow their target; if it falls first, the stone hits whoever takes its place (`GRAZE_RADIUS`). Nobody shoots at an enemy that already has a shot coming that will knock it down (`unspoken`).
- **Defences** (`structures.rs`; what each one does, in `defences.rs`). With three levels: dart tower (fast, one target), barricade (the wall: it draws enemies and pricks them when they hit it), catapult (slow, area), brazier (a short cone of fire that leaves them burning), resin totem (slows) and amber spire (a bolt that jumps from one to another, with less damage each time). The beacon heals, doubles the loot and is where the player wakes up. They repair themselves between hordes. When built they are put together piece by piece (`BUILD_TICKS`, `RAISE_TICKS` when levelling up) and do not work until done; when they fire they recoil (`RECOIL_TICKS`). The ones that shoot (darts, catapult, brazier and spire) always face (`aim`) the enemy whose turn it is, also while reloading and from `LOOKOUT` tiles beyond their reach.
- **Fences, walls and gates** (`fences.rs`). They close a perimeter (`StructureKind::bars`): they shut their tile in the map enemies walk on, so these go around them when there is a gap and only break them when their way goes through them (`breaks_through`, `BAR_LURE`). A fence joins its neighbours by itself: `stand_on` looks at the four sides and `stood_blueprint` gives the matching entity (`fence_1_5` joins two sides). `JOINS` goes in the order the model turns (its +x is -y here). The gate follows the line of the fence, is made of stone when it touches a wall and has an open version; who opens it is up to the client, and for enemies it is always shut.
- **The ship** (`StructureKind::Ship`). The player's crashed ship, repaired where it fell; it is not in the build list (`goes_anywhere`). It is a shelter like the beacon (`shelters`): it heals, clears ailments, doubles the horde's coins and is where the player wakes up after falling. From level 2 it shoots darts, and at level 3 it poisons. It takes 2×2 (`side`): `Structure::at` is its centre, `cells` its tiles and `near` its closest point to whoever comes for it.
- **Mines**. They are stepped on: they neither block the way nor draw anyone (`StructureKind::tempts`). Loaded, they burst under the first enemy that steps on them, hit everyone around (`splash`) and load again by themselves (`cooldown`). The level 2 one leaves them burning and the level 3 one also dazes.
- **Helpers** (`helpers.rs`). They live in the hut (`StructureKind::Camp`), one more per level: the **slinger** throws stones at enemies, the **healer** closes wounds and clears the player's ailments (`mend`), and the **mason** goes to the nearest cracked defence and repairs it, also during the horde. Their body is a `PlayerState` moved by `step_player`: it walks, climbs, jumps, swims and bumps just like the player, with the others and with the player (`HelperGround`). They do not stick to the player: they stay where they are until the player is more than `FAR` columns away, take a while to notice (`REACTS`, each one longer than the last), go at `PACE` of their step along the way there is (`FlowField`), go around whoever is in front (`skirt`) or wait behind (`waits`), jump when stuck and stop at `STOPS`; if badly lost, they appear again a few columns from the player (`LOST`). Enemies neither see nor hurt them, there are never more than `HELPERS_MAX`, and they are not saved: they come out of the huts that stand.
- **Dismantling one's own**. The player can remove any defence with the button above it: they get back three quarters of everything spent on its levels (`refund`), on the ground.
- **Loot** (`loot` of each enemy in `combat.json`). When falling it may drop materials that come from no entity (horn, ember, moss heart, royal gem) and build the high levels; the `Loot` event says what and where, and the client leaves it on the ground.
- **Boons** (`boons.rs`). With the probability `boon`, it also leaves something that acts when touched: fruit heals wounds and ailments, the magnet calls every spark and the bomb hits everyone in sight. They stay for `BOON_TICKS` and fade away.
- **Falling** takes nothing away: the horde withdraws, it is repeated after a pause and the player wakes up at their nearest beacon (or where they fell).

**Difficulty.** Tuned with simulated games of 14 hordes: standing still without towers you fall between the 3rd and the 5th; with a level 1 camp you last until the 7th to 9th; with a level 3 one, all 14.

**Saving.** Its versioned part in `systems.combat` (`COMBAT_PART`): the current horde, level, experience, ranks and each structure with its life. Unspent levels are worked out on load. Enemies are not saved: on return, the horde starts again.

## Public API

### `ailments.rs`

- [`Ailment`](ailments.rs), [`AILMENTS`](ailments.rs) — The three ailments.
- [`Ailments`](ailments.rs) — The ones somebody carries: `catch`, `has`, `shown`, `strength`, `step` (what they bite in a tick), `sway`, `cure` and `clear`.

### `arena.rs`

- [`Combat`](arena.rs) — The whole battle. `step` advances one tick around `HeroAt`; `take_events` hands over what happened; `offer`/`choose` are the choice of upgrade; `build`, `raise`, `structure_at` and `retain_structures` are the defences; `orbit` says where each coconut is.
- [`CombatEvent`](arena.rs) — What happened in a tick, for the sounds, the clay that flies and the coins.
- [`Blow`](arena.rs) — What a blow was struck with (stone, dart, rock, fireball, flame, resin, wave, fire breath, lightning, thorns, bomb, mine); `is_the_players` says whether the player's sharp eye counts.
- [`ARENA_RADIUS`](arena.rs), [`RISE_RING`](arena.rs), [`TRAIL_LOST`](arena.rs) — The distances of the battle.

### `blows.rs` (`impl Combat`)

- [`orbit`](blows.rs), [`winds_up`](blows.rs) — Where each fireball is and which way the arm winds up.
- [`HERO_HAND`](blows.rs), [`TOWER_TOP`](blows.rs), [`ORBIT_RADIUS`](blows.rs), [`NOVA_RADIUS`](blows.rs) — Where each blow comes from and how far it reaches.

### `boons.rs`, `powers.rs`, `defences.rs` (`impl Combat`)

- [`Boon`](boons.rs), [`BoonKind`](boons.rs), [`BOONS`](boons.rs), [`leave_boon`](boons.rs), [`boons`](boons.rs), [`BOMB_RADIUS`](boons.rs) — The boons on the ground and how often each one comes up.
- [`Ember`](powers.rs), [`embers`](powers.rs), [`EMBERS_MAX`](powers.rs), [`STORM_RADIUS`](powers.rs) — The trail of sparks and the storm.
- [`SPIRE_TOP`](defences.rs), [`BOLT_LEAP`](defences.rs) — Where the spire's bolt comes from and how far it jumps.

### `wisp.rs`

- [`WispFighter`](wisp.rs), [`WispAct`](wisp.rs), [`WispSkill`](wisp.rs), [`WispCue`](wisp.rs) — The flame that fights: what it does, how strongly and what it announces. `recall` sends it home.

### `catalog.rs`

- [`parse_combat`](catalog.rs) — Parses `json` and checks it against the items and the entities it names.
- [`CombatCatalog`](catalog.rs) — `raider`, `structure`, `level`, `of_blueprint`, `refund` (what destroying it gives back; [`refund_of`](catalog.rs) for any cost, with the engine's `share_of`) and `teach_dismantling` (teaches it to the item catalog).
- [`RaiderKind`](catalog.rs) (`name` is the word the content and the texts use), [`StructureKind`](catalog.rs), [`Cost`](catalog.rs), [`times_affordable`](catalog.rs), [`price_of`](catalog.rs) — What there is, what it costs (three quarters with the mason's mallet in hand) and how many times it can be paid. `Cost` is the engine's `ItemAmount`, and `Inventory::covers` and `Inventory::pay` pay it.
- [`HelperKind`](catalog.rs), [`HELPER_KINDS`](catalog.rs) — The helpers' trades, in the order they arrive.
- [`Affliction`](catalog.rs) — The ailment an enemy's blow may leave: which one, how likely, how hard it bites and how long it lasts.
- [`Loot`](catalog.rs) — What a raider may leave on the ground when it falls.

### `fences.rs`

- [`Stand`](fences.rs), [`Combat::stand_on`](fences.rs) — Which sides a fence joins, whether it touches a wall and whether it is open.
- [`stood_blueprint`](fences.rs), [`stood_blueprints`](fences.rs), [`stands_as`](fences.rs) — The entity it is planted with, all the possible ones and whether one is of that kind.
- [`JOINS`](fences.rs) — The four sides a fence joins its neighbours by, a bit each, as the model turns: its +x is -y here.

### `field.rs`

- [`ArenaGround`](field.rs) — What combat asks of the world: the level of a tile, which tiles are occupied and, for whoever walks like the player, the column (`column_under`) and the bodies (`bodies_on`) of a tile.
- [`ArenaMap`](field.rs), [`FlowField`](field.rs) — The terrain as read (`slide` gives the step of whoever walks on it) and the flow field towards the prey.

### `helpers.rs`

- [`Helper`](helpers.rs), [`HelperAct`](helpers.rs) — A helper: who it is, from which hut, its body (`body`, the same as the player's: an engine `Walker` over the game's `TerrainMaterial`; with `at` and `level`) and what it does. `helpers` lists them.
- [`HELPERS_MAX`](helpers.rs), [`WORK_TICKS`](helpers.rs), [`WORK_LANDS`](helpers.rs) — How many fit and how long each job lasts.

### `hero.rs`

- [`Hero`](hero.rs) — Health, level, experience and ranks. `restored`, `learn`, `offer`, `pick`, `wound`, `mend` and the multipliers (`might`, `haste`, `reach`, `magnet`, `masonry`, `eye`, `thorns`, `toxin`, `stun`). `ails` are their ailments and `stride` what those do to their steps.
- [`Upgrade`](hero.rs), [`xp_for`](hero.rs) — The fifteen upgrades and what each level costs.

### `raider.rs`

- [`Raider`](raider.rs), [`RaiderAct`](raider.rs) — An enemy and what it does: rise, chase, strike or fall.

### `waves.rs`

- [`Raids`](waves.rs), [`RaidPhase`](waves.rs), [`RaidCue`](waves.rs) — The hordes' clock; `before` sets it ahead of one, `hurry` brings it forward and `summon` announces it now and launches it after the warning.
- [`lineup`](waves.rs) — Who comes in raid `wave`, the last to rise first: the crowd drawn by weight and the king in the middle.
- [`Muster`](waves.rs), [`muster_lineup`](waves.rs), `WAVE_MAX` — A raid called by hand (the editor's): wave, crowd (`None` leaves it to the wave) and which kinds come; `moved_wave`, `moved_crowd` and `toggled` keep it in range. `muster_lineup` ignores `from_wave` and puts the king in only when his kind is let in. `Raids::call` starts it now and `Raids::dismiss` quiets the raids; `Combat::call_raid` and `Combat::stand_down` also clear the raiders and shots that were on the field.

### `shots.rs`, `sparks.rs`, `structures.rs`, `part.rs`

- [`Shot`](shots.rs), [`Launch`](shots.rs) — What flies, following its target.
- [`Sparks`](sparks.rs) — The sparks of experience, with a magnet; when full, new ones merge with the nearest.
- [`Structure`](structures.rs) — A standing defence: level, health, cooldown, build-up (`works`), recoil (`kick`) and which way it faces (`face`).
- [`with_combat`](part.rs), [`saved_combat`](part.rs) — Its part of the save.
