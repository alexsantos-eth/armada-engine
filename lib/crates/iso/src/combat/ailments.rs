use serde::Deserialize;

/// Ticks between two bites of a burn and of a venom.
pub const BURN_EVERY: u32 = 8;
pub const VENOM_EVERY: u32 = 12;
/// The share of its speed whoever carries a venom loses.
pub const VENOM_SLOWS: f64 = 0.2;
/// The share of its speed a dazed raider loses.
pub const DAZE_SLOWS: f64 = 0.6;
/// Ticks nothing can be dazed again once a daze is over.
pub const DAZE_STEADY: u32 = 70;
/// Radians a daze turns a step at most, and how much its sway advances a tick.
const DAZE_SWAY: (f64, f64) = (0.62, 0.3);
/// Ticks an ailment takes to come on and to wear off.
const AILMENT_EASE: f64 = 8.0;

/// What a blow can leave on whoever takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ailment {
    /// Bites often and is over soon; water puts it out.
    Burn,
    /// Bites slowly for long, slows and keeps wounds from closing.
    Venom,
    /// Turns every step aside.
    Daze,
}

/// Every ailment, the one that shows first at the end.
pub const AILMENTS: [Ailment; 3] = [Ailment::Burn, Ailment::Venom, Ailment::Daze];

impl Ailment {
    /// The key of its piece in the kit.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Burn => "burn",
            Self::Venom => "venom",
            Self::Daze => "daze",
        }
    }
}

/// One ailment on somebody.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Spell {
    /// Health each bite takes.
    bite: f64,
    /// Ticks it has been on and ticks it still has.
    gone: u32,
    left: u32,
}

/// The ailments somebody carries.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ailments {
    spells: [Spell; AILMENTS.len()],
    /// Ticks until it can be dazed again.
    steady: u32,
}

impl Ailments {
    /// Takes in `ailment` for `ticks`, `bite` health a bite; the hardest bite holds. Tells if it is new.
    pub fn catch(&mut self, ailment: Ailment, bite: f64, ticks: u32) -> bool {
        let daze = ailment == Ailment::Daze;
        if ticks == 0 || daze && self.steady > 0 {
            return false;
        }
        let spell = &mut self.spells[ailment as usize];
        let new = spell.left == 0;
        if new {
            spell.gone = 0;
        }
        if new || bite >= spell.bite {
            spell.bite = bite;
            spell.left = spell.left.max(ticks);
        }
        if daze {
            self.steady = ticks + DAZE_STEADY;
        }
        new
    }

    /// Whether it carries `ailment`.
    pub const fn has(&self, ailment: Ailment) -> bool {
        self.spells[ailment as usize].left > 0
    }

    /// The one that shows: a daze over a venom over a burn.
    pub fn shown(&self) -> Option<Ailment> {
        AILMENTS.into_iter().rev().find(|one| self.has(*one))
    }

    /// How strongly `ailment` is felt, from 0 to 1: it comes on and wears off little by little.
    pub fn strength(&self, ailment: Ailment) -> f64 {
        let spell = &self.spells[ailment as usize];
        let edge = f64::from(spell.gone.min(spell.left)) / AILMENT_EASE;
        if spell.left == 0 { 0.0 } else { edge.min(1.0) }
    }

    /// Lets a tick go by; tells the health the bites due on it take.
    pub fn step(&mut self) -> f64 {
        self.steady = self.steady.saturating_sub(1);
        let mut taken = 0.0;
        for ailment in AILMENTS {
            let spell = &mut self.spells[ailment as usize];
            if spell.left == 0 {
                continue;
            }
            spell.left -= 1;
            spell.gone += 1;
            let every = match ailment {
                Ailment::Burn => BURN_EVERY,
                Ailment::Venom => VENOM_EVERY,
                Ailment::Daze => continue,
            };
            if spell.gone.is_multiple_of(every) {
                taken += spell.bite;
            }
        }
        taken
    }

    /// Takes `ailment` away.
    pub fn cure(&mut self, ailment: Ailment) {
        self.spells[ailment as usize].left = 0;
    }

    /// Takes everything away; tells whether there was anything.
    pub fn clear(&mut self) -> bool {
        let any = self.shown().is_some();
        *self = Self::default();
        any
    }

    /// Radians a daze turns the next step, `0` without one; `seed` sets apart who sways.
    pub fn sway(&self, seed: f64) -> f64 {
        let gone = f64::from(self.spells[Ailment::Daze as usize].gone);
        let turn = (gone * DAZE_SWAY.1 + seed).sin() * DAZE_SWAY.0;
        turn * self.strength(Ailment::Daze)
    }
}

#[cfg(test)]
#[path = "ailments.test.rs"]
mod tests;
