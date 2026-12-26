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

/// Source paths of the patch of earth laid over a road's lawn rim, by corner mask `1..=15` (index `mask - 1`).
pub const GROUND_EDGE_LAYER_BLOCK_SOURCES: [&str; 15] = [
    "/assets/groundedgelayer/block_1.png",
    "/assets/groundedgelayer/block_2.png",
    "/assets/groundedgelayer/block_3.png",
    "/assets/groundedgelayer/block_4.png",
    "/assets/groundedgelayer/block_5.png",
    "/assets/groundedgelayer/block_6.png",
    "/assets/groundedgelayer/block_7.png",
    "/assets/groundedgelayer/block_8.png",
    "/assets/groundedgelayer/block_9.png",
    "/assets/groundedgelayer/block_10.png",
    "/assets/groundedgelayer/block_11.png",
    "/assets/groundedgelayer/block_12.png",
    "/assets/groundedgelayer/block_13.png",
    "/assets/groundedgelayer/block_14.png",
    "/assets/groundedgelayer/block_15.png",
];

/// Source path of the earth patch for the ground-corner `mask`, or `None` when no corner touches ground.
pub fn ground_edge_layer_sprite_source(mask: u8) -> Option<&'static str> {
    let mask = usize::from(mask & 0b1111);
    mask.checked_sub(1)
        .map(|index| GROUND_EDGE_LAYER_BLOCK_SOURCES[index])
}

/// The `(wide, narrow)` side masks of the wide road blocks that join a one-column road, in sprite order.
pub const WIDE_TAPER_PAIRS: [(u8, u8); 16] = [
    (3, 4),
    (3, 8),
    (3, 12),
    (6, 1),
    (6, 8),
    (6, 9),
    (7, 8),
    (9, 2),
    (9, 4),
    (9, 6),
    (11, 4),
    (12, 1),
    (12, 2),
    (12, 3),
    (13, 2),
    (14, 1),
];

/// Wide road blocks whose `narrow` sides taper to a one-column road, by `WIDE_TAPER_PAIRS` index.
pub const WIDE_TAPER_BLOCK_SOURCES: [&str; 16] = [
    "/assets/widetaper/block_52.png",
    "/assets/widetaper/block_56.png",
    "/assets/widetaper/block_60.png",
    "/assets/widetaper/block_97.png",
    "/assets/widetaper/block_104.png",
    "/assets/widetaper/block_105.png",
    "/assets/widetaper/block_120.png",
    "/assets/widetaper/block_146.png",
    "/assets/widetaper/block_148.png",
    "/assets/widetaper/block_150.png",
    "/assets/widetaper/block_180.png",
    "/assets/widetaper/block_193.png",
    "/assets/widetaper/block_194.png",
    "/assets/widetaper/block_195.png",
    "/assets/widetaper/block_210.png",
    "/assets/widetaper/block_225.png",
];

/// The same tapers laid in snow.
pub const SNOW_WIDE_TAPER_BLOCK_SOURCES: [&str; 16] = [
    "/assets/snowwidetaper/block_52.png",
    "/assets/snowwidetaper/block_56.png",
    "/assets/snowwidetaper/block_60.png",
    "/assets/snowwidetaper/block_97.png",
    "/assets/snowwidetaper/block_104.png",
    "/assets/snowwidetaper/block_105.png",
    "/assets/snowwidetaper/block_120.png",
    "/assets/snowwidetaper/block_146.png",
    "/assets/snowwidetaper/block_148.png",
    "/assets/snowwidetaper/block_150.png",
    "/assets/snowwidetaper/block_180.png",
    "/assets/snowwidetaper/block_193.png",
    "/assets/snowwidetaper/block_194.png",
    "/assets/snowwidetaper/block_195.png",
    "/assets/snowwidetaper/block_210.png",
    "/assets/snowwidetaper/block_225.png",
];

/// Index in `WIDE_TAPER_PAIRS` of a wide road cell joined wide on `wide` and to a one-column road on `narrow`.
pub fn wide_taper_index(wide: u8, narrow: u8) -> Option<usize> {
    WIDE_TAPER_PAIRS
        .iter()
        .position(|&pair| pair == (wide & 0b1111, narrow & 0b1111))
}

/// Grass blocks whose corners touch sand, by corner mask `1..=15` (index `mask - 1`).
pub const SAND_EDGE_BLOCK_SOURCES: [&str; 15] = [
    "/assets/sandedge/block_1.png",
    "/assets/sandedge/block_2.png",
    "/assets/sandedge/block_3.png",
    "/assets/sandedge/block_4.png",
    "/assets/sandedge/block_5.png",
    "/assets/sandedge/block_6.png",
    "/assets/sandedge/block_7.png",
    "/assets/sandedge/block_8.png",
    "/assets/sandedge/block_9.png",
    "/assets/sandedge/block_10.png",
    "/assets/sandedge/block_11.png",
    "/assets/sandedge/block_12.png",
    "/assets/sandedge/block_13.png",
    "/assets/sandedge/block_14.png",
    "/assets/sandedge/block_15.png",
];

/// Ground blocks whose corners touch sand, by corner mask `1..=15` (index `mask - 1`).
pub const GROUND_SAND_EDGE_BLOCK_SOURCES: [&str; 15] = [
    "/assets/groundsandedge/block_1.png",
    "/assets/groundsandedge/block_2.png",
    "/assets/groundsandedge/block_3.png",
    "/assets/groundsandedge/block_4.png",
    "/assets/groundsandedge/block_5.png",
    "/assets/groundsandedge/block_6.png",
    "/assets/groundsandedge/block_7.png",
    "/assets/groundsandedge/block_8.png",
    "/assets/groundsandedge/block_9.png",
    "/assets/groundsandedge/block_10.png",
    "/assets/groundsandedge/block_11.png",
    "/assets/groundsandedge/block_12.png",
    "/assets/groundsandedge/block_13.png",
    "/assets/groundsandedge/block_14.png",
    "/assets/groundsandedge/block_15.png",
];

/// Source path of the grass block for the sand-corner `mask`, or `None` when no corner touches sand.
pub fn sand_edge_sprite_source(mask: u8) -> Option<&'static str> {
    let index = usize::from(mask & 0b1111).checked_sub(1)?;
    Some(SAND_EDGE_BLOCK_SOURCES[index])
}

/// Source path of the ground block for the sand-corner `mask`, or `None` when no corner touches sand.
pub fn ground_sand_edge_sprite_source(mask: u8) -> Option<&'static str> {
    let index = usize::from(mask & 0b1111).checked_sub(1)?;
    Some(GROUND_SAND_EDGE_BLOCK_SOURCES[index])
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
