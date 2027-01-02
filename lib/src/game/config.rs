use iso::assets::{TEMPLATE_BLOCK_HEIGHT, TEMPLATE_TILE_WIDTH};
use iso::world::ChunkRadii;

/// The game's display name: window title, the `.app` bundle name and the per-user support directory on macOS.
pub const GAME_TITLE: &str = "Yorch Adventure";
/// The one chunk the world editor loads flat and edits; the `/maker` route starts there.
pub const MAKER_CHUNK: iso::grid::ChunkCoord = iso::grid::ChunkCoord { cx: 0, cy: 0 };
/// The scene's zoom: how wide one tile is drawn, in screen pixels.
pub const PREVIEW_TILE_WIDTH: f64 = 280.0;
/// How tall one tile is drawn, in screen pixels.
pub const PREVIEW_TILE_HEIGHT: f64 = PREVIEW_TILE_WIDTH / 2.0;
/// One level of elevation, in screen pixels.
pub const PREVIEW_ELEVATION_STEP: f64 =
    PREVIEW_TILE_WIDTH * TEMPLATE_BLOCK_HEIGHT / TEMPLATE_TILE_WIDTH;
/// How much of the reference tile a coarse-pointer platform draws: the scene pulled back a little.
pub const MOBILE_ZOOM: f64 = 0.7;
/// The zoom the scene starts with, on every platform: how the reference tile metrics scale.
pub const DEFAULT_ZOOM: f64 = 0.9;
/// Most simulation milliseconds a single frame may advance the fixed step.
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

    /// The metrics for `coarse`: the reference on desktop, zoomed out a little on touch-first platforms.
    pub fn for_pointer(coarse: bool) -> Self {
        if !coarse {
            return Self::REFERENCE;
        }
        Self::REFERENCE.scaled(MOBILE_ZOOM)
    }

    /// These metrics at `zoom`: below one the scene is pulled back and more world fits on screen.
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
/// Whether an entity's sprite that hides the player thins out to show it; `false` draws every sprite solid.
pub const PLAYER_XRAY: bool = true;
/// Source path of the player's still figure in the asset manifest, drawn if a sheet is missing.
pub const PLAYER_SPRITE: &str = "/assets/player/block.png";
/// The player's sheets of poses, in the manifest: walking, standing, jumping, climbing, swimming.
pub const PLAYER_WALK_SHEET: &str = "/assets/player-16/walk.png";
pub const PLAYER_IDLE_SHEET: &str = "/assets/player-16/idle.png";
pub const PLAYER_JUMP_SHEET: &str = "/assets/player-16/jump.png";
pub const PLAYER_CLIMB_SHEET: &str = "/assets/player-16/climb.png";
pub const PLAYER_SWIM_SHEET: &str = "/assets/player-16/swim.png";
pub const PLAYER_FLIP_SHEET: &str = "/assets/player-16/flip.png";
/// The blow of a gathering player, both hands brought down on what is in reach.
pub const PLAYER_GATHER_SHEET: &str = "/assets/player-16/gather.png";
/// An overhand throw of a player that stands and of one that walks.
pub const PLAYER_THROW_SHEET: &str = "/assets/player-16/throw.png";
pub const PLAYER_THROW_WALK_SHEET: &str = "/assets/player-16/throw_walk.png";
/// The palm pushed out: the wisp sent off, a structure called up.
pub const PLAYER_CAST_SHEET: &str = "/assets/player-16/cast.png";
/// The sheet of a player chopping with tool `tool` (an id of `items.json`): the same overhead blow.
pub fn chop_sheet(tool: &str) -> String {
    format!("/assets/player-16/chop_{tool}.png")
}
/// The jetpack on the player's back: one column per facing, cut where the standing body hides it.
pub const PLAYER_JETPACK_SHEET: &str = "/assets/player-16/jetpack.png";
/// The sheets an animal NPC is drawn from, in the manifest.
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

/// The stag: grazing with its head down standing about, and a trot.
pub const DEER_ART: NpcArt = NpcArt {
    walk: "/assets/deer/walk.png",
    idle: "/assets/deer/idle.png",
    jump: None,
    shadow_scale: 1.0,
};

/// The art of each animal.
pub fn npc_art(kind: iso::npc::NpcKind) -> NpcArt {
    match kind {
        iso::npc::NpcKind::Crab => CRAB_ART,
        iso::npc::NpcKind::Rabbit => RABBIT_ART,
        iso::npc::NpcKind::Chicken => CHICKEN_ART,
        iso::npc::NpcKind::Hen => HEN_ART,
        iso::npc::NpcKind::Deer => DEER_ART,
    }
}
/// The sheets a raider is drawn from and the clay it is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaiderArt {
    pub walk: &'static str,
    pub strike: &'static str,
    pub fall: &'static str,
    /// The colour of the chips that fly off it, `0xRRGGBB`.
    pub clay: u32,
    /// The colour of the light at its feet at night, `0xRRGGBB`.
    pub glow: u32,
}

