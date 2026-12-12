//! The soft glow that blooms around the player when something is picked up, in the item's rarity
//! colour.

/// How long the glow lasts, in milliseconds.
pub const GLOW_MS: f64 = 750.0;

/// How far it reaches over the ground, in tiles.
pub const GLOW_RADIUS_TILES: f32 = 0.9;

/// Share of the full glow a common item gets: barely there.
pub const COMMON_SHARE: f32 = 0.3;

/// A glow in flight: its colour, how far through it is, and how strong the item's rarity makes it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PickupGlow {
    colour: [f32; 3],
    share: f32,
    age_ms: f64,
    live: bool,
}

/// What the grade shader needs of a glow this frame: where, in scene pixels, how bright, how far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlowShot {
    pub colour: [f32; 3],
    pub strength: f32,
    pub radius: f32,
}

impl PickupGlow {
    /// Starts a glow of `rgb` (0-255 per channel) for a pickup; a rarer pickup replaces a gentler
    /// glow still fading, never the other way round.
    pub fn start(&mut self, rgb: [u8; 3], common: bool) {
        let share = if common { COMMON_SHARE } else { 1.0 };
        if self.live && self.strength() > share {
            return;
        }
        self.colour = rgb.map(|channel| f32::from(channel) / 255.0);
        self.share = share;
        self.age_ms = 0.0;
        self.live = true;
    }

    /// Ages the glow by `elapsed_ms` of real time.
    pub fn advance(&mut self, elapsed_ms: f64) {
        if !self.live {
            return;
        }
        self.age_ms += elapsed_ms.max(0.0);
        if self.age_ms >= GLOW_MS {
            self.live = false;
        }
    }

    /// How bright it is now: up in a blink, then a slow fade, scaled by the rarity's share.
    pub fn strength(&self) -> f32 {
        if !self.live {
            return 0.0;
        }
        let t = (self.age_ms / GLOW_MS) as f32;
        let envelope = if t < 0.12 {
            t / 0.12
        } else {
            let fade = (t - 0.12) / 0.88;
            (1.0 - fade) * (1.0 - fade)
        };
        envelope * self.share
    }

    /// The glow for the shader, or none when it has faded.
    pub fn shot(&self) -> Option<GlowShot> {
        let strength = self.strength();
        (strength > 0.0).then_some(GlowShot {
            colour: self.colour,
            strength,
            radius: GLOW_RADIUS_TILES,
        })
    }
}

#[cfg(test)]
#[path = "pickup_glow.test.rs"]
mod tests;
