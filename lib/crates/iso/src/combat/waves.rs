use super::catalog::{CombatCatalog, RAIDER_KINDS, RaiderDef, RaiderKind};
use crate::random::RandomStream;
use crate::terrain::derive_seed;
use crate::time::Sky;

/// Ticks before the first raid may come: raids only come when a phase of the day changes.
pub const FIRST_CALM: u32 = 20 * 75;
/// Ticks before a phase change at which the warning of its raid sounds.
pub const WARNING_TICKS: u64 = 20 * 12;
/// Ticks of calm left once the raids that were held are let go.
pub const HELD_CALM: u32 = 20 * 30;
/// Every how many raids the king leads one.
pub const KING_EVERY: u32 = 5;
/// The most raiders on their feet at once, and the most a raid brings.
pub const ALIVE_MAX: usize = 26;
pub const RAID_MAX: u32 = 60;
/// How many more raiders a raid by night brings.
pub const NIGHT_CROWD: f64 = 1.35;
/// Ticks after which a raid with nobody left to come gives up, however many still stand.
pub const RAID_GIVES_UP: u32 = 20 * 150;

/// Where the raids are at.
#[derive(Clone, Debug, PartialEq)]
pub enum RaidPhase {
    /// Quiet for this many more ticks.
    Calm(u32),
    /// Raiders are coming: who is still to rise (the last one first), the ticks to the next, how long it has lasted.
    Raid {
        waiting: Vec<RaiderKind>,
        next: u32,
        lasted: u32,
    },
}

/// What the raids do in a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaidCue {
    Nothing,
    /// A raid is about to start.
    Warned,
    /// A raid starts; `king` when he leads it.
    Started {
        king: bool,
    },
    /// A raider of this kind has to rise.
    Rise(RaiderKind),
    /// Everybody fell or gave up.
    Cleared,
}

/// The raids: how many have come and when the next one does.
#[derive(Clone, Debug, PartialEq)]
pub struct Raids {
    /// The raid under way, or the next one while it is calm, from 1.
    pub wave: u32,
    pub phase: RaidPhase,
    /// The last phase change the raids saw, and the one they warned of.
    pub seen: Option<u64>,
    pub warned: Option<u64>,
    /// Whether the next calm tick starts the raid without waiting for a change.
    pub due: bool,
    /// Ticks left before a summoned raid starts, once its warning has sounded.
    pub lead: Option<u32>,
}

impl Default for Raids {
    fn default() -> Self {
        Self::before(1)
    }
}

/// How many raiders raid `wave` brings, the king aside.
pub fn crowd_of(wave: u32, night: bool) -> u32 {
    let day = f64::from(5 + wave * 3);
    let crowd = if night { day * NIGHT_CROWD } else { day };
    (crowd.round() as u32).min(RAID_MAX)
}

/// What raid `wave` multiplies the health of its raiders by.
pub fn toughness_of(wave: u32) -> f64 {
    let past = f64::from(wave.saturating_sub(1));
    1.0 + 0.1 * past + 0.006 * past * past
}

/// What raid `wave` multiplies the blows of its raiders by.
pub fn fury_of(wave: u32) -> f64 {
    1.0 + 0.05 * f64::from(wave.saturating_sub(1))
}

/// What raid `wave` multiplies the speed of its raiders by.
pub fn tempo_of(wave: u32) -> f64 {
    (1.0 + 0.018 * f64::from(wave.saturating_sub(1))).min(1.35)
}

/// Ticks between two raiders of raid `wave`.
pub fn pace_of(wave: u32) -> u32 {
    24_u32.saturating_sub(wave).max(9)
}

/// Whether the king leads raid `wave`.
pub const fn has_king(wave: u32) -> bool {
    wave > 0 && wave.is_multiple_of(KING_EVERY)
}

/// The highest raid a hand can call.
pub const WAVE_MAX: u32 = 99;

/// A raid called by hand: which one it is, how big it is and who comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Muster {
    pub wave: u32,
    /// How many raiders come, the king aside; `None` leaves it to the wave.
    pub crowd: Option<u32>,
    /// Which of `RAIDER_KINDS` come, in the same order.
    pub kinds: [bool; RAIDER_KINDS.len()],
}

