//! Terrain drawn with the atlas block sprites.

use iso::assets::{
    InkBox, SNOW_PATH_BLOCK_SOURCES, SNOW_WIDE_PATH_BLOCK_SOURCES, STAIRS_BLOCK_SOURCES,
    SpriteFrame, SpriteLayout, WIDE_PATH_BLOCK_SOURCES, ink_layout, path_sprite_source,
    terrain_sprite_source,
};
use iso::grid::WorldCoord;
use iso::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_block};
use iso::terrain::{
    TerrainColumn, TerrainMaterial, connection_mask, is_wide_road, stairs_direction,
};

use crate::assets::sprites::{ATLAS_TEXTURE, ShadeLattice, SpriteAtlas, SpriteDraw, ground_key};
use crate::terrain::terrain_view::{MATERIAL_SLOTS, MATERIALS, slot};
use crate::terrain::terrain_view_appearance::TerrainLook;
use crate::water::reflection_view::{REFLECTION_LAYER, WaterCell};
use iso::scene_order::DrawKey;
use iso::water::cell_top;
use std::rc::Rc;

/// Terrain draws below everything that stands on it.
pub const TERRAIN_LAYER: i32 = 0;

/// How far below its surface a column is ever stacked.
const MAX_EXPOSED_BLOCKS: i32 = 10;
/// How near the shore a corner of water lies, in cells, for its cell to carry foam.
const FOAM_REACH: f32 = 1.0;
/// How high up the bank's face a wave's foam can climb, in blocks.
const WALL_FOAM_HEIGHT: f64 = 0.55;

/// The atlas frame for each terrain material and where its artwork sits, resolved once at startup.
pub struct TerrainFrames {
    frames: [Option<(SpriteFrame, InkBox)>; MATERIAL_SLOTS],
    path_frames: [Option<(SpriteFrame, InkBox)>; 16],
    snow_path_frames: [Option<(SpriteFrame, InkBox)>; 16],
    wide_path_frames: [Option<(SpriteFrame, InkBox)>; 16],
    snow_wide_path_frames: [Option<(SpriteFrame, InkBox)>; 16],
    stairs_frames: [Option<(SpriteFrame, InkBox)>; STAIRS_BLOCK_SOURCES.len()],
}

impl TerrainFrames {
    /// Resolves every material against the atlas.
    pub fn new(atlas: &SpriteAtlas) -> (Self, Vec<TerrainMaterial>, Vec<u8>) {
        let mut frames = [None; MATERIAL_SLOTS];
        let mut missing = Vec::new();
        for material in MATERIALS {
            match atlas
                .asset(terrain_sprite_source(material))
                .and_then(|asset| Some((asset.frame, asset.ink?)))
            {
                Some((frame, ink)) => frames[slot(material)] = Some((frame, ink)),
                None => missing.push(material),
            }
        }
        let mut path_frames = [None; 16];
        let mut missing_paths = Vec::new();
        for mask in 0..16u8 {
            let source = path_sprite_source(mask);
            match atlas
                .asset(source)
                .and_then(|asset| Some((asset.frame, asset.ink?)))
            {
                Some((frame, ink)) => path_frames[usize::from(mask)] = Some((frame, ink)),
                None => missing_paths.push(mask),
            }
        }
        let mut snow_path_frames = [None; 16];
        for mask in 0..16usize {
            snow_path_frames[mask] = atlas
                .asset(SNOW_PATH_BLOCK_SOURCES[mask])
                .and_then(|asset| Some((asset.frame, asset.ink?)));
        }
        let mut wide_path_frames = [None; 16];
        for mask in 0..16usize {
            wide_path_frames[mask] = atlas
                .asset(WIDE_PATH_BLOCK_SOURCES[mask])
                .and_then(|asset| Some((asset.frame, asset.ink?)));
        }
        let mut snow_wide_path_frames = [None; 16];
        for mask in 0..16usize {
            snow_wide_path_frames[mask] = atlas
                .asset(SNOW_WIDE_PATH_BLOCK_SOURCES[mask])
                .and_then(|asset| Some((asset.frame, asset.ink?)));
        }
        let mut stairs_frames = [None; STAIRS_BLOCK_SOURCES.len()];
        for (index, (_, source)) in STAIRS_BLOCK_SOURCES.iter().enumerate() {
            stairs_frames[index] = atlas
                .asset(source)
                .and_then(|asset| Some((asset.frame, asset.ink?)));
        }
        (
            Self {
                frames,
                path_frames,
                snow_path_frames,
                wide_path_frames,
                snow_wide_path_frames,
                stairs_frames,
            },
            missing,
            missing_paths,
        )
    }

