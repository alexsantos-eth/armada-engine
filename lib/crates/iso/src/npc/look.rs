use crate::ai::NpcKind;
use crate::random::RandomStream;

/// Salt that keeps the look's stream apart from the one a character wanders with.
const LOOK_SALT: u64 = 0x6c6f_6f6b;

/// How one character looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NpcLook {
    /// What its artwork is multiplied by, as `0xRRGGBB`.
    pub tint: u32,
    /// Its size as a share of its sheet's.
    pub scale: f64,
}

/// The look of the character `id` of `kind`: always the same for the same character.
pub fn npc_look(kind: NpcKind, id: u64) -> NpcLook {
    let rule = kind.look_rule();
    let (small, large) = rule.scale;
    let mut random = RandomStream::new(id ^ LOOK_SALT);
    let coat = ((random.roll() * rule.tints.len() as f64) as usize).min(rule.tints.len() - 1);
    NpcLook {
        tint: rule.tints[coat],
        scale: small + (large - small) * random.roll(),
    }
}

#[cfg(test)]
#[path = "look.test.rs"]
mod tests;
