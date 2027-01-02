use super::ailments::{Ailment, Ailments, VENOM_SLOWS};
use super::catalog::StructureKind;
use super::raider::turned;
use crate::projection::GridPoint;
use crate::random::RandomStream;
use crate::terrain::derive_seed;

/// Health a new player has.
pub const HERO_HEALTH: f64 = 100.0;
/// Ticks without a hit before the wounds start to close, and the health they give back a tick.
pub const MEND_AFTER: u32 = 100;
pub const MEND_STEP: f64 = 0.2;
/// Ticks after a blow in which no other lands.
pub const HERO_GRACE: u32 = 8;
/// The health an ailment always leaves the player.
const AILMENT_LEAVES: f64 = 1.0;
/// What a daze multiplies the time between the player's blows by.
const DAZE_DRAGS: f64 = 1.5;
/// How many upgrades a new level offers.
pub const OFFER_SIZE: usize = 3;
/// The highest level of each upgrade.
pub const UPGRADE_MAX: u8 = 5;

/// What a new level can give.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Upgrade {
    /// Stones thrown at the nearest raider; the one a player starts with.
    Sling,
    /// Balls of fire that circle the player.
    Orbit,
    /// The wisp bursts into heat around the player.
    Flame,
    /// More damage.
    Might,
    /// Faster blows.
    Haste,
    /// More health.
    Vigor,
    /// Softer hits.
    Bark,
    /// Sparks come from further away and stones fly longer.
    Reach,
    /// Towers hit harder.
    Mason,
    /// A blow now and then lands far harder.
    Eye,
    /// Whoever strikes the player is stung back.
    Thorns,
    /// Lightning falls on a raider close by every so often.
    Storm,
    /// Embers left behind on the way, which set fire to whoever steps on them.
    Trail,
    /// Stones dipped in bitter sap, which poison.
    Toxin,
    /// The player's blows daze now and then.
    Stun,
}

/// Every upgrade, in the order they are drawn from.
pub const UPGRADES: [Upgrade; 15] = [
    Upgrade::Sling,
    Upgrade::Orbit,
    Upgrade::Flame,
    Upgrade::Might,
    Upgrade::Haste,
    Upgrade::Vigor,
    Upgrade::Bark,
    Upgrade::Reach,
    Upgrade::Mason,
    Upgrade::Eye,
    Upgrade::Thorns,
    Upgrade::Storm,
    Upgrade::Trail,
    Upgrade::Toxin,
    Upgrade::Stun,
];

impl Upgrade {
    /// The key of its texts: `upgrade.<key>` and `upgrade.<key>.about`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Sling => "sling",
            Self::Orbit => "orbit",
            Self::Flame => "flame",
            Self::Might => "might",
            Self::Haste => "haste",
            Self::Vigor => "vigor",
            Self::Bark => "bark",
            Self::Reach => "reach",
            Self::Mason => "mason",
            Self::Eye => "eye",
            Self::Thorns => "thorns",
            Self::Storm => "storm",
            Self::Trail => "trail",
            Self::Toxin => "toxin",
            Self::Stun => "stun",
        }
    }
}

/// The player as a fighter: health, experience and the upgrades picked so far.
#[derive(Clone, Debug, PartialEq)]
pub struct Hero {
    pub health: f64,
    /// Ticks since the last blow.
    pub unhurt: u32,
    /// What burns, poisons or dazes it.
    pub ails: Ailments,
    pub level: u32,
    /// Experience gathered towards the next level.
    pub xp: u32,
    ranks: [u8; UPGRADES.len()],
    /// Levels reached whose upgrade is still to be picked.
    pending: u32,
}

impl Default for Hero {
    fn default() -> Self {
        let mut ranks = [0; UPGRADES.len()];
        ranks[Upgrade::Sling as usize] = 1;
        Self {
            health: HERO_HEALTH,
            unhurt: MEND_AFTER,
            ails: Ailments::default(),
            level: 1,
            xp: 0,
            ranks,
            pending: 0,
        }
    }
}

/// The experience a player of `level` needs for the next one.
pub const fn xp_for(level: u32) -> u32 {
    2 + level * 2 + level * level / 6
}

impl Hero {
    /// A player as a save remembers it: ranks held to their limits, levels not spent still to spend.
    pub fn restored(level: u32, xp: u32, ranks: &[(Upgrade, u8)]) -> Self {
        let mut hero = Self {
            level: level.max(1),
            xp,
            ..Self::default()
        };
        for &(upgrade, rank) in ranks {
            hero.ranks[upgrade as usize] = rank.min(UPGRADE_MAX);
        }
        hero.ranks[Upgrade::Sling as usize] = hero.rank(Upgrade::Sling).max(1);
        let picked: u32 = hero.ranks.iter().map(|rank| u32::from(*rank)).sum();
        hero.pending = hero.level.saturating_sub(picked);
        hero.health = hero.full_health();
        hero
    }

    /// How many times `upgrade` was picked.
    pub fn rank(&self, upgrade: Upgrade) -> u8 {
        self.ranks[upgrade as usize]
    }

    /// Every upgrade picked at least once, with its rank.
    pub fn ranks(&self) -> Vec<(Upgrade, u8)> {
        UPGRADES
            .into_iter()
            .map(|upgrade| (upgrade, self.rank(upgrade)))
            .filter(|(_, rank)| *rank > 0)
            .collect()
    }

    /// The most health it can have.
    pub fn full_health(&self) -> f64 {
        HERO_HEALTH + 25.0 * f64::from(self.rank(Upgrade::Vigor))
    }

    /// The share of its health it has left.
    pub fn share(&self) -> f64 {
        (self.health / self.full_health()).clamp(0.0, 1.0)
    }

