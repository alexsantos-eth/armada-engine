use iso::player::PLAYER_FACINGS;
use iso::player::physics::get_player_facing;
use iso::projection::GridPoint;

/// The columns of each gesture and the real milliseconds they stay up, from its effect on.
const THROW_MS: [(usize, f64); 5] = [(1, 35.0), (2, 80.0), (3, 80.0), (4, 80.0), (5, 80.0)];
const CAST_MS: [(usize, f64); 5] = [(1, 60.0), (2, 90.0), (3, 190.0), (4, 110.0), (5, 90.0)];
/// The column of an arm wound back, before the stone leaves.
const COCKED: usize = 0;
/// The most facings a walking player twists away from where it walks to throw.
const TWIST: i32 = 3;

/// What the player's arms do in a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gesture {
    /// A stone thrown overhand.
    Throw,
    /// A palm pushed out: the wisp sent off, a structure called up, the ring of an upgrade.
    Cast,
}

/// The gesture the player is in the middle of. View state, never saved.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Toss {
    /// What it does, where to and the real milliseconds since it began.
    playing: Option<(Gesture, GridPoint, f64)>,
    /// Where the next stone goes, while the arm winds back for it.
    winding: Option<GridPoint>,
}

/// How the player is drawn in the middle of a gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TossPose {
    pub(crate) gesture: Gesture,
    /// The facing it looks towards.
    pub(crate) facing: usize,
    /// The column of the gesture's sheet.
    pub(crate) pose: usize,
}

impl Gesture {
    /// Real milliseconds each column of its sheet stays up, from the moment it takes effect on.
    const fn columns(self) -> [(usize, f64); 5] {
        match self {
            Self::Throw => THROW_MS,
            Self::Cast => CAST_MS,
        }
    }
}

impl Toss {
    /// A stone leaves the hand along `way`.
    pub(crate) fn throw(&mut self, way: GridPoint) {
        self.playing = Some((Gesture::Throw, way, 0.0));
    }

    /// The palm is pushed out along `way`, unless the arm is busy with a stone.
    pub(crate) fn cast(&mut self, way: GridPoint) {
        let busy = matches!(self.playing, Some((Gesture::Throw, _, _)));
        if !busy && self.winding.is_none() {
            self.playing = Some((Gesture::Cast, way, 0.0));
        }
    }

    /// The arm winds back for a throw along `way`, or stops doing so.
    pub(crate) fn wind(&mut self, way: Option<GridPoint>) {
        self.winding = way;
    }

    /// Lets `elapsed_ms` of real time go by.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) {
        self.playing = self
            .playing
            .map(|(gesture, way, ms)| (gesture, way, ms + elapsed_ms.max(0.0)))
            .filter(|(gesture, _, ms)| {
                *ms < gesture.columns().iter().map(|(_, lasts)| lasts).sum()
            });
    }

    /// The pose of a player that looks along `facing`, if its arms are busy; `walking` keeps it near its way.
    pub(crate) fn pose(&self, facing: usize, walking: bool) -> Option<TossPose> {
        let (gesture, way, pose) = match (self.winding, self.playing) {
            (Some(way), _) => (Gesture::Throw, way, COCKED),
            (None, Some((gesture, way, ms))) => (gesture, way, column_at(gesture, ms)),
            (None, None) => return None,
        };
        if walking && gesture == Gesture::Cast {
            return None;
        }
        let target = get_player_facing(way)?;
        let facing = if walking {
            twisted(facing, target)
        } else {
            target
        };
        Some(TossPose {
            gesture,
            facing,
            pose,
        })
    }
}

/// The column of `gesture` `ms` after it took effect.
fn column_at(gesture: Gesture, ms: f64) -> usize {
    let columns = gesture.columns();
    let mut until = 0.0;
    for (column, lasts) in columns {
        until += lasts;
        if ms < until {
            return column;
        }
    }
    columns[columns.len() - 1].0
}

/// `facing` turned towards `target`, no further than a waist twists.
fn twisted(facing: usize, target: usize) -> usize {
    let facings = PLAYER_FACINGS.len() as i32;
    let apart = (target as i32 - facing as i32 + facings / 2).rem_euclid(facings) - facings / 2;
    (facing as i32 + apart.clamp(-TWIST, TWIST)).rem_euclid(facings) as usize
}

#[cfg(test)]
#[path = "toss.test.rs"]
mod tests;
