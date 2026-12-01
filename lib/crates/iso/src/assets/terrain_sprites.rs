//! Which rasterized asset draws each terrain material.

use crate::grid::WorldCoord;
use crate::terrain::TerrainMaterial;

/// Source path of the block asset that draws `material`.
pub fn terrain_sprite_source(material: TerrainMaterial) -> &'static str {
    match material {
        TerrainMaterial::Water => "/assets/water/block.png",
        TerrainMaterial::Sand => "/assets/sand/block.png",
        TerrainMaterial::Ground => "/assets/ground/block.png",
        TerrainMaterial::Grass => "/assets/grass/block.png",
        TerrainMaterial::Path | TerrainMaterial::Stairs => PATH_BLOCK_SOURCES[0],
    }
}

/// Source paths of the path block for every connection mask: bit `1` joins +x, `2` +y, `4` -x and
/// `8` -y, so the index is the mask itself.
pub const PATH_BLOCK_SOURCES: [&str; 16] = [
    "/assets/path/block_0.png",
    "/assets/path/block_1.png",
    "/assets/path/block_2.png",
    "/assets/path/block_3.png",
    "/assets/path/block_4.png",
    "/assets/path/block_5.png",
    "/assets/path/block_6.png",
    "/assets/path/block_7.png",
    "/assets/path/block_8.png",
    "/assets/path/block_9.png",
    "/assets/path/block_10.png",
    "/assets/path/block_11.png",
    "/assets/path/block_12.png",
    "/assets/path/block_13.png",
    "/assets/path/block_14.png",
    "/assets/path/block_15.png",
];

/// Source paths of the grass block whose far edges drop away, by ledge mask: bit `1` is a drop at
/// +x and `2` at +y, so the index is the mask less one (see `ledge_mask`).
pub const LEDGE_BLOCK_SOURCES: [&str; 3] = [
    "/assets/grass/ledge_1.png",
    "/assets/grass/ledge_2.png",
    "/assets/grass/ledge_3.png",
];

/// Source path of the grass block for ledge `mask` (only the low two bits count), or `None` when
/// no side drops.
pub fn ledge_sprite_source(mask: u8) -> Option<&'static str> {
    LEDGE_BLOCK_SOURCES
        .get(usize::from(mask & 0b11).checked_sub(1)?)
        .copied()
}

/// Source path of the stairs block for every direction a flight climbs toward, in the contract
/// order (+x, +y, -x, -y).
pub const STAIRS_BLOCK_SOURCES: [(WorldCoord, &str); 4] = [
    (WorldCoord { x: 1, y: 0 }, "/assets/stairs/block_px.png"),
    (WorldCoord { x: 0, y: 1 }, "/assets/stairs/block_py.png"),
    (WorldCoord { x: -1, y: 0 }, "/assets/stairs/block_nx.png"),
    (WorldCoord { x: 0, y: -1 }, "/assets/stairs/block_ny.png"),
];

/// Source path of the stairs block whose flight climbs toward `direction`, or `None` when that is
/// not one of the four sides.
pub fn stairs_sprite_source(direction: WorldCoord) -> Option<&'static str> {
    STAIRS_BLOCK_SOURCES
        .iter()
        .find(|(step, _)| *step == direction)
        .map(|(_, source)| *source)
}

/// Source path of the path block for `mask` (only the low four bits are meaningful).
pub fn path_sprite_source(mask: u8) -> &'static str {
    PATH_BLOCK_SOURCES[usize::from(mask & 0b1111)]
}

/// Source path of the reflection asset drawn exactly as the water shows `material`, or `None` for
/// the water itself.
pub fn terrain_reflection_source(material: TerrainMaterial) -> Option<&'static str> {
    match material {
        TerrainMaterial::Water => None,
        TerrainMaterial::Sand => Some("/assets/sand/block_reflection.png"),
        TerrainMaterial::Ground => Some("/assets/ground/block_reflection.png"),
        TerrainMaterial::Grass => Some("/assets/grass/block_reflection.png"),
        TerrainMaterial::Path | TerrainMaterial::Stairs => {
            Some("/assets/path/block_reflection.png")
        }
    }
}

#[cfg(test)]
#[path = "terrain_sprites.test.rs"]
mod tests;
