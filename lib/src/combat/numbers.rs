use iso::combat::Ailment;
use iso::projection::{GridPoint, ProjectionConfig, project_block};

use iso_engine::particles::AirPoint;

/// The most numbers in the air.
const NUMBERS_MAX: usize = 40;
/// Real milliseconds in which hits of one kind on one raider add up in the same number.
const SAME_MS: f64 = 110.0;
/// The share of a number's life it takes to pop out, and the one from which it goes away.
const POP: f64 = 0.24;
const LEAVES: f64 = 0.62;
/// How small a number comes out, and how much it overshoots.
const POP_SCALE: (f32, f32) = (0.35, 1.45);
/// Where the numbers of the same raider go one after the other, from -1 to 1.
const SIDES: [f32; 5] = [0.25, -0.7, 0.9, -0.2, 0.6];

/// What a number tells of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    /// A bite of an ailment.
    Bite(Ailment),
    Blow,
    Critical,
}

/// How the numbers of a tone look.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Style {
    /// The height of its figures, in screen pixels.
    size: f32,
    life_ms: f64,
    /// Screen pixels it climbs and the most it goes to one side.
    climb: f32,
    aside: f32,
}

impl Tone {
    /// How its numbers look.
    const fn style(self) -> Style {
        match self {
            Self::Bite(_) => Style {
                size: 13.0,
                life_ms: 560.0,
                climb: 16.0,
                aside: 12.0,
            },
            Self::Blow => Style {
                size: 18.0,
                life_ms: 680.0,
                climb: 28.0,
                aside: 18.0,
            },
            Self::Critical => Style {
                size: 27.0,
                life_ms: 980.0,
                climb: 40.0,
                aside: 10.0,
            },
        }
    }

    /// What is drawn later, over the rest.
    const fn rank(self) -> u8 {
        match self {
            Self::Bite(_) => 0,
            Self::Blow => 1,
            Self::Critical => 2,
        }
    }
}

/// The damage a raider has just taken, in the air over it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Number {
    id: u64,
    at: AirPoint,
    damage: f64,
    tone: Tone,
    age_ms: f64,
    side: f32,
}

/// A number laid out on the screen for this frame.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Floating {
    pub(crate) text: String,
    /// The middle of its figures, in screen pixels.
    pub(crate) middle: (f32, f32),
    /// The height of its figures at rest, and what it is multiplied by now.
    pub(crate) size: f32,
    pub(crate) scale: f32,
    pub(crate) tone: Tone,
}

/// The numbers in the air.
#[derive(Debug, Default)]
pub(crate) struct Numbers {
    live: Vec<Number>,
    thrown: usize,
}

/// How big a number is `share` of the way through its life.
fn scale_at(share: f64) -> f32 {
    let (small, big) = POP_SCALE;
    let mix = |from: f32, to: f32, along: f64| from + (to - from) * along as f32;
    let half = POP / 2.0;
    if share < half {
        mix(small, big, share / half)
    } else if share < POP {
        mix(big, 1.0, (share - half) / half)
    } else {
        let leaving = ((share - LEAVES) / (1.0 - LEAVES)).clamp(0.0, 1.0);
        mix(1.0, 0.0, leaving * leaving)
    }
}

impl Number {
    /// Where and how it is drawn this frame.
    fn laid(&self, projection: ProjectionConfig) -> Floating {
        let style = self.tone.style();
        let share = (self.age_ms / style.life_ms).clamp(0.0, 1.0);
        let out = (1.0 - (1.0 - share).powi(3)) as f32;
        let (x, y) = (self.at.x, self.at.y);
        let foot = project_block(GridPoint { x, y }, self.at.height, projection);
        Floating {
            text: format!("{:.0}", self.damage.max(1.0)),
            middle: (
                foot.screen_x as f32 + self.side * style.aside * out,
                foot.screen_y as f32 - style.climb * out,
            ),
            size: style.size,
            scale: scale_at(share),
            tone: self.tone,
        }
    }
}

impl Numbers {
    /// Throws up the `damage` the raider `id` took at `at`; hits at once add up.
    pub(crate) fn add(&mut self, id: u64, at: AirPoint, damage: f64, tone: Tone) {
        let same = |one: &&mut Number| one.id == id && one.tone == tone && one.age_ms < SAME_MS;
        if let Some(one) = self.live.iter_mut().find(same) {
            one.damage += damage;
            return;
        }
        if self.live.len() >= NUMBERS_MAX {
            let least = (0..self.live.len()).min_by_key(|index| self.live[*index].tone.rank());
            self.live.remove(least.unwrap_or(0));
        }
        self.live.push(Number {
            id,
            at,
            damage,
            tone,
            age_ms: 0.0,
            side: SIDES[self.thrown % SIDES.len()],
        });
        self.thrown = self.thrown.wrapping_add(1);
    }

    /// Lets `elapsed_ms` of real time go by.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) {
        self.live.retain_mut(|one| {
            one.age_ms += elapsed_ms.max(0.0);
            one.age_ms < one.tone.style().life_ms
        });
    }

    /// The numbers of this frame, from the first drawn to the last.
    pub(crate) fn laid(&self, projection: ProjectionConfig) -> Vec<Floating> {
        let mut laid: Vec<Floating> = self.live.iter().map(|one| one.laid(projection)).collect();
        laid.sort_by_key(|one| one.tone.rank());
        laid
    }
}

#[cfg(test)]
#[path = "numbers.test.rs"]
mod tests;
