use super::arena::Combat;
use super::catalog::CombatCatalog;
use super::hero::{Hero, Upgrade};
use super::structures::Structure;
use crate::grid::WorldCoord;

/// The key of the fight's part inside a save's `systems`.
pub const COMBAT_PART: &str = "combat";
/// The version of the combat part this engine writes and reads.
pub const COMBAT_PART_VERSION: u32 = 1;

#[derive(serde::Serialize, serde::Deserialize)]
struct RawStructure {
    x: i32,
    y: i32,
    ground: i32,
    blueprint: String,
    health: f64,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct RawPart {
    version: u32,
    wave: u32,
    level: u32,
    xp: u32,
    upgrades: Vec<(Upgrade, u8)>,
    structures: Vec<RawStructure>,
}

/// `systems` with the fight written into it: the player's level and upgrades, the raid to come, what stands.
pub fn with_combat(
    mut systems: serde_json::Value,
    combat: &Combat,
    catalog: &CombatCatalog,
) -> serde_json::Value {
    let part = RawPart {
        version: COMBAT_PART_VERSION,
        wave: combat.raids.wave,
        level: combat.hero.level,
        xp: combat.hero.xp,
        upgrades: combat.hero.ranks(),
        structures: combat
            .structures()
            .iter()
            .map(|one| RawStructure {
                x: one.cell.x,
                y: one.cell.y,
                ground: one.ground,
                blueprint: one.stats(catalog).blueprint.clone(),
                health: one.health,
            })
            .collect(),
    };
    let value = serde_json::to_value(part).unwrap_or(serde_json::Value::Null);
    if let Some(object) = systems.as_object_mut() {
        object.insert(COMBAT_PART.to_owned(), value);
        return systems;
    }
    serde_json::json!({ COMBAT_PART: value })
}

/// The fight a save's `systems` records, or `None` when it predates the part or has another version.
pub fn saved_combat(
    systems: &serde_json::Value,
    catalog: &CombatCatalog,
    seed: u64,
) -> Option<Combat> {
    let part: RawPart = serde_json::from_value(systems.get(COMBAT_PART)?.clone()).ok()?;
    if part.version != COMBAT_PART_VERSION {
        return None;
    }
    let structures = part
        .structures
        .iter()
        .filter_map(|raw| {
            let (kind, level) = catalog.of_blueprint(&raw.blueprint)?;
            let cell = WorldCoord { x: raw.x, y: raw.y };
            let mut one = Structure::built(catalog, kind, cell, raw.ground);
            one.level = level;
            one.rising = 0;
            one.health = raw.health.clamp(1.0, one.stats(catalog).health);
            Some(one)
        })
        .collect();
    Some(Combat::restored(
        seed,
        Hero::restored(part.level, part.xp, &part.upgrades),
        part.wave,
        structures,
    ))
}

#[cfg(test)]
#[path = "part.test.rs"]
mod tests;
