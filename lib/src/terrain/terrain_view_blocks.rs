use iso::assets::{
    GROUND_EDGE_BLOCK_SOURCES, GROUND_EDGE_LAYER_BLOCK_SOURCES, GROUND_SAND_EDGE_BLOCK_SOURCES,
    InkBox, SAND_EDGE_BLOCK_SOURCES, SNOW_PATH_BLOCK_SOURCES, SNOW_WIDE_PATH_BLOCK_SOURCES,
    SNOW_WIDE_TAPER_BLOCK_SOURCES, STAIRS_BLOCK_SOURCES, SpriteFrame, WIDE_PATH_BLOCK_SOURCES,
    WIDE_TAPER_BLOCK_SOURCES, ink_layout, path_sprite_source, terrain_sprite_source,
    wide_taper_index,
};
use iso::grid::WorldCoord;
use iso::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_block};
use iso::terrain::{
    TerrainColumn, TerrainMaterial, connection_mask, corner_mask, is_wide_road, narrow_road_mask,
    stairs_direction,
};

use crate::assets::sprites::{ATLAS_TEXTURE, ShadeLattice, SpriteAtlas, SpriteDraw, ground_key};
use crate::terrain::terrain_view::{MATERIAL_SLOTS, MATERIALS, slot};
use crate::terrain::terrain_view_appearance::TerrainLook;
use crate::water::reflection_view::{REFLECTION_LAYER, WaterCell};
use iso::scene_order::DrawKey;
use iso::water::cell_top;
use macroquad::color::Color;
use std::rc::Rc;

/// Terrain draws below everything that stands on it.
pub const TERRAIN_LAYER: i32 = 0;

/// How far below its surface a column is ever stacked.
const MAX_EXPOSED_BLOCKS: i32 = 10;
/// How near the shore a corner of water lies, in cells, for its cell to carry foam.
const FOAM_REACH: f32 = 1.0;
/// How high up the bank's face a wave's foam can climb, in blocks.
const WALL_FOAM_HEIGHT: f64 = 0.55;

/// A block that blends a host material into a softer one around it.
pub struct EdgeBlock {
    /// Where the block's artwork sits in the atlas.
    pub frame: SpriteFrame,
    /// Where the artwork sits within its tile.
    pub ink: InkBox,
    /// The material the host gives way to.
    pub fringe: TerrainMaterial,
    /// How many of the host's corners touch that material.
    pub corners: u32,
}

/// How much of a blended block its fringe covers, by the number of corners that touch it.
const FRINGE_COVER: [f32; 5] = [0.0, 0.3, 0.6, 0.85, 1.0];

/// The tint of a block `cover` of which is `fringe` and the rest `host`.
fn blend_tint(host: Color, fringe: Color, cover: f32) -> Color {
    Color::new(
        host.r + (fringe.r - host.r) * cover,
        host.g + (fringe.g - host.g) * cover,
        host.b + (fringe.b - host.b) * cover,
        host.a,
    )
}