    pub fn frame(&self, material: TerrainMaterial) -> Option<(SpriteFrame, InkBox)> {
        self.frames[slot(material)]
    }

    /// The path block artwork whose strips join the sides of connection mask `mask`.
    pub fn path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {
        self.path_frames[usize::from(mask & 0b1111)]
    }

    /// The path block of `mask` laid in snow, or the plain one where the atlas has none.
    pub fn snow_path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {
        self.snow_path_frames[usize::from(mask & 0b1111)].or_else(|| self.path(mask))
    }

    /// The block of a two-column road for `mask`, or the plain path where the atlas has none.
    pub fn wide_path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {
        self.wide_path_frames[usize::from(mask & 0b1111)].or_else(|| self.path(mask))
    }

    /// The two-column road of `mask` laid in snow, or the plain snow path where the atlas has none.
    pub fn snow_wide_path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {
        self.snow_wide_path_frames[usize::from(mask & 0b1111)].or_else(|| self.snow_path(mask))
    }

    /// The stairs block artwork whose flight climbs toward `direction`.
    pub fn stairs(&self, direction: WorldCoord) -> Option<(SpriteFrame, InkBox)> {
        let index = STAIRS_BLOCK_SOURCES
            .iter()
            .position(|(step, _)| *step == direction)?;
        self.stairs_frames[index]
    }

    /// How far the artwork of any of these materials reaches above and below the ground it stands
    /// on, in screen pixels.
    fn reach(&self, tile_width: f64) -> (f64, f64) {
        self.frames
            .iter()
            .flatten()
            .fold((0.0f64, 0.0f64), |(up, down), (_, ink)| {
                (
                    up.max(-ink.y * tile_width),
                    down.max((ink.y + ink.height) * tile_width),
                )
            })
    }
}

/// How the world answers about the cells around a column: their streaming height, the water, if
/// any, that lies on them, and the surface each of them carries, which the path blocks read to pick
/// their connection mask.
pub struct Surroundings<H, W, S, T>
where
    H: Fn(WorldCoord) -> Option<i32>,
    W: Fn(i32, i32) -> Option<WaterCell>,
    S: Fn(WorldCoord) -> Option<TerrainMaterial>,
    T: Fn(WorldCoord) -> Option<Rc<ShadeLattice>>,
{
    /// The streaming height of the column at `coord`, or `None` when it is not loaded.
    pub height_at: H,
    /// The water cell at `(x, y)`, or `None` when the cell is dry.
    pub water_at: W,
    /// The surface of the column at `coord`, or `None` when it is not loaded.
    pub surface_at: S,
    /// The shadow on the stairs at `coord`, which the stairs sprite is drawn with.
    pub stairs_shade: T,
}

