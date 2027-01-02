# Guide to the first steps

What someone who has just landed is told, in seventeen steps: look at the ship, pick things up until they are worth an axe, sell them, buy an axe, buy a pickaxe, mine the stone, cut the logs and gather the grass a compass costs, build it, gather what the first defence costs, build it, see how it is upgraded, stand the first horde and, with time already running, gather the logs and grass of a clock, build it, open it and close it (the last step: the guide ends with it). They are pure rules; the client ([`src/guide`](../../../../src/guide/mod.md)) gathers the facts and shows them.

- **It moves on by itself.** `Guide::follow` receives what the player has already done (`GuideFacts`) and skips every step already met. What is done in another order counts (whoever already has an axe does not have to sell) and it never goes back.
- **Time waits** (`Guide::freezes_time`): the world is born at the start of dawn and the clock does not move until the horde step is reached (or `GUIDE_WAITS`); then it runs and the horde comes out at the next change of phase.
- **The first horde waits** (`Guide::holds_raids`) until the last step, or `GUIDE_WAITS` ticks (six minutes) when the player goes their own way.
- **Texts** in `guide.<key>` of both catalogs; a test checks it.
- **The mechanism is the engine's** ([`iso_engine_core::guide`](https://github.com/alexsantos-eth/iso-engine/blob/main/crates/iso-engine-core/src/guide/mod.md)): `Guide::follow` goes through the steps with its `GuideProgress`, and `Lessons` is its set of what was learnt.
- **Lessons** (`Lesson`, `Lessons`): the fourteen controls that are taught, in the order they are taught. `Lessons::next` gives the first one not yet learnt among those that can be taught now; the client decides which and marks them with `learn`. Texts in `guide.touch.<key>` (fingers) and `guide.keys.<key>` (keyboard, with `%{key}`). `Upgrades` is not taught with the glove: its text is the note shown over the upgrades dialog until the player picks the first one.
- **Saving** in `systems.guide` (`GUIDE_PART`): the step, how long the horde has waited and the lessons learnt by name (`learnt`; without it, none).

## Public API

### `steps.rs`

- [`GuideStep`](steps.rs), [`GUIDE_STEPS`](steps.rs) — The steps, in order, and the key of their text (`key`).
- [`GuideFacts`](steps.rs) — What the player has done so far, as the game sees it.
- [`Guide`](steps.rs) — How far the player is in the guide; it only goes on, never back.
- [`GUIDE_WAITS`](steps.rs) — Ticks after which the first raid comes however far the player has got.

### `lessons.rs`

- [`Lesson`](lessons.rs), [`LESSONS`](lessons.rs) — Each gesture and its order; `key` is the key of its text.
- [`Lessons`](lessons.rs) — The lessons a player has already learnt.

### `part.rs`

- [`with_guide`](part.rs), [`saved_guide`](part.rs), [`GUIDE_PART`](part.rs), [`GUIDE_PART_VERSION`](part.rs) — Its part of the save.