impl Default for Muster {
    fn default() -> Self {
        Self {
            wave: 1,
            crowd: None,
            kinds: [true; RAIDER_KINDS.len()],
        }
    }
}

impl Muster {
    /// The same raid `steps` waves on (or back), kept between the first and `WAVE_MAX`.
    pub fn moved_wave(self, steps: i32) -> Self {
        let wave = (i64::from(self.wave) + i64::from(steps)).clamp(1, i64::from(WAVE_MAX));
        Self {
            wave: wave as u32,
            ..self
        }
    }

    /// The same raid with `steps` more raiders (or fewer), kept between none and `RAID_MAX`.
    pub fn moved_crowd(self, steps: i32, night: bool) -> Self {
        let crowd =
            (i64::from(self.crowd_for(night)) + i64::from(steps)).clamp(0, i64::from(RAID_MAX));
        Self {
            crowd: Some(crowd as u32),
            ..self
        }
    }

    /// The same raid with `kind` let in or kept out.
    pub fn toggled(self, kind: RaiderKind) -> Self {
        let mut kinds = self.kinds;
        if let Some(at) = RAIDER_KINDS.iter().position(|one| *one == kind) {
            kinds[at] = !kinds[at];
        }
        Self { kinds, ..self }
    }

    /// Whether `kind` comes.
    pub fn allows(&self, kind: RaiderKind) -> bool {
        RAIDER_KINDS
            .iter()
            .position(|one| *one == kind)
            .is_some_and(|at| self.kinds[at])
    }

    /// How many raiders come, the king aside.
    pub fn crowd_for(&self, night: bool) -> u32 {
        self.crowd.unwrap_or_else(|| crowd_of(self.wave, night))
    }
}

/// Draws `count` raiders out of `open` by weight, the last to rise first.
fn draw_crowd(open: &[&RaiderDef], count: u32, random: &mut RandomStream) -> Vec<RaiderKind> {
    let total: u32 = open.iter().map(|def| def.weight).sum();
    let mut crowd = Vec::new();
    if total == 0 {
        return crowd;
    }
    for _ in 0..count {
        let mut left = (random.roll() * f64::from(total)) as u32;
        for def in open {
            if left < def.weight {
                crowd.push(def.id);
                break;
            }
            left -= def.weight;
        }
    }
    crowd
}

/// Who comes in raid `wave`, the last to rise first: the crowd drawn by weight and the king in the middle.
pub fn lineup(catalog: &CombatCatalog, wave: u32, night: bool, seed: u64) -> Vec<RaiderKind> {
    let mut random = RandomStream::new(derive_seed(seed, &format!("raid:{wave}")));
    let open: Vec<_> = catalog
        .raiders()
        .iter()
        .filter(|def| def.weight > 0 && def.from_wave <= wave)
        .collect();
    let mut crowd = draw_crowd(&open, crowd_of(wave, night), &mut random);
    if has_king(wave) {
        crowd.insert(crowd.len() / 2, RaiderKind::King);
    }
    crowd
}

/// Who comes in a raid called by hand: the chosen kinds at any wave, and the king only when let in.
pub fn muster_lineup(
    catalog: &CombatCatalog,
    muster: &Muster,
    night: bool,
    seed: u64,
) -> Vec<RaiderKind> {
    let mut random = RandomStream::new(derive_seed(seed, &format!("raid:{}", muster.wave)));
    let open: Vec<_> = catalog
        .raiders()
        .iter()
        .filter(|def| def.weight > 0 && muster.allows(def.id))
        .collect();
    let mut crowd = draw_crowd(&open, muster.crowd_for(night), &mut random);
    if muster.allows(RaiderKind::King) {
        crowd.insert(crowd.len() / 2, RaiderKind::King);
    }
    crowd
}

impl Raids {
    /// The calm before raid `wave`.
    pub fn before(wave: u32) -> Self {
        Self {
            wave: wave.max(1),
            phase: RaidPhase::Calm(FIRST_CALM),
            seen: None,
            warned: None,
            due: false,
            lead: None,
        }
    }

