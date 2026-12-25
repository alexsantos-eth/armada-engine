use crate::grid::WorldCoord;
use crate::terrain::TerrainMaterial;

/// Source path of the block asset that draws `material`.
pub fn terrain_sprite_source(material: TerrainMaterial) -> &'static str {
    match material {
        TerrainMaterial::Water => "/assets/water/block.png",
        TerrainMaterial::Sand => "/assets/sand/block.png",
        TerrainMaterial::Ground => "/assets/ground/block.png",
        TerrainMaterial::Grass => "/assets/grass/block.png",
        TerrainMaterial::Ice => "/assets/ice/block.png",
        TerrainMaterial::Path | TerrainMaterial::Stairs => PATH_BLOCK_SOURCES[0],
    }
}

/// Source paths of the path block for every connection mask: bit `1` joins +x, `2` +y, `4` -x and `8` -y.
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

/// Source paths of the grass block whose corners touch ground, by corner mask `1..=15` (index `mask - 1`).
pub const GROUND_EDGE_BLOCK_SOURCES: [&str; 15] = [
    "/assets/groundedge/block_1.png",
    "/assets/groundedge/block_2.png",
    "/assets/groundedge/block_3.png",
    "/assets/groundedge/block_4.png",
    "/assets/groundedge/block_5.png",
    "/assets/groundedge/block_6.png",
    "/assets/groundedge/block_7.png",
    "/assets/groundedge/block_8.png",
    "/assets/groundedge/block_9.png",
    "/assets/groundedge/block_10.png",
    "/assets/groundedge/block_11.png",
    "/assets/groundedge/block_12.png",
    "/assets/groundedge/block_13.png",
    "/assets/groundedge/block_14.png",
    "/assets/groundedge/block_15.png",
];

/// Source path of the grass block for the ground-corner `mask`, or `None` when no corner touches ground.
pub fn ground_edge_sprite_source(mask: u8) -> Option<&'static str> {
    let mask = usize::from(mask & 0b1111);
    mask.checked_sub(1)
        .map(|index| GROUND_EDGE_BLOCK_SOURCES[index])
}

/// The blocks of the two-column road, by connection mask.
pub const WIDE_PATH_BLOCK_SOURCES: [&str; 16] = [
    "/assets/widepath/block_0.png",
    "/assets/widepath/block_1.png",
    "/assets/widepath/block_2.png",
    "/assets/widepath/block_3.png",
    "/assets/widepath/block_4.png",
    "/assets/widepath/block_5.png",
    "/assets/widepath/block_6.png",
    "/assets/widepath/block_7.png",
    "/assets/widepath/block_8.png",
    "/assets/widepath/block_9.png",
    "/assets/widepath/block_10.png",
    "/assets/widepath/block_11.png",
    "/assets/widepath/block_12.png",
    "/assets/widepath/block_13.png",
    "/assets/widepath/block_14.png",
    "/assets/widepath/block_15.png",
];

/// The same paths laid in snow, for the snowy biomes.
pub const SNOW_PATH_BLOCK_SOURCES: [&str; 16] = [
    "/assets/snowpath/block_0.png",
    "/assets/snowpath/block_1.png",
    "/assets/snowpath/block_2.png",
    "/assets/snowpath/block_3.png",
    "/assets/snowpath/block_4.png",
    "/assets/snowpath/block_5.png",
    "/assets/snowpath/block_6.png",
    "/assets/snowpath/block_7.png",
    "/assets/snowpath/block_8.png",
    "/assets/snowpath/block_9.png",
    "/assets/snowpath/block_10.png",
    "/assets/snowpath/block_11.png",
    "/assets/snowpath/block_12.png",
    "/assets/snowpath/block_13.png",
    "/assets/snowpath/block_14.png",
    "/assets/snowpath/block_15.png",
];

/// The two-column road laid in snow, by connection mask (see [`WIDE_PATH_BLOCK_SOURCES`]).
pub const SNOW_WIDE_PATH_BLOCK_SOURCES: [&str; 16] = [
    "/assets/snowwidepath/block_0.png",
    "/assets/snowwidepath/block_1.png",
    "/assets/snowwidepath/block_2.png",
    "/assets/snowwidepath/block_3.png",
    "/assets/snowwidepath/block_4.png",
    "/assets/snowwidepath/block_5.png",
    "/assets/snowwidepath/block_6.png",
    "/assets/snowwidepath/block_7.png",
    "/assets/snowwidepath/block_8.png",
    "/assets/snowwidepath/block_9.png",
    "/assets/snowwidepath/block_10.png",
    "/assets/snowwidepath/block_11.png",
    "/assets/snowwidepath/block_12.png",
    "/assets/snowwidepath/block_13.png",
    "/assets/snowwidepath/block_14.png",
    "/assets/snowwidepath/block_15.png",
];

/// Source path of the stairs block for every direction a flight climbs toward, in the contract order.
pub const STAIRS_BLOCK_SOURCES: [(WorldCoord, &str); 4] = [
    (WorldCoord { x: 1, y: 0 }, "/assets/stairs/block_px.png"),
    (WorldCoord { x: 0, y: 1 }, "/assets/stairs/block_py.png"),
    (WorldCoord { x: -1, y: 0 }, "/assets/stairs/block_nx.png"),
    (WorldCoord { x: 0, y: -1 }, "/assets/stairs/block_ny.png"),
];

/// Source path of the stairs block whose flight climbs toward `direction`, or `None` when that is not one.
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

#[cfg(test)]
#[path = "terrain_sprites.test.rs"]
mod tests;
