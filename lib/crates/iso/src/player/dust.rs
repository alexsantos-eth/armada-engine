//! The puffs of dust the player kicks up, as voxels rather than as a smear of circles.

use crate::player::physics::get_player_column;
use crate::projection::GridPoint;

/// Real milliseconds a puff of dust lasts, at a take-off or a landing.
pub const DUST_MS: f64 = 360.0;

/// Opacity of a puff of dust as it rises, fading to `0` over [`DUST_MS`].
pub const DUST_ALPHA: f64 = 0.85;

/// Landings softer than this, in blocks per tick (a small step down), raise no dust.
pub const DUST_MIN_IMPACT: f64 = 0.1;

/// How much of an effect lasting `duration` is left `ms` after it started: `1` → `0`, `0` after.
fn remaining(ms: f64, duration: f64) -> f64 {
    (1.0 - ms.max(0.0) / duration).max(0.0)
}

/// How the voxels of a kind of puff of dust are scattered: how many, how far from the feet they
/// start and drift outward (in columns), how big (in tiles), how high they start and rise (in
/// blocks; a negative `rise` sinks), how far a kick pushes them (`kick`, in columns: back from
/// where the player runs), the two tints their shades are mixed from (`colors`), how long the puff
/// lasts (`ms`, real milliseconds) and how opaque it starts (`alpha`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DustShape {
    pub voxels: usize,
    pub radius: (f64, f64),
    pub drift: (f64, f64),
    pub size: (f64, f64),
    pub lift: f64,
    pub rise: f64,
    pub kick: f64,
    pub colors: (u32, u32),
    pub ms: f64,
    pub alpha: f64,
}

/// Shades of dust: white to a light grey.
pub const DUST_COLORS: (u32, u32) = (0xffffff, 0xdbdbdb);

/// The puff of a take-off or a landing: a ring of voxels that bursts out from the feet.
pub const BURST_DUST: DustShape = DustShape {
    voxels: 12,
    radius: (0.05, 0.2),
    drift: (0.15, 0.3),
    size: (0.04, 0.08),
    lift: 0.08,
    rise: 0.14,
    kick: 0.0,
    colors: DUST_COLORS,
    ms: DUST_MS,
    alpha: DUST_ALPHA,
};

/// The flat sheet of dust a landing at speed drags on ahead of the body: low, wide and thrown
/// along the way it was going.
pub const DRAG_DUST: DustShape = DustShape {
    voxels: 8,
    radius: (0.0, 0.1),
    drift: (0.06, 0.14),
    size: (0.04, 0.075),
    lift: 0.04,
    rise: 0.04,
    kick: 0.5,
    colors: DUST_COLORS,
    ms: DUST_MS,
    alpha: DUST_ALPHA,
};

/// The small puff a running or skidding player kicks up behind its feet.
pub const KICK_DUST: DustShape = DustShape {
    voxels: 4,
    radius: (0.0, 0.08),
    drift: (0.04, 0.1),
    size: (0.035, 0.06),
    lift: 0.05,
    rise: 0.1,
    kick: 0.22,
    colors: DUST_COLORS,
    ms: DUST_MS,
    alpha: DUST_ALPHA,
};

/// The puff a bump knocks off where the player struck a body: a tight burst at the point of
/// contact, thrown back the way the player bounced, and a little up its side.
pub const BUMP_DUST: DustShape = DustShape {
    voxels: 9,
    radius: (0.02, 0.09),
    drift: (0.08, 0.18),
    size: (0.035, 0.065),
    lift: 0.22,
    rise: 0.12,
    kick: 0.2,
    colors: DUST_COLORS,
    ms: DUST_MS,
    alpha: DUST_ALPHA,
};

/// Shades of water thrown up by a swimmer: white foam to a pale blue.
pub const WATER_COLORS: (u32, u32) = (0xffffff, 0x9ed6ef);

/// Real milliseconds a spray of water lasts: longer than dust, because it falls back.
pub const SPLASH_MS: f64 = 460.0;

