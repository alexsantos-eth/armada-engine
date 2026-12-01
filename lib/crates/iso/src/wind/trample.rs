//! Grass underfoot: what a player standing near a clump does to it (a target) and how the clump
//! gets there and comes back (a spring that overshoots, so it bounces).

/// How far from a clump's centre, in cells, the player starts to bend it.
pub const TRAMPLE_REACH: f64 = 1.1;

/// How far the player's feet may be above or below the clump's ground and still bend it, in blocks.
pub const TRAMPLE_RISE: f64 = 0.75;

/// Natural frequency of the spring, in radians per second.
const OMEGA: f64 = 15.0;

/// Damping ratio: below 1, so the clump swings past its place and settles with a small bounce.
const DAMPING: f64 = 0.3;

/// The longest step the spring integrates in one go, in seconds.
const SUBSTEP: f64 = 0.008;

/// Below this the clump counts as back in place.
const REST: f64 = 0.002;

/// Where the player wants a clump: bent away along the ground (`push`, in cells) and pressed down
/// (`press`, `0..=1`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrampleTarget {
    pub push: (f64, f64),
    pub press: f64,
}

/// The target for a clump centred on `grass` at `grass_ground` (blocks), with the player's feet at
/// `player` and `player_ground`: nothing when out of reach or on another level.
pub fn trample_target(
    grass: (f64, f64),
    grass_ground: f64,
    player: (f64, f64),
    player_ground: f64,
) -> TrampleTarget {
    if (player_ground - grass_ground).abs() > TRAMPLE_RISE {
        return TrampleTarget::default();
    }
    let (dx, dy) = (grass.0 - player.0, grass.1 - player.1);
    let distance = dx.hypot(dy);
    if distance >= TRAMPLE_REACH {
        return TrampleTarget::default();
    }
    let near = 1.0 - distance / TRAMPLE_REACH;
    let strength = near * near * (3.0 - 2.0 * near);
    let push = if distance < 1e-6 {
        (0.0, 0.0)
    } else {
        (dx / distance * strength, dy / distance * strength)
    };
    TrampleTarget {
        push,
        press: strength,
    }
}

/// The bend of one clump: where it is and how fast it is moving.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Trample {
    pub push: (f64, f64),
    pub press: f64,
    speed: (f64, f64),
    press_speed: f64,
}

impl Trample {
    /// Moves the clump `dt_ms` milliseconds towards `target`.
    pub fn step(&mut self, target: TrampleTarget, dt_ms: f64) {
        let mut left = (dt_ms / 1000.0).clamp(0.0, 0.25);
        while left > 1e-9 {
            let dt = left.min(SUBSTEP);
            left -= dt;
            let pull = |at: f64, speed: f64, to: f64| {
                -OMEGA * OMEGA * (at - to) - 2.0 * DAMPING * OMEGA * speed
            };
            self.speed.0 += pull(self.push.0, self.speed.0, target.push.0) * dt;
            self.speed.1 += pull(self.push.1, self.speed.1, target.push.1) * dt;
            self.press_speed += pull(self.press, self.press_speed, target.press) * dt;
            self.push.0 += self.speed.0 * dt;
            self.push.1 += self.speed.1 * dt;
            self.press += self.press_speed * dt;
        }
    }

    /// Whether it is back in place and still, so it needs no more steps.
    pub fn at_rest(&self) -> bool {
        self.push.0.abs() < REST
            && self.push.1.abs() < REST
            && self.press.abs() < REST
            && self.speed.0.abs() < REST
            && self.speed.1.abs() < REST
            && self.press_speed.abs() < REST
    }
}

#[cfg(test)]
#[path = "trample.test.rs"]
mod tests;
