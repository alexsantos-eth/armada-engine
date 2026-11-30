//! The kinds of NPC logic: how a character moves, how big it is and where it is born.
//!
//! An entity of the catalog opts in with `"npc": "<logic>"` in `entities.json`; without that
//! key it has no NPC behaviour. The entity's id names the animal ([`NpcKind`]): it brings its
//! own [`NpcGait`], body, look and birth rule, while the stepping machinery in `wander.rs` is
//! shared.

pub mod basic;
pub mod kind;

pub use kind::*;