/// The crown of water a body throws up as it goes in: wider, higher and wetter than a landing's
/// dust, and it grows with how hard the body hit the surface (see `splash_of`).
pub const SPLASH_DUST: DustShape = DustShape {
    voxels: 18,
    radius: (0.05, 0.22),
    drift: (0.14, 0.34),
    size: (0.05, 0.11),
    lift: 0.06,
    rise: 0.52,
    kick: 0.0,
    colors: WATER_COLORS,
    ms: SPLASH_MS,
    alpha: 0.92,
};

/// The ring left on the surface where a body broke it, and the one that spreads from a swimmer
/// floating in place: flat water that runs outwards and fades without ever rising.
pub const RIPPLE_DUST: DustShape = DustShape {
    voxels: 10,
    radius: (0.1, 0.16),
    drift: (0.24, 0.34),
    size: (0.03, 0.055),
    lift: 0.0,
    rise: 0.0,
    kick: 0.0,
    colors: WATER_COLORS,
    ms: 760.0,
    alpha: 0.45,
};

/// One crest of the V a swimmer drags behind it: it runs outwards and back along its own arm of the
/// V, stays on the surface and fades slowly, so the two arms read as a wake and not as spray.
pub const WAKE_DUST: DustShape = DustShape {
    voxels: 4,
    radius: (0.0, 0.07),
    drift: (0.05, 0.14),
    size: (0.03, 0.065),
    lift: 0.0,
    rise: 0.025,
    kick: 0.34,
    colors: WATER_COLORS,
    ms: 640.0,
    alpha: 0.55,
};

/// Shades of a jetpack's flame: a bright yellow to a deep orange.
pub const JET_FIRE_COLORS: (u32, u32) = (0xffd23f, 0xff6a1a);

/// The flame a jetpack puffs out of its nozzles while the player flies: small voxels that shoot
/// down out of the nozzles and burn out fast, so the fire reads as a jet and not as a cloud.
pub const JET_FIRE: DustShape = DustShape {
    voxels: 4,
    radius: (0.0, 0.05),
    drift: (0.02, 0.06),
    size: (0.04, 0.065),
    lift: 0.03,
    rise: -0.4,
    kick: 0.0,
    colors: JET_FIRE_COLORS,
    ms: 200.0,
    alpha: 1.0,
};

/// Shades of a jetpack's smoke: a mid grey to nearly black.
pub const JET_SMOKE_COLORS: (u32, u32) = (0x9a9a9a, 0x3c3c3c);

/// The smoke a jetpack leaves behind it while the player flies: big voxels that spread out and rise
/// slowly, lasting about a second, pushed back off its nozzles (`kick`).
pub const JET_SMOKE: DustShape = DustShape {
    voxels: 3,
    radius: (0.02, 0.08),
    drift: (0.08, 0.2),
    size: (0.08, 0.14),
    lift: -0.15,
    rise: 0.3,
    kick: 0.15,
    colors: JET_SMOKE_COLORS,
    ms: 900.0,
    alpha: 0.7,
};

/// Columns behind the feet a jetpack's nozzles are, on the player's back.
pub const JET_NOZZLE_BACK: f64 = 0.12;

/// Blocks above the feet a jetpack's nozzles are.
pub const JET_NOZZLE_LIFT: f64 = 0.1;

/// Where a jetpack's nozzles are, in columns from the feet, on the back of a player drawn in
/// `facing` of `facings` screen directions (counter-clockwise from east, up the screen being `+x
/// +y`): [`JET_NOZZLE_BACK`] columns the way the figure is not looking.
pub fn jet_nozzle(facing: usize, facings: usize) -> GridPoint {
    let angle = (facing as f64 / facings as f64) * std::f64::consts::TAU;
    let (up, across) = angle.sin_cos();
    GridPoint {
        x: -(across + up) * JET_NOZZLE_BACK / std::f64::consts::SQRT_2,
        y: -(up - across) * JET_NOZZLE_BACK / std::f64::consts::SQRT_2,
    }
}

