//! Game configuration for the demo scene: the world seed, tile metrics, layering and streaming knobs.
//!
//! These are data, not behaviour: the world, the projection and the sprite collection read them, and the
//! composition in `main.rs` picks the values.

use iso::assets::{TEMPLATE_BLOCK_HEIGHT, TEMPLATE_TILE_WIDTH};
use iso::grid::WorldCoord;
use iso::world::ChunkRadii;

/// The game's display name: window title, the `.app` bundle name and the per-user support
/// directory on macOS. This is the single place to change to rename the game everywhere.
pub const GAME_TITLE: &str = "Yorch Adventure";
/// Diagnostic centre of the world; the player spawns near here.
pub const PREVIEW_CENTRE: WorldCoord = WorldCoord { x: -120, y: -72 };
/// The one chunk the world editor loads flat and edits; the `/maker` route starts there.
pub const MAKER_CHUNK: iso::grid::ChunkCoord = iso::grid::ChunkCoord { cx: 0, cy: 0 };
/// The scene's zoom: how wide one tile is drawn, in screen pixels.
pub const PREVIEW_TILE_WIDTH: f64 = 280.0;
/// How tall one tile is drawn, in screen pixels.
pub const PREVIEW_TILE_HEIGHT: f64 = PREVIEW_TILE_WIDTH / 2.0;
/// One level of elevation, in screen pixels.
pub const PREVIEW_ELEVATION_STEP: f64 =
    PREVIEW_TILE_WIDTH * TEMPLATE_BLOCK_HEIGHT / TEMPLATE_TILE_WIDTH;
/// How much of the reference tile a coarse-pointer platform draws: the scene pulled back a
/// little, so a small touch screen shows more of the world.
pub const MOBILE_ZOOM: f64 = 0.7;
/// The zoom the scene starts with, on every platform: how the reference tile metrics
/// scale. One keeps the reference view; below one the world is pulled back and more of it
/// fits on screen, above one it is pushed in; a coarse pointer applies `MOBILE_ZOOM` on top.
pub const DEFAULT_ZOOM: f64 = 0.9;
/// Most simulation milliseconds a single frame may advance the fixed step. One tick's worth:
/// the game slows down after a hitch (GC, GPU stall, chunk bake) instead of teleporting the
/// player forward several ticks in one frame, which is what the eye catches as a jolt.
pub(crate) const MAX_FRAME_MS: f64 = iso::simulation::STEP_MS;

/// One scene's tile metrics, in screen pixels: the tile, and one level of elevation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneMetrics {
    pub tile_width: f64,
    pub tile_height: f64,
    pub elevation_step: f64,
}

impl SceneMetrics {
    /// The reference metrics a fine-pointer platform draws at.
    pub const REFERENCE: Self = Self {
        tile_width: PREVIEW_TILE_WIDTH,
        tile_height: PREVIEW_TILE_HEIGHT,
        elevation_step: PREVIEW_ELEVATION_STEP,
    };

    /// The metrics for `coarse`: the reference on desktop, zoomed out a little on touch-first
    /// platforms.
    pub fn for_pointer(coarse: bool) -> Self {
        if !coarse {
            return Self::REFERENCE;
        }
        Self::REFERENCE.scaled(MOBILE_ZOOM)
    }

    /// These metrics at `zoom`: below one the scene is pulled back and more world fits on
    /// screen, above one it is pushed in. A zoom that is not a positive number changes
    /// nothing.
    pub fn scaled(self, zoom: f64) -> Self {
        if !zoom.is_finite() || zoom <= 0.0 {
            return self;
        }
        let tile_width = self.tile_width * zoom;
        Self {
            tile_width,
            tile_height: tile_width / 2.0,
            elevation_step: tile_width * TEMPLATE_BLOCK_HEIGHT / TEMPLATE_TILE_WIDTH,
        }
    }
}

/// How far each band of a multi-cell sprite reaches past its cut, in screen pixels.
pub const BAND_BLEED: f64 = 0.5;

