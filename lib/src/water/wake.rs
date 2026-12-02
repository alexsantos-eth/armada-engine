use std::collections::VecDeque;

/// Wake points the water shader takes: the swimmer itself and the trail behind it.
pub const WAKE_POINTS: usize = 6;

/// How long a stretch of wake lasts, in milliseconds.
const WAKE_LIFE_MS: f32 = 3200.0;
/// Columns the swimmer has to move for the wake to leave another point behind.
const WAKE_SPACING: f32 = 0.42;
/// Swim speed, in columns per second, at which the wake is at its fullest.
const WAKE_FULL_SPEED: f32 = 3.5;
/// Strength of a swimmer floating still: a small ring of foam and swell.
const WAKE_STILL: f32 = 0.35;
/// How fast the swimmer's own point fades once it leaves the water, per millisecond.
const WAKE_FADE: f32 = 1.0 / 400.0;
/// Columns behind the swimmer's feet the wake starts, so it leaves from behind its legs.
/// Strength a live point never falls below, so a segment ending on it is still drawn.
const MIN_STRENGTH: f32 = 0.001;
/// Cells the wake sits towards the camera, so it leaves from behind the legs nearest the camera
/// and not from behind the head, which lies further back.
const WAKE_NEAR: f32 = 0.15;
const WAKE_BEHIND: f32 = 0.2;
/// Share of the set-back kept when swimming across the screen.
const WAKE_ACROSS: f32 = 0.4;

/// One point the wake has left behind.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Trail {
    x: f32,
    y: f32,
    power: f32,
    age_ms: f32,
}

/// The swell and foam a swimmer stirs up: its own point, which breathes with how fast it swims, and
/// the trail it leaves, fading out behind it. The shader bends the water's net round each point.
#[derive(Clone, Debug, Default)]
pub struct Wake {
    head: Option<(f32, f32)>,
    heading: (f32, f32),
    head_power: f32,
    last: Option<(f32, f32)>,
    /// How far the swimmer is towards dropping the next trail point, `0..1`.
    progress: f32,
    trail: VecDeque<Trail>,
}

impl Wake {
    /// Moves the wake on by `frame_ms`; `swimmer` is where the player swims (world cells), if it does.
    pub fn advance(&mut self, frame_ms: f32, swimmer: Option<(f32, f32)>) {
        let swimmer = swimmer.map(|(x, y)| (x - WAKE_NEAR, y - WAKE_NEAR));
        for point in &mut self.trail {
            point.age_ms += frame_ms;
        }
        while self.trail.front().is_some_and(|p| p.age_ms >= WAKE_LIFE_MS) {
            self.trail.pop_front();
        }
        let Some((x, y)) = swimmer else {
            self.last = None;
            self.progress = 0.0;
            self.head_power = (self.head_power - frame_ms * WAKE_FADE).max(0.0);
            if self.head_power == 0.0 {
                self.head = None;
            }
            return;
        };
        let speed = self
            .head
            .filter(|_| frame_ms > 0.0)
            .map_or(0.0, |(hx, hy)| (x - hx).hypot(y - hy) / frame_ms * 1000.0);
        let swimming = (speed / WAKE_FULL_SPEED).clamp(0.0, 1.0);
        let target = WAKE_STILL + (1.0 - WAKE_STILL) * swimming;
        // The point eases towards what the swimmer is doing, so a stroke does not flicker it.
        self.head_power += (target - self.head_power) * 0.2;
        if let Some((hx, hy)) = self.head {
            let (dx, dy) = (x - hx, y - hy);
            let length = dx.hypot(dy);
            if length > 1e-4 {
                // The heading eases, so a turn bends the wake instead of kinking it.
                let (nx, ny) = (
                    self.heading.0 * 0.9 + dx / length * 0.1,
                    self.heading.1 * 0.9 + dy / length * 0.1,
                );
                let norm = nx.hypot(ny).max(1e-4);
                self.heading = (nx / norm, ny / norm);
            }
        }
        self.head = Some((x, y));
        let (back_x, back_y) = self.behind();
        let (x, y) = (x - back_x, y - back_y);
        let from = *self.last.get_or_insert((x, y));
        self.progress = ((x - from.0).hypot(y - from.1) / WAKE_SPACING).min(1.0);
        if (x - from.0).hypot(y - from.1) >= WAKE_SPACING {
            self.last = Some((x, y));
            self.progress = 0.0;
            self.trail.push_back(Trail {
                x,
                y,
                power: self.head_power,
                age_ms: 0.0,
            });
            while self.trail.len() > WAKE_POINTS {
                self.trail.pop_front();
            }
        }
    }

    /// How far behind the swimmer the wake starts, in world cells. A cell is twice as wide across
    /// the screen as it is tall, so the sideways part of the set-back is shortened to look as far
    /// back swimming across as swimming towards or away from the camera.
    fn behind(&self) -> (f32, f32) {
        let (x, y) = (self.heading.0 * WAKE_BEHIND, self.heading.1 * WAKE_BEHIND);
        let (depth, across) = ((x + y) / 2.0, (x - y) / 2.0 * WAKE_ACROSS);
        (depth + across, depth - across)
    }

    /// The points for the shader, `(x, y, strength, age)` each, the age going from `0` to `1` as the point dies out; a strength of
    /// `0` is an empty slot.
    pub fn points(&self) -> [[f32; 4]; WAKE_POINTS] {
        let mut out = [[0.0; 4]; WAKE_POINTS];
        if let Some((x, y)) = self.head {
            let (back_x, back_y) = self.behind();
            let (x, y) = (x - back_x, y - back_y);
            out[0] = [x, y, self.head_power, 0.0];
        }
        let last = (WAKE_POINTS - 2) as f32;
        for (at, (slot, point)) in out[1..].iter_mut().zip(self.trail.iter().rev()).enumerate() {
            let left = 1.0 - point.age_ms / WAKE_LIFE_MS;
            // The far end tapers to nothing, by how far along the trail each point is (smoothly, as
            // the next point nears), so the end fades out and never hops; it never reaches `0`, which would read as an empty slot.
            let taper = (1.0 - (at as f32 + self.progress) / last).max(0.0);
            *slot = [
                point.x,
                point.y,
                (point.power * left * left.sqrt() * taper).max(MIN_STRENGTH),
                1.0 - left,
            ];
        }
        out
    }
}

#[cfg(test)]
#[path = "wake.test.rs"]
mod tests;