/// How hard a body has to hit the water for the full crown of [`SPLASH_DUST`]: at this speed in
/// blocks per tick, and above, the whole shape is thrown up; a slower entry scales down to a third
/// of it.
pub const SPLASH_FULL_SPEED: f64 = 0.5;

/// The splash a body going into the water at `sink` blocks per tick throws up: the crown of
/// [`SPLASH_DUST`], its reach and its height scaled by how hard it hit.
pub fn splash_of(sink: f64) -> DustShape {
    let share = 0.34 + 0.66 * (sink.max(0.0) / SPLASH_FULL_SPEED).min(1.0);
    let scale = |range: (f64, f64)| (range.0 * share, range.1 * share);
    DustShape {
        radius: scale(SPLASH_DUST.radius),
        drift: scale(SPLASH_DUST.drift),
        rise: SPLASH_DUST.rise * share,
        ..SPLASH_DUST
    }
}

/// How a puff looks at one moment: how far through its life it is and how opaque it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DustLook {
    pub progress: f64,
    pub alpha: f64,
}

/// A puff of dust `ms` real milliseconds after it rose: how far through its life of `duration`
pub fn get_dust(ms: f64, duration: f64, alpha: f64) -> Option<DustLook> {
    let left = remaining(ms, duration);
    if left == 0.0 {
        return None;
    }
    Some(DustLook {
        progress: 1.0 - left,
        alpha: alpha * left,
    })
}

/// A voxel of a puff of dust: where it starts, in columns from the feet (`x`, `y`) and in blocks
/// above them (`lift`), the columns it drifts (`drift_x`, `drift_y`) and blocks it rises (`rise`)
/// over the puff's life, its size in tiles and its `shade`, a tint between its shape's two
/// `colors`.
#[derive(Clone, Copy, Debug)]
pub struct DustVoxel {
    pub x: f64,
    pub y: f64,
    pub drift_x: f64,
    pub drift_y: f64,
    pub lift: f64,
    pub rise: f64,
    pub size: f64,
    pub shade: u32,
}

/// The colour `share` (`0` → `1`) of the way from `from` to `to`, channel by channel, rounded
/// towards `from`.
pub fn mix_color(colors: (u32, u32), share: f64) -> u32 {
    let (from, to) = colors;
    let mut color = 0u32;
    for shift in [16u32, 8, 0] {
        let a = ((from >> shift) & 0xff) as f64;
        let b = ((to >> shift) & 0xff) as f64;
        let channel = (a + ((b - a) * share).trunc()) as u32;
        color |= (channel & 0xff) << shift;
    }
    color
}

/// A stream of numbers in `[0, 1)` from one seed, so that a puff raised with the same seed scatters
/// the same way twice.
#[derive(Clone, Copy, Debug)]
pub struct DustRandom {
    state: u64,
}

impl DustRandom {
    /// The stream of `seed`, which is the count of puffs raised so far.
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x6a09_e667_f3bc_c909,
        }
    }

    /// The next number of the stream, in `[0, 1)`. SplitMix64, as `terrain::noise` hashes.
    pub fn roll(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^= value >> 31;
        (value >> 11) as f64 / (1_u64 << 53) as f64
    }
}

/// The voxels of a puff of dust of `shape`, scattered by the stream of `seed`: spread round the
/// feet at even angles, each turned, sized, lifted and shaded on its own, so no two puffs look
/// alike.
pub fn get_dust_voxels(
    shape: DustShape,
    seed: u64,
    kick: GridPoint,
    origin: GridPoint,
) -> Vec<DustVoxel> {
    let mut random = DustRandom::new(seed);
    let turn = random.roll();
    (0..shape.voxels)
        .map(|index| {
            let spread = (index as f64 + turn + 0.6 * random.roll()) / shape.voxels as f64;
            let angle = spread * std::f64::consts::TAU;
            let (across, up) = (angle.cos(), angle.sin());
            let radius = between(shape.radius, random.roll());
            let drift = between(shape.drift, random.roll());
            let shade = mix_color(shape.colors, random.roll());
            DustVoxel {
                x: origin.x + across * radius + kick.x * shape.kick * 0.3,
                y: origin.y + up * radius + kick.y * shape.kick * 0.3,
                drift_x: across * drift + kick.x * shape.kick,
                drift_y: up * drift + kick.y * shape.kick,
                lift: shape.lift * random.roll(),
                rise: shape.rise * (0.5 + random.roll()),
                size: between(shape.size, random.roll()),
                shade,
            }
        })
        .collect()
}