    /// Whether raiders are coming.
    pub const fn raging(&self) -> bool {
        matches!(self.phase, RaidPhase::Raid { .. })
    }

    /// Holds the calm a while before the next raid, so it never comes while this is called every tick.
    pub fn hold(&mut self) {
        if let RaidPhase::Calm(left) = &mut self.phase {
            *left = (*left).max(HELD_CALM);
        }
    }

    /// Starts raid `wave` now with `waiting` in line, whatever the sky says.
    pub fn call(&mut self, wave: u32, waiting: Vec<RaiderKind>) {
        self.wave = wave.max(1);
        self.due = false;
        self.lead = None;
        self.phase = RaidPhase::Raid {
            waiting,
            next: 1,
            lasted: 0,
        };
    }

    /// Calls the raid off: quiet for a long while.
    pub fn dismiss(&mut self) {
        self.lead = None;
        self.phase = RaidPhase::Calm(HELD_CALM);
    }

    /// Ends the calm at once: the raid starts on the next tick.
    pub fn hurry(&mut self) {
        if let RaidPhase::Calm(left) = &mut self.phase {
            *left = 0;
            self.due = true;
        }
    }

    /// Warns of the raid now and starts it once the warning time is over, whatever the sky says.
    pub fn summon(&mut self) {
        if let RaidPhase::Calm(left) = &mut self.phase
            && self.lead.is_none()
        {
            *left = 0;
            self.lead = Some(WARNING_TICKS as u32 + 1);
        }
    }

    /// Puts a raider back in the line, after losing the player's trail.
    pub fn requeue(&mut self, kind: RaiderKind) {
        if let RaidPhase::Raid { waiting, .. } = &mut self.phase {
            waiting.push(kind);
        }
    }

    /// One tick of the raids with `alive` raiders on their feet.
    pub fn step(
        &mut self,
        catalog: &CombatCatalog,
        alive: usize,
        night: bool,
        seed: u64,
        sky: Sky,
    ) -> RaidCue {
        let changed = self.seen.is_some_and(|seen| seen != sky.shift);
        self.seen = Some(sky.shift);
        match &mut self.phase {
            RaidPhase::Calm(left) => {
                *left = left.saturating_sub(1);
                if *left > 0 {
                    return RaidCue::Nothing;
                }
                if let Some(lead) = self.lead.as_mut() {
                    *lead = lead.saturating_sub(1);
                    if *lead as u64 == WARNING_TICKS {
                        self.warned = Some(sky.shift + 1);
                        return RaidCue::Warned;
                    }
                    if *lead > 0 {
                        return RaidCue::Nothing;
                    }
                    self.lead = None;
                    self.due = true;
                }
                if !(self.due || changed) {
                    let next = sky.shift + 1;
                    if sky.to_change <= WARNING_TICKS && self.warned != Some(next) {
                        self.warned = Some(next);
                        return RaidCue::Warned;
                    }
                    return RaidCue::Nothing;
                }
                self.due = false;
                self.phase = RaidPhase::Raid {
                    waiting: lineup(catalog, self.wave, night, seed),
                    next: 1,
                    lasted: 0,
                };
                RaidCue::Started {
                    king: has_king(self.wave),
                }
            }
            RaidPhase::Raid {
                waiting,
                next,
                lasted,
            } => {
                *lasted += 1;
                *next = next.saturating_sub(1);
                if waiting.is_empty() && (alive == 0 || *lasted > RAID_GIVES_UP) {
                    self.wave += 1;
                    self.phase = RaidPhase::Calm(0);
                    return RaidCue::Cleared;
                }
                if *next > 0 || alive >= ALIVE_MAX {
                    return RaidCue::Nothing;
                }
                *next = pace_of(self.wave);
                waiting.pop().map_or(RaidCue::Nothing, RaidCue::Rise)
            }
        }
    }
}

#[cfg(test)]
#[path = "waves.test.rs"]
mod tests;