/// Entities draw above the terrain of the same depth, and the player either side of them.
pub const ENTITY_LAYER: i32 = 3;
/// The player on the half of its column furthest from the camera.
pub const PLAYER_BEHIND_LAYER: i32 = 2;
/// The player on the half of its column nearest the camera.
pub const PLAYER_FRONT_LAYER: i32 = 4;
/// How big the player is drawn, as a fraction of the size its artwork was drawn at.
pub const PLAYER_SCALE: f64 = 0.75;
/// Whether an entity's sprite that hides the player thins out to show it; `false` draws
/// every sprite solid, as before.
pub const PLAYER_XRAY: bool = true;
/// Source path of the player's still figure in the asset manifest, drawn if a sheet is missing.
pub const PLAYER_SPRITE: &str = "/assets/player/block.png";
/// The player's sheets of poses, in the manifest: walking, standing, jumping, climbing,
/// swimming and the somersault of a second jump.
pub const PLAYER_WALK_SHEET: &str = "/assets/player-16/walk.png";
pub const PLAYER_IDLE_SHEET: &str = "/assets/player-16/idle.png";
pub const PLAYER_JUMP_SHEET: &str = "/assets/player-16/jump.png";
pub const PLAYER_CLIMB_SHEET: &str = "/assets/player-16/climb.png";
pub const PLAYER_SWIM_SHEET: &str = "/assets/player-16/swim.png";
pub const PLAYER_FLIP_SHEET: &str = "/assets/player-16/flip.png";
/// The blow of a gathering player, both hands brought down on what is in reach.
pub const PLAYER_GATHER_SHEET: &str = "/assets/player-16/gather.png";
/// The sheet of a player chopping with tool `tool` (an id of `items.json`): the same overhead
/// blow for every tool, one column per step of it, with the tool drawn in the right hand
/// (`artifacts/vox/player/player_chop.py`, one sheet per tool).
pub fn chop_sheet(tool: &str) -> String {
    format!("/assets/player-16/chop_{tool}.png")
}
/// The jetpack on the player's back: one column per facing, cut where the standing body hides
/// it, so it is drawn over whatever pose the body is in.
pub const PLAYER_JETPACK_SHEET: &str = "/assets/player-16/jetpack.png";
/// The sheets an animal NPC is drawn from, in the manifest, and how wide its ground shadow is
/// against the player's. Its cells are clay renders at the world's own scale, so it is drawn at
/// its sheet's size (not at `PLAYER_SCALE`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NpcArt {
    pub walk: &'static str,
    pub idle: &'static str,
    /// The five phases of a hop off the ground, for an animal that hops.
    pub jump: Option<&'static str>,
    pub shadow_scale: f64,
}

/// The beach crab: standing about and scuttling sideways.
pub const CRAB_ART: NpcArt = NpcArt {
    walk: "/assets/crab/walk.png",
    idle: "/assets/crab/idle.png",
    jump: None,
    shadow_scale: 0.9,
};

/// The meadow rabbit: sitting about, little hops along and a bigger hop now and then.
pub const RABBIT_ART: NpcArt = NpcArt {
    walk: "/assets/rabbit/walk.png",
    idle: "/assets/rabbit/idle.png",
    jump: Some("/assets/rabbit/jump.png"),
    shadow_scale: 0.75,
};

/// The white village chicken: pecking the ground standing about, and a quick walk.
pub const CHICKEN_ART: NpcArt = NpcArt {
    walk: "/assets/chicken/walk.png",
    idle: "/assets/chicken/idle.png",
    jump: None,
    shadow_scale: 0.7,
};

/// The brown village hen: the chicken's twin in another plumage.
pub const HEN_ART: NpcArt = NpcArt {
    walk: "/assets/hen/walk.png",
    idle: "/assets/hen/idle.png",
    jump: None,
    shadow_scale: 0.7,
};

/// The art of each animal.
pub fn npc_art(kind: iso::npc::NpcKind) -> NpcArt {
    match kind {
        iso::npc::NpcKind::Crab => CRAB_ART,
        iso::npc::NpcKind::Rabbit => RABBIT_ART,
        iso::npc::NpcKind::Chicken => CHICKEN_ART,
        iso::npc::NpcKind::Hen => HEN_ART,
    }
}
/// Depth added to the jetpack over the body, so the pack draws right after it.
pub const PLAYER_JETPACK_DEPTH: f64 = 0.00001;
/// How hard a landing must hit, in blocks per tick of impact, before it makes a sound.
pub const LAND_SOUND_MIN_IMPACT: f64 = 0.1;
/// Extra view the chunk cull keeps around the screen, as a fraction of it.
pub const CHUNK_CULL_MARGIN: f64 = 0.0;

/// How far this client streams chunks, below the shared defaults (1 / 2 / 3).
pub const CHUNK_RADII: ChunkRadii = ChunkRadii {
    load: 1,
    prefetch: 1,
    keep: 2,
};
/// Finite bounds for the exponential follow of an unbounded world: wide enough that the clamp
/// never engages, narrow enough to stay in range everywhere. The zoom window mirrors the
/// demo's working range.
pub(crate) const UNBOUNDED_CAMERA_LIMITS: iso::camera::CameraLimits = iso::camera::CameraLimits {
    min_zoom: 0.5,
    max_zoom: 4.0,
    bounds: iso::camera::CameraBounds {
        min_x: -1.0e17,
        min_y: -1.0e17,
        max_x: 1.0e17,
        max_y: 1.0e17,
    },
};

/// The seed the world generates from; the domain default and the tests pin the same value.
pub const WORLD_SEED: u64 = iso::terrain::WORLD_SEED;
/// Seconds a phase change takes end to end: the presentation grade crossfades and each chunk
/// re-baked for the new phase eases its shadows in, both over this one value.
pub const PHASE_TRANSITION_SECONDS: f32 = 0.6;

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