/// `share` of the way from the low to the high end of a range.
fn between(range: (f64, f64), share: f64) -> f64 {
    range.0 + (range.1 - range.0) * share
}

/// Where a voxel of dust is and how big: columns from the feet, blocks above them, tiles across.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DustVoxelState {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub size: f64,
}

/// Where `voxel` is `progress` of the way through its puff's life (`0` → `1`): in columns from the
/// feet and blocks above them, drifting and rising fast at first and slowing down, and shrinking as
/// it fades.
pub fn get_dust_voxel_at(voxel: DustVoxel, progress: f64) -> DustVoxelState {
    let eased = 1.0 - (1.0 - progress) * (1.0 - progress);
    DustVoxelState {
        x: voxel.x + voxel.drift_x * eased,
        y: voxel.y + voxel.drift_y * eased,
        height: voxel.lift + voxel.rise * eased,
        size: voxel.size * (1.0 - 0.4 * progress),
    }
}

/// Which column a voxel of dust is drawn with, and whether it goes behind what stands there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DustColumn {
    pub x: i32,
    pub y: i32,
    pub elevation: f64,
    /// Further from the camera than the feet (in their own column) or than the column's centre (in
    /// any other): drawn before what stands there, else after.
    pub behind: bool,
}

/// The column a voxel of dust at `point` (on the ground, in columns) is drawn with, for feet at
/// `feet` and `level` blocks up, `top_at` giving a column's elevation (`None` where there is none):
/// the column it is over (the feet's own where there is none), at that column's top or, if the top
/// is higher than the feet (a wall), at the block the feet are level with, so the blocks above hide
/// the dust that drifts into the wall.
pub fn get_dust_column(
    point: GridPoint,
    feet: GridPoint,
    level: f64,
    top_at: impl Fn(i32, i32) -> Option<f64>,
) -> DustColumn {
    let own = get_player_column(feet);
    let over = get_player_column(point);
    let reach = level.round();
    let top = top_at(over.x, over.y);
    let column = if top.is_none() { own } else { over };
    let centre = if column.x == own.x && column.y == own.y {
        feet
    } else {
        GridPoint {
            x: f64::from(column.x),
            y: f64::from(column.y),
        }
    };
    let found = top.or_else(|| top_at(own.x, own.y)).unwrap_or(reach);
    DustColumn {
        x: column.x,
        y: column.y,
        elevation: found.min(reach),
        behind: point.x + point.y > centre.x + centre.y,
    }
}

/// The three faces of a voxel seen from the camera, as four screen points each, clockwise from the
/// one furthest from the camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoxelFaces {
    pub top: [(f64, f64); 4],
    pub left: [(f64, f64); 4],
    pub right: [(f64, f64); 4],
}

/// A small voxel standing on the ground, `size` tiles wide, its bottom centred on a point: its top
/// and its two sides facing the camera, in screen pixels from that point, with the proportions of a
/// terrain block, so a puff of dust looks like the world's own voxels.
pub fn voxel_faces(size: f64, tile_width: f64, tile_height: f64, box_height: f64) -> VoxelFaces {
    let w = size * tile_width / 2.0;
    let t = size * tile_height / 2.0;
    let v = size * box_height;
    VoxelFaces {
        top: [(0.0, -v - t), (w, -v), (0.0, -v + t), (-w, -v)],
        left: [(-w, -v), (0.0, -v + t), (0.0, t), (-w, 0.0)],
        right: [(0.0, -v + t), (w, -v), (w, 0.0), (0.0, t)],
    }
}

#[cfg(test)]
#[path = "dust.test.rs"]
mod tests;