/// The art of each raider.
pub fn raider_art(kind: iso::combat::RaiderKind) -> RaiderArt {
    match kind {
        iso::combat::RaiderKind::Grunt => RaiderArt {
            walk: "/assets/raider-grunt/walk.png",
            strike: "/assets/raider-grunt/strike.png",
            fall: "/assets/raider-grunt/fall.png",
            clay: 0x7a4aa8,
            glow: 0xc58bff,
        },
        iso::combat::RaiderKind::Runner => RaiderArt {
            walk: "/assets/raider-runner/walk.png",
            strike: "/assets/raider-runner/strike.png",
            fall: "/assets/raider-runner/fall.png",
            clay: 0xe2492f,
            glow: 0xff8a5c,
        },
        iso::combat::RaiderKind::Brute => RaiderArt {
            walk: "/assets/raider-brute/walk.png",
            strike: "/assets/raider-brute/strike.png",
            fall: "/assets/raider-brute/fall.png",
            clay: 0x4f8a78,
            glow: 0x8ce8c0,
        },
        iso::combat::RaiderKind::King => RaiderArt {
            walk: "/assets/raider-king/walk.png",
            strike: "/assets/raider-king/strike.png",
            fall: "/assets/raider-king/fall.png",
            clay: 0x4a4468,
            glow: 0xffd35c,
        },
    }
}

/// How big a raider of the player's size is drawn: its sheets hold it at 0.8 of the player's resolution.
pub const RAIDER_SCALE: f64 = PLAYER_SCALE / 0.8;
/// What a helper looks like: the sheets of all it does like the player, its trade and the light at its feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HelperArt {
    pub walk: &'static str,
    pub idle: &'static str,
    pub jump: &'static str,
    pub climb: &'static str,
    pub swim: &'static str,
    pub work: &'static str,
    /// The colour of the light at its feet at night, `0xRRGGBB`.
    pub glow: u32,
}

/// The art of each helper.
pub fn helper_art(kind: iso::combat::HelperKind) -> HelperArt {
    match kind {
        iso::combat::HelperKind::Slinger => HelperArt {
            walk: "/assets/helper-slinger/walk.png",
            idle: "/assets/helper-slinger/idle.png",
            jump: "/assets/helper-slinger/jump.png",
            climb: "/assets/helper-slinger/climb.png",
            swim: "/assets/helper-slinger/swim.png",
            work: "/assets/helper-slinger/strike.png",
            glow: 0xffd08a,
        },
        iso::combat::HelperKind::Healer => HelperArt {
            walk: "/assets/helper-healer/walk.png",
            idle: "/assets/helper-healer/idle.png",
            jump: "/assets/helper-healer/jump.png",
            climb: "/assets/helper-healer/climb.png",
            swim: "/assets/helper-healer/swim.png",
            work: "/assets/helper-healer/strike.png",
            glow: 0xffc4dc,
        },
        iso::combat::HelperKind::Mason => HelperArt {
            walk: "/assets/helper-mason/walk.png",
            idle: "/assets/helper-mason/idle.png",
            jump: "/assets/helper-mason/jump.png",
            climb: "/assets/helper-mason/climb.png",
            swim: "/assets/helper-mason/swim.png",
            work: "/assets/helper-mason/strike.png",
            glow: 0xffe08a,
        },
    }
}

/// How big a helper is against the player, and how big its sheets are drawn for it: they hold 0.6 of it.
pub const HELPER_SIZE: f64 = 0.8;
pub const HELPER_SCALE: f64 = PLAYER_SCALE * HELPER_SIZE / 0.6;
/// Depth added to the jetpack over the body, so the pack draws right after it.
pub const PLAYER_JETPACK_DEPTH: f64 = 0.00001;
/// Depth added to the machine of a tower over its body, so it draws right after it.
pub const TURRET_DEPTH: f64 = 0.00001;
/// How hard a landing must hit, in blocks per tick of impact, before it makes a sound.
pub const LAND_SOUND_MIN_IMPACT: f64 = 0.1;
/// Columns per tick into a body at which a bump sounds at full volume.
pub const BUMP_LOUD_SPEED: f64 = 0.2;
/// Quietest a bump sounds.
pub const BUMP_MIN_VOLUME: f64 = 0.4;
/// Extra view the chunk cull keeps around the screen, as a fraction of it.
pub const CHUNK_CULL_MARGIN: f64 = 0.0;

/// How far this client streams chunks, below the shared defaults (1 / 2 / 3).
pub const CHUNK_RADII: ChunkRadii = ChunkRadii {
    load: 1,
    prefetch: 1,
    keep: 2,
};
/// Finite bounds for the exponential follow of an unbounded world: wide enough that the clamp never engages.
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
/// Seconds a phase change takes end to end: the presentation grade crossfades and each chunk re- baked.
pub const PHASE_TRANSITION_SECONDS: f32 = 0.6;

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;

/// The wind that moves the trees and the grass, and pushes what floats.
pub(crate) const WIND: iso_engine::wind::WindConfig = iso_engine::wind::WindConfig::DEFAULT;
