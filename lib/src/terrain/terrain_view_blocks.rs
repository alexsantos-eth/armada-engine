use std::rc::Rc;

use iso::assets::{
    GROUND_EDGE_BLOCK_SOURCES, GROUND_EDGE_LAYER_BLOCK_SOURCES, GROUND_SAND_EDGE_BLOCK_SOURCES,
    SAND_EDGE_BLOCK_SOURCES, SNOW_PATH_BLOCK_SOURCES, SNOW_WIDE_PATH_BLOCK_SOURCES,
    SNOW_WIDE_TAPER_BLOCK_SOURCES, STAIRS_BLOCK_SOURCES, WIDE_PATH_BLOCK_SOURCES,
    WIDE_TAPER_BLOCK_SOURCES, WIDE_TAPER_PAIRS, path_sprite_source, terrain_sprite_source,
};
use iso::grid::WorldCoord;
use iso::terrain::{TerrainColumn, TerrainMaterial};
use iso::world::ChunkManager;
use iso_engine::blocks::{
    BlockArt, BlockConfig, BlockLook, BlockPick, BlockPlace, BlockSet, BlockWorld, MaskArt, RoadArt,
};
use iso_engine::sprites::ShadeLattice;
use iso_engine::water::WaterCell;
use macroquad::color::Color;

use crate::game::ground::WaterField;
use crate::lighting::shadow_view::ShadowScene;
use crate::terrain::terrain_view::MATERIALS;
use crate::terrain::terrain_view_appearance::TerrainLook;

/// Terrain draws below everything that stands on it.
pub const TERRAIN_LAYER: i32 = BlockConfig::DEFAULT.layer;

/// The artwork of edge blocks, whose sources start at the mask `1`.
fn edges(sources: &[&str; 15], art: &impl Fn(&str) -> Option<BlockArt>) -> MaskArt {
    MaskArt::new(|mask| art(sources[usize::from(mask).checked_sub(1)?]))
}

/// The blocks of the ground, resolved once against the atlas: those of bare land and the roads laid in snow.
pub struct TerrainFrames {
    blocks: BlockSet<TerrainMaterial>,
    snow_roads: RoadArt,
}

impl TerrainFrames {
    /// Resolves every block with `art`, and says which materials and which path blocks it lacks.
    pub fn new(art: impl Fn(&str) -> Option<BlockArt>) -> (Self, Vec<TerrainMaterial>, Vec<u8>) {
        let mut blocks = BlockSet::new();
        let mut missing = Vec::new();
        for material in MATERIALS {
            match art(terrain_sprite_source(material)) {
                Some(art) => blocks = blocks.with_plain(material, art),
                None => missing.push(material),
            }
        }
        for (side, source) in STAIRS_BLOCK_SOURCES {
            if let Some(art) = art(source) {
                blocks = blocks.with_stairs(side, art);
            }
        }
        let paths = MaskArt::new(|mask| art(path_sprite_source(mask)));
        let missing_paths = (0..16).filter(|mask| paths.get(*mask).is_none()).collect();
        let tapers = |sources: &[&str; 16]| {
            let found = WIDE_TAPER_PAIRS.iter().zip(sources);
            found
                .filter_map(|(pair, source)| Some((*pair, art(source)?)))
                .collect::<Vec<_>>()
        };
        let wide = MaskArt::new(|mask| art(WIDE_PATH_BLOCK_SOURCES[usize::from(mask)]));
        let roads = RoadArt::new(paths)
            .with_wide(wide)
            .with_tapers(tapers(&WIDE_TAPER_BLOCK_SOURCES));
        let snow = MaskArt::new(|mask| {
            art(SNOW_PATH_BLOCK_SOURCES[usize::from(mask)]).or_else(|| paths.get(mask))
        });
        let wide = MaskArt::new(|mask| art(SNOW_WIDE_PATH_BLOCK_SOURCES[usize::from(mask)]));
        let snow_roads = RoadArt::new(snow)
            .with_wide(wide)
            .with_tapers(tapers(&SNOW_WIDE_TAPER_BLOCK_SOURCES));
        use TerrainMaterial::{Grass, Ground, Sand};
        let blocks = blocks
            .with_roads(roads)
            .with_blend(Grass, Ground, edges(&GROUND_EDGE_BLOCK_SOURCES, &art))
            .with_blend(Grass, Sand, edges(&SAND_EDGE_BLOCK_SOURCES, &art))
            .with_blend(Ground, Sand, edges(&GROUND_SAND_EDGE_BLOCK_SOURCES, &art))
            .with_road_patches(Ground, edges(&GROUND_EDGE_LAYER_BLOCK_SOURCES, &art));
        (Self { blocks, snow_roads }, missing, missing_paths)
    }
}

/// The blocks of the ground as the biomes and the maker dress them.
pub struct DressedTerrain<'a> {
    /// The artwork of each block.
    pub frames: &'a TerrainFrames,
    /// The tints, the plants and the snow.
    pub look: &'a TerrainLook,
}

impl BlockLook for DressedTerrain<'_> {
    type Material = TerrainMaterial;

    fn pick<W: BlockWorld<Material = TerrainMaterial>>(
        &self,
        place: &BlockPlace<'_, W>,
    ) -> Option<BlockPick<TerrainMaterial>> {
        let blocks = &self.frames.blocks;
        let WorldCoord { x, y } = place.cell();
        let snowy = self.look.is_snowy(x, y);
        let special = match place.material {
            _ if !place.on_top => None,
            TerrainMaterial::Path if snowy => self.frames.snow_roads.pick(place.road()),
            TerrainMaterial::Path | TerrainMaterial::Stairs => return blocks.pick(place),
            TerrainMaterial::Grass | TerrainMaterial::Ground if !snowy => {
                if let Some(blend) = blocks.blend(place) {
                    return Some(blend);
                }
                self.look.top(place.material, x, y)
            }
            material => self.look.top(material, x, y),
        };
        let plain = blocks.plain(place.material)?;
        let art = special
            .or_else(|| self.look.plain(place.material, x, y))
            .unwrap_or(plain);
        Some(art.into())
    }

    fn tint(&self, material: TerrainMaterial, cell: WorldCoord) -> Color {
        self.look.tint(material, cell.x, cell.y)
    }

    fn reach(&self) -> (f64, f64) {
        self.frames.blocks.reach()
    }
}

/// The world as the blocks of the engine read it.
pub struct TerrainLand<'a> {
    /// The columns.
    pub manager: &'a ChunkManager,
    /// The water of this frame.
    pub water: &'a WaterField,
    /// The baked shadows, for the stairs.
    pub shadows: Option<&'a ShadowScene>,
}

impl BlockWorld for TerrainLand<'_> {
    type Material = TerrainMaterial;

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        self.manager.column_at(cell.x, cell.y)
    }

    fn water_at(&self, cell: WorldCoord) -> Option<WaterCell> {
        self.water.at(cell.x, cell.y)
    }

    fn shade_on_stairs(&self, cell: WorldCoord) -> Option<Rc<ShadeLattice>> {
        let chunk = iso::grid::to_chunk_coord(cell);
        self.shadows?.shade_on_stairs(chunk, cell)
    }
}

#[cfg(test)]
#[path = "terrain_view_blocks.test.rs"]
mod tests;
