//! The download screen over the world: it holds while the last sheets arrive, then lets go.

/// Pixels of blur over the world while the screen is fully up.
pub(crate) const VEIL_BLUR_PX: f32 = 9.0;

/// Milliseconds the screen takes to leave once the download is over.
const LEAVE_MS: f32 = 800.0;

/// How far the download screen is up, from 1 (fully) to 0 (gone), and how much is downloaded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Veil {
    amount: f32,
    share: f32,
}

impl Veil {
    /// A screen that is up while `downloading`, or gone.
    pub(crate) fn new(downloading: bool) -> Self {
        Self {
            amount: if downloading { 1.0 } else { 0.0 },
            share: 0.0,
        }
    }

    /// Advances a frame of `frame_ms`: with a `share` of the download the screen stays up, with
    /// none it leaves.
    pub(crate) fn advance(&mut self, share: Option<f32>, frame_ms: f64) {
        match share {
            Some(share) => {
                self.amount = 1.0;
                self.share = share.clamp(0.0, 1.0);
            }
            None => {
                self.share = 1.0;
                self.amount = (self.amount - frame_ms as f32 / LEAVE_MS).max(0.0);
            }
        }
    }

    /// Whether the screen is still over the world.
    pub(crate) fn active(&self) -> bool {
        self.amount > 0.0
    }

    /// How much of the download is done, from 0 to 1.
    pub(crate) fn share(&self) -> f32 {
        self.share
    }

    /// How opaque the screen's pieces are.
    pub(crate) fn alpha(&self) -> f32 {
        (self.amount * 2.0).min(1.0)
    }

    /// The blur over the world, in pixels: it eases out as the screen leaves.
    pub(crate) fn blur(&self) -> f32 {
        let eased = self.amount * self.amount * (3.0 - 2.0 * self.amount);
        eased * VEIL_BLUR_PX
    }
}

#[cfg(test)]
#[path = "veil.test.rs"]
mod tests;