    /// The share of the way to the next level.
    pub fn xp_share(&self) -> f64 {
        (f64::from(self.xp) / f64::from(xp_for(self.level))).clamp(0.0, 1.0)
    }

    /// What its blows are multiplied by.
    pub fn might(&self) -> f64 {
        1.0 + 0.2 * f64::from(self.rank(Upgrade::Might))
    }

    /// How much likelier a blow of its own is to be critical, from 0 to 1.
    pub fn eye(&self) -> f64 {
        0.08 * f64::from(self.rank(Upgrade::Eye))
    }

    /// The damage whoever strikes it takes back; `0` without thorns.
    pub fn thorns(&self) -> f64 {
        6.0 * f64::from(self.rank(Upgrade::Thorns)) * self.might()
    }

    /// What each bite of the venom on its stones takes; `0` without it.
    pub fn toxin(&self) -> f64 {
        0.8 * f64::from(self.rank(Upgrade::Toxin)) * self.might()
    }

    /// How likely a blow of its own is to daze, from 0 to 1, and for how many ticks.
    pub fn stun(&self) -> (f64, u32) {
        let rank = self.rank(Upgrade::Stun);
        (0.07 * f64::from(rank), 20 + 5 * u32::from(rank))
    }

    /// What the time between its blows is multiplied by; a daze slows them.
    pub fn haste(&self) -> f64 {
        let reeling = if self.ails.has(Ailment::Daze) {
            DAZE_DRAGS
        } else {
            1.0
        };
        0.88_f64.powi(i32::from(self.rank(Upgrade::Haste))) * reeling
    }

    /// Where its feet go when it means to walk `way`: a venom shortens the step and a daze turns it.
    pub fn stride(&self, way: GridPoint) -> GridPoint {
        let share = 1.0 - VENOM_SLOWS * self.ails.strength(Ailment::Venom);
        let way = turned(way, self.ails.sway(0.0));
        GridPoint {
            x: way.x * share,
            y: way.y * share,
        }
    }

    /// What its reach is multiplied by, for stones.
    pub fn reach(&self) -> f64 {
        1.0 + 0.1 * f64::from(self.rank(Upgrade::Reach))
    }

    /// How far the sparks come to it from, in columns.
    pub fn magnet(&self) -> f64 {
        2.0 * (1.0 + 0.4 * f64::from(self.rank(Upgrade::Reach)))
    }

    /// What the blows of a structure of `kind` are multiplied by.
    pub fn masonry(&self, kind: StructureKind) -> f64 {
        match kind {
            StructureKind::Beacon | StructureKind::Barricade => 1.0,
            _ => 1.0 + 0.25 * f64::from(self.rank(Upgrade::Mason)),
        }
    }

    /// Takes a blow of `damage` if the last one is over; tells what it really took off, if anything.
    pub fn wound(&mut self, damage: f64) -> Option<f64> {
        if self.unhurt < HERO_GRACE || self.health <= 0.0 {
            return None;
        }
        let taken = damage * 0.92_f64.powi(i32::from(self.rank(Upgrade::Bark)));
        self.health = (self.health - taken).max(0.0);
        self.unhurt = 0;
        Some(taken)
    }

    /// Gives back `amount` of health, up to the most it can have.
    pub fn mend(&mut self, amount: f64) {
        self.health = (self.health + amount).min(self.full_health());
    }

    /// Lets one tick go by: ailments bite but never kill, and wounds close after a while without a hit.
    pub fn age(&mut self) {
        self.unhurt = self.unhurt.saturating_add(1);
        let bitten = self.ails.step();
        if bitten > 0.0 {
            self.health = (self.health - bitten).max(self.health.min(AILMENT_LEAVES));
        }
        if self.unhurt > MEND_AFTER && self.ails.shown().is_none() {
            self.mend(MEND_STEP);
        }
    }

    /// Takes in `amount` of experience; tells how many levels it brought.
    pub fn learn(&mut self, amount: u32) -> u32 {
        self.xp += amount;
        let mut gained = 0;
        while self.xp >= xp_for(self.level) {
            self.xp -= xp_for(self.level);
            self.level += 1;
            gained += 1;
        }
        self.pending += gained;
        gained
    }

    /// The upgrades the level waiting to be spent offers; empty when none waits or none is left.
    pub fn offer(&self, seed: u64) -> Vec<Upgrade> {
        if self.pending == 0 {
            return Vec::new();
        }
        let spent = self.level - self.pending;
        let mut random = RandomStream::new(derive_seed(seed, &format!("offer:{spent}")));
        let mut open: Vec<Upgrade> = UPGRADES
            .into_iter()
            .filter(|upgrade| self.rank(*upgrade) < UPGRADE_MAX)
            .collect();
        let mut offered = Vec::new();
        while offered.len() < OFFER_SIZE && !open.is_empty() {
            let at = (random.roll() * open.len() as f64) as usize;
            offered.push(open.remove(at.min(open.len() - 1)));
        }
        offered
    }

    /// Spends a waiting level on `upgrade`; more health comes already filled.
    pub fn pick(&mut self, upgrade: Upgrade) -> bool {
        if self.pending == 0 || self.rank(upgrade) >= UPGRADE_MAX {
            return false;
        }
        self.pending -= 1;
        self.ranks[upgrade as usize] += 1;
        if upgrade == Upgrade::Vigor {
            self.mend(25.0);
        }
        true
    }

    /// Drops the levels still to be spent once there is nothing left to pick.
    pub fn forget_pending(&mut self) {
        self.pending = 0;
    }

    /// Whether a level waits for its upgrade.
    pub const fn is_choosing(&self) -> bool {
        self.pending > 0
    }
}

#[cfg(test)]
#[path = "hero.test.rs"]
mod tests;