/// Queues the sprites for `columns`, which the caller sorts and draws with everything else.
pub fn collect_terrain_sprites<H, W, S, T>(
    columns: &[TerrainColumn],
    projection: ProjectionConfig,
    frames: &TerrainFrames,
    look: &TerrainLook,
    surroundings: Surroundings<H, W, S, T>,
    screen: (f64, f64),
    out: &mut Vec<SpriteDraw>,
) where
    H: Fn(WorldCoord) -> Option<i32>,
    W: Fn(i32, i32) -> Option<WaterCell>,
    S: Fn(WorldCoord) -> Option<TerrainMaterial>,
    T: Fn(WorldCoord) -> Option<Rc<ShadeLattice>>,
{
    let Surroundings {
        height_at,
        water_at,
        surface_at,
        stairs_shade,
    } = surroundings;
    let step = projection
        .elevation_step
        .unwrap_or(projection.tile_height / 2.0);
    let (screen_w, screen_h) = screen;
    let half_tile = projection.tile_width / 2.0;
    let (above, below) = frames.reach(projection.tile_width);
    let below = below + f64::from(MAX_EXPOSED_BLOCKS) * step;

    for &column in columns {
        let centre = GridPoint {
            x: f64::from(column.coord.x) + 0.5,
            y: f64::from(column.coord.y) + 0.5,
        };
        let top = project_block(centre, f64::from(column.elevation), projection);
        if top.screen_x + half_tile < 0.0
            || top.screen_x - half_tile > screen_w
            || top.screen_y + below < 0.0
            || top.screen_y - above > screen_h
        {
            continue;
        }

        let flank_y = height_at(WorldCoord {
            x: column.coord.x,
            y: column.coord.y.saturating_sub(1),
        });
        let flank_x = height_at(WorldCoord {
            x: column.coord.x.saturating_sub(1),
            y: column.coord.y,
        });
        let across = height_at(WorldCoord {
            x: column.coord.x.saturating_sub(1),
            y: column.coord.y.saturating_sub(1),
        });
        let floor = exposed_floor(column.elevation, [flank_y, flank_x, across]);

        // What the water in front covers of this column's side: the sprite of a block that far down
        // would be drawn over the water instead of under it.
        let covered = [
            (column.coord.x, column.coord.y.saturating_sub(1)),
            (column.coord.x.saturating_sub(1), column.coord.y),
        ]
        .into_iter()
        .filter_map(|(x, y)| water_at(x, y))
        .map(|water| water.elevation)
        .fold(f64::NEG_INFINITY, f64::max);
        for block in column.blocks_from(floor) {
            if column.surface != TerrainMaterial::Water && f64::from(block.elevation) <= covered {
                continue;
            }
            let Some((frame, ink)) = frames.frame(block.material) else {
                continue;
            };
            let on_top = block.elevation == column.elevation;
            let (frame, ink) = if on_top && block.material == TerrainMaterial::Stairs {
                stairs_direction(column.coord, column.elevation, |at| {
                    Some((surface_at(at)?, height_at(at)?))
                })
                .and_then(|direction| frames.stairs(direction))
                .unwrap_or((frame, ink))
            } else if on_top && block.material == TerrainMaterial::Path {
                let mask = connection_mask(column.coord, &surface_at);
                let snowy = look.is_snowy(column.coord.x, column.coord.y);
                let wide = is_wide_road(column.coord, &surface_at);
                if snowy && wide {
                    frames.snow_wide_path(mask)
                } else if snowy {
                    frames.snow_path(mask)
                } else if wide {
                    frames.wide_path(mask)
                } else {
                    frames.path(mask)
                }
                .unwrap_or((frame, ink))
            } else {
                let (x, y) = (column.coord.x, column.coord.y);
                on_top
                    .then(|| look.top(block.material, x, y))
                    .flatten()
                    .or_else(|| look.plain(block.material, x, y))
                    .unwrap_or((frame, ink))
            };
            let tint = look.tint(block.material, column.coord.x, column.coord.y);
            let anchor = ScreenPoint {
                x: top.screen_x,
                y: top.screen_y + f64::from(column.elevation - block.elevation + 1) * step,
            };
            let layout = seam_bleed(ink_layout(anchor, ink, projection.tile_width));
            if !SpriteAtlas::on_screen_in(layout, (screen_w as f32, screen_h as f32)) {
                continue;
            }
            let key = ground_key(
                centre.x,
                centre.y,
                f64::from(block.elevation),
                TERRAIN_LAYER,
                projection.tile_height,
            );
            // A water top is painted whole by the shader: the block's own sprite is drawn only for the
            // sides that show over a lower neighbour, since its top edge would show through the seams.
            let sides_hidden = on_top
                && block.material == TerrainMaterial::Water
                && [flank_y, flank_x, across]
                    .iter()
                    .all(|flank| flank.is_some_and(|height| height >= column.elevation));
            if !sides_hidden {
                // Stairs do not fill their cell, so the shadow on them is cut to their own outline.
                let shaded = (on_top && block.material == TerrainMaterial::Stairs)
                    .then(|| stairs_shade(column.coord))
                    .flatten();
                let draw = match shaded {
                    Some(shade) => SpriteDraw::shaded(key, ATLAS_TEXTURE, frame, layout, shade),
                    None => SpriteDraw::tinted(key, ATLAS_TEXTURE, frame, layout, tint),
                };
                out.push(draw.on_surface(f64::from(column.elevation)));
            }
            if on_top
                && block.material == TerrainMaterial::Water
                && let Some(water) = water_at(column.coord.x, column.coord.y)
            {
                let (x, y) = (column.coord.x as f32, column.coord.y as f32);
                out.push(
                    SpriteDraw::water(
                        key,
                        cell_top((column.coord.x, column.coord.y), water.level, projection),
                        [(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)],
                        water.shore,
                    )
                    .on_surface(f64::from(column.elevation)),
                );
                // Where the bank rises from the water, its face carries the lap of the waves.
                let foam_key = DrawKey {
                    layer: REFLECTION_LAYER + 1,
                    ..ground_key(
                        centre.x,
                        centre.y,
                        water.elevation,
                        REFLECTION_LAYER,
                        projection.tile_height,
                    )
                };
                for (edge, offset) in [
                    (((0.0, 1.0), (1.0, 1.0)), (0, 1)),
                    (((1.0, 0.0), (1.0, 1.0)), (1, 0)),
                ] {
                    let bank = WorldCoord {
                        x: column.coord.x + offset.0,
                        y: column.coord.y + offset.1,
                    };
                    if height_at(bank).is_none_or(|height| f64::from(height) <= water.elevation) {
                        continue;
                    }
                    let [(ax, ay), (bx, by)] = [edge.0, edge.1].map(|(dx, dy)| {
                        let at = project_block(
                            GridPoint {
                                x: f64::from(column.coord.x) + dx,
                                y: f64::from(column.coord.y) + dy,
                            },
                            water.level,
                            projection,
                        );
                        (at.screen_x, at.screen_y)
                    });
                    let rise = WALL_FOAM_HEIGHT * step;
                    // Run along the bank by x on one face and by y on the other, a phase apart.
                    let (s0, s1) = if offset.1 == 1 {
                        (x, x + 1.0)
                    } else {
                        (y + 37.0, y + 38.0)
                    };
                    out.push(SpriteDraw::wall_foam(
                        foam_key,
                        [(ax, ay), (bx, by), (bx, by - rise), (ax, ay - rise)],
                        [
                            (s0, 0.0),
                            (s1, 0.0),
                            (s1, WALL_FOAM_HEIGHT as f32),
                            (s0, WALL_FOAM_HEIGHT as f32),
                        ],
                    ));
                }
                if water.shore.iter().any(|&reach| reach < FOAM_REACH) {
                    // Laid after what the water mirrors, so the reflection ends under the foam.
                    out.push(
                        SpriteDraw::foam(
                            DrawKey {
                                layer: REFLECTION_LAYER + 1,
                                ..ground_key(
                                    centre.x,
                                    centre.y,
                                    water.elevation,
                                    REFLECTION_LAYER,
                                    projection.tile_height,
                                )
                            },
                            cell_top((column.coord.x, column.coord.y), water.level, projection),
                            [(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)],
                            water.shore,
                        )
                        .on_surface(f64::from(column.elevation)),
                    );
                }
            }
        }
    }
}

/// The lowest block of a column that still has to be drawn: as far down as the lowest of the
/// columns in front of it, which is one block past the drop rather than level with it.
fn exposed_floor(elevation: i32, in_front: impl IntoIterator<Item = Option<i32>>) -> i32 {
    in_front
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(elevation)
        .clamp(elevation - MAX_EXPOSED_BLOCKS, elevation)
}

/// Pixels each block's sprite is drawn larger on every side: neighbours overlap, so the half-covered
/// texels at their edges add up to full coverage and no dark line shows along the joins.
const SEAM_BLEED: f64 = 0.5;

/// `layout` grown by [`SEAM_BLEED`] on every side.
fn seam_bleed(layout: SpriteLayout) -> SpriteLayout {
    SpriteLayout {
        x: layout.x - SEAM_BLEED,
        y: layout.y - SEAM_BLEED,
        width: layout.width + 2.0 * SEAM_BLEED,
        height: layout.height + 2.0 * SEAM_BLEED,
    }
}

#[cfg(test)]
#[path = "terrain_view_blocks.test.rs"]
mod tests;