/// The atlas frame for each terrain material and where its artwork sits, resolved once at startup.
pub struct TerrainFrames {
    frames: [Option<(SpriteFrame, InkBox)>; MATERIAL_SLOTS],
    path_frames: [Option<(SpriteFrame, InkBox)>; 16],
    snow_path_frames: [Option<(SpriteFrame, InkBox)>; 16],
    wide_path_frames: [Option<(SpriteFrame, InkBox)>; 16],
    snow_wide_path_frames: [Option<(SpriteFrame, InkBox)>; 16],
    wide_taper_frames: [Option<(SpriteFrame, InkBox)>; WIDE_TAPER_BLOCK_SOURCES.len()],
    snow_wide_taper_frames: [Option<(SpriteFrame, InkBox)>; WIDE_TAPER_BLOCK_SOURCES.len()],
    ground_edge_frames: [Option<(SpriteFrame, InkBox)>; GROUND_EDGE_BLOCK_SOURCES.len()],
    ground_edge_layer_frames:
        [Option<(SpriteFrame, InkBox)>; GROUND_EDGE_LAYER_BLOCK_SOURCES.len()],
    sand_edge_frames: [Option<(SpriteFrame, InkBox)>; SAND_EDGE_BLOCK_SOURCES.len()],
    ground_sand_edge_frames: [Option<(SpriteFrame, InkBox)>; GROUND_SAND_EDGE_BLOCK_SOURCES.len()],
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
        let mut wide_taper_frames = [None; WIDE_TAPER_BLOCK_SOURCES.len()];
        let mut snow_wide_taper_frames = [None; WIDE_TAPER_BLOCK_SOURCES.len()];
        for index in 0..WIDE_TAPER_BLOCK_SOURCES.len() {
            wide_taper_frames[index] = atlas
                .asset(WIDE_TAPER_BLOCK_SOURCES[index])
                .and_then(|asset| Some((asset.frame, asset.ink?)));
            snow_wide_taper_frames[index] = atlas
                .asset(SNOW_WIDE_TAPER_BLOCK_SOURCES[index])
                .and_then(|asset| Some((asset.frame, asset.ink?)));
        }
        let mut sand_edge_frames = [None; SAND_EDGE_BLOCK_SOURCES.len()];
        let mut ground_sand_edge_frames = [None; GROUND_SAND_EDGE_BLOCK_SOURCES.len()];
        for index in 0..SAND_EDGE_BLOCK_SOURCES.len() {
            sand_edge_frames[index] = atlas
                .asset(SAND_EDGE_BLOCK_SOURCES[index])
                .and_then(|asset| Some((asset.frame, asset.ink?)));
            ground_sand_edge_frames[index] = atlas
                .asset(GROUND_SAND_EDGE_BLOCK_SOURCES[index])
                .and_then(|asset| Some((asset.frame, asset.ink?)));
        }
        let mut ground_edge_frames = [None; GROUND_EDGE_BLOCK_SOURCES.len()];
        for (index, source) in GROUND_EDGE_BLOCK_SOURCES.iter().enumerate() {
            ground_edge_frames[index] = atlas
                .asset(source)
                .and_then(|asset| Some((asset.frame, asset.ink?)));
        }
        let mut ground_edge_layer_frames = [None; GROUND_EDGE_LAYER_BLOCK_SOURCES.len()];
        for (index, source) in GROUND_EDGE_LAYER_BLOCK_SOURCES.iter().enumerate() {
            ground_edge_layer_frames[index] = atlas
                .asset(source)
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
                wide_taper_frames,
                snow_wide_taper_frames,
                ground_edge_frames,
                ground_edge_layer_frames,
                sand_edge_frames,
                ground_sand_edge_frames,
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

    /// The grass block whose corners in `mask` touch sand, or `None` when no corner does.
    pub fn sand_edge(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {
        let index = usize::from(mask & 0b1111).checked_sub(1)?;
        self.sand_edge_frames[index]
    }

    /// The ground block whose corners in `mask` touch sand, or `None` when no corner does.
    pub fn ground_sand_edge(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {
        let index = usize::from(mask & 0b1111).checked_sub(1)?;
        self.ground_sand_edge_frames[index]
    }

    /// The block that blends `host` into the softer material around it, or `None` when none touches.
    pub fn edge_block(
        &self,
        host: TerrainMaterial,
        coord: WorldCoord,
        touches: impl Fn(WorldCoord, TerrainMaterial) -> bool,
    ) -> Option<EdgeBlock> {
        let corners = |material| corner_mask(coord, |at| touches(at, material));
        let (frame, fringe, mask) = match host {
            TerrainMaterial::Grass => {
                let ground = corners(TerrainMaterial::Ground);
                let sand = corners(TerrainMaterial::Sand);
                if sand.count_ones() > ground.count_ones() || ground == 0 {
                    (self.sand_edge(sand)?, TerrainMaterial::Sand, sand)
                } else {
                    (self.ground_edge(ground)?, TerrainMaterial::Ground, ground)
                }
            }
            TerrainMaterial::Ground => {
                let sand = corners(TerrainMaterial::Sand);
                (self.ground_sand_edge(sand)?, TerrainMaterial::Sand, sand)
            }
            _ => return None,
        };
        Some(EdgeBlock {
            frame: frame.0,
            ink: frame.1,
            fringe,
            corners: mask.count_ones(),
        })
    }

    /// The wide road block whose `narrow` sides taper to a one-column road, or `None` where the atlas has none.
    pub fn wide_taper(&self, wide: u8, narrow: u8, snowy: bool) -> Option<(SpriteFrame, InkBox)> {
        let index = wide_taper_index(wide, narrow)?;
        if snowy {
            self.snow_wide_taper_frames[index]
        } else {
            self.wide_taper_frames[index]
        }
    }

    /// The grass block whose corners in `mask` touch ground, or `None` when no corner does.
    pub fn ground_edge(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {
        let index = usize::from(mask & 0b1111).checked_sub(1)?;
        self.ground_edge_frames[index]
    }

    /// The earth patch laid over a road's lawn rim for the ground corners in `mask`, or `None` when none touches.
    pub fn ground_edge_layer(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {
        let index = usize::from(mask & 0b1111).checked_sub(1)?;
        self.ground_edge_layer_frames[index]
    }

    /// The stairs block artwork whose flight climbs toward `direction`.
    pub fn stairs(&self, direction: WorldCoord) -> Option<(SpriteFrame, InkBox)> {
        let index = STAIRS_BLOCK_SOURCES
            .iter()
            .position(|(step, _)| *step == direction)?;
        self.stairs_frames[index]
    }

    /// How far the artwork of any of these materials reaches above and below the ground it stands.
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

/// How the world answers about the cells around a column: their streaming height, the water, if any.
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
            let mut blended = None;
            let mut layer = None;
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
                if !snowy {
                    layer = frames.ground_edge_layer(corner_mask(column.coord, |at| {
                        surface_at(at) == Some(TerrainMaterial::Ground)
                            && height_at(at) == Some(column.elevation)
                    }));
                }
                let narrow = if wide {
                    narrow_road_mask(column.coord, &surface_at)
                } else {
                    0
                };
                if let Some(taper) = (narrow != 0)
                    .then(|| frames.wide_taper(mask & !narrow, narrow, snowy))
                    .flatten()
                {
                    Some(taper)
                } else if snowy && wide {
                    frames.snow_wide_path(mask)
                } else if snowy {
                    frames.snow_path(mask)
                } else if wide {
                    frames.wide_path(mask)
                } else {
                    frames.path(mask)
                }
                .unwrap_or((frame, ink))
            } else if let Some(edge) = (on_top
                && matches!(
                    block.material,
                    TerrainMaterial::Grass | TerrainMaterial::Ground
                )
                && !look.is_snowy(column.coord.x, column.coord.y))
            .then(|| {
                frames.edge_block(block.material, column.coord, |at, material| {
                    surface_at(at) == Some(material) && height_at(at) == Some(column.elevation)
                })
            })
            .flatten()
            {
                blended = Some((edge.fringe, edge.corners));
                (edge.frame, edge.ink)
            } else {
                let (x, y) = (column.coord.x, column.coord.y);
                on_top
                    .then(|| look.top(block.material, x, y))
                    .flatten()
                    .or_else(|| look.plain(block.material, x, y))
                    .unwrap_or((frame, ink))
            };
            let tint = look.tint(block.material, column.coord.x, column.coord.y);
            let tint = match blended {
                Some((fringe, corners)) => blend_tint(
                    tint,
                    look.tint(fringe, column.coord.x, column.coord.y),
                    FRINGE_COVER[corners.min(4) as usize],
                ),
                None => tint,
            };
            let anchor = ScreenPoint {
                x: top.screen_x,
                y: top.screen_y + f64::from(column.elevation - block.elevation + 1) * step,
            };
            let layout = ink_layout(anchor, ink, projection.tile_width);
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
            let sides_hidden = on_top
                && block.material == TerrainMaterial::Water
                && [flank_y, flank_x, across]
                    .iter()
                    .all(|flank| flank.is_some_and(|height| height >= column.elevation));
            if !sides_hidden {
                let shaded = (on_top && block.material == TerrainMaterial::Stairs)
                    .then(|| stairs_shade(column.coord))
                    .flatten();
                let draw = match shaded {
                    Some(shade) => SpriteDraw::shaded(key, ATLAS_TEXTURE, frame, layout, shade),
                    None => SpriteDraw::tinted(key, ATLAS_TEXTURE, frame, layout, tint),
                };
                out.push(draw.on_surface(f64::from(column.elevation)));
                if let Some((frame, ink)) = layer {
                    let tint = look.tint(TerrainMaterial::Ground, column.coord.x, column.coord.y);
                    let layout = ink_layout(anchor, ink, projection.tile_width);
                    out.push(
                        SpriteDraw::tinted(key, ATLAS_TEXTURE, frame, layout, tint)
                            .on_surface(f64::from(column.elevation)),
                    );
                }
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

/// The lowest block of a column that still has to be drawn: as far down as the lowest of the columns.
fn exposed_floor(elevation: i32, in_front: impl IntoIterator<Item = Option<i32>>) -> i32 {
    in_front
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(elevation)
        .clamp(elevation - MAX_EXPOSED_BLOCKS, elevation)
}

#[cfg(test)]
#[path = "terrain_view_blocks.test.rs"]
mod tests;
