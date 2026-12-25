use super::blast::{DEBRIS_MIN_SCALE, Fragment, Pose, flight_at, flight_length};

/// Milliseconds a piece waits for each block of height it stands at, so a build rises from the ground.
pub const BUILD_DELAY_PER_BLOCK_MS: f64 = 320.0;

/// Share of its flight a piece takes to grow back to full size and opacity.
pub const BUILD_FADE_IN: f64 = 0.35;

/// Milliseconds from the first piece leaving the ground to the last one settling in place.
pub fn build_ms(fragments: &[Fragment]) -> f64 {
    fragments
        .iter()
        .map(|fragment| delay_of(fragment) + flight_length(fragment) * 1000.0)
        .fold(0.0, f64::max)
}

/// Milliseconds after the start at which `fragment` begins to fly in.
fn delay_of(fragment: &Fragment) -> f64 {
    BUILD_DELAY_PER_BLOCK_MS * fragment.start[2].max(0.0)
}

/// How `fragment` looks `ms` into a build: the blast run backwards, from where it lay to where it stood.
pub fn build_pose_at(fragment: &Fragment, ms: f64) -> Option<Pose> {
    let flight = flight_length(fragment);
    let into = (ms - delay_of(fragment)) / 1000.0;
    if into < 0.0 {
        return None;
    }
    let done = (into / flight.max(f64::EPSILON)).min(1.0);
    let grown = (done / BUILD_FADE_IN).min(1.0);
    Some(Pose {
        at: flight_at(fragment, flight - into.min(flight)),
        scale: DEBRIS_MIN_SCALE + (1.0 - DEBRIS_MIN_SCALE) * grown,
        alpha: grown,
    })
}

#[cfg(test)]
#[path = "build.test.rs"]
mod tests;
