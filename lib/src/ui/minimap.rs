//! The minimap's picture: the terrain around the player painted with the kit's map colours into
//! one small texture, redrawn when the player changes column or the world around them fills in.

use iso::minimap::{MapCell, MapGrid, MapMark};
use iso::terrain::TerrainMaterial;
use macroquad::prelude::{FilterMode, Image, Texture2D};

use super::skin::MapColors;

/// Columns from the player to the edge of the map.
pub(crate) const RADIUS: i32 = 20;
/// How long the picture may go without redrawing while the player stands still, for chunks that
/// are still loading.
const REFRESH_MS: f64 = 600.0;
/// How much lighter or darker each level of height paints a column, and its limits.
const SHADE_STEP: f32 = 0.05;
const SHADE_RANGE: (f32, f32) = (0.7, 1.3);

/// Where a column `(dx, dy)` from the centre falls on the screen, in pixels from the map's middle, for
/// a map `cell` pixels per column turned an eighth of a turn like the game's isometric view.
pub(crate) fn mark_offset(dx: i32, dy: i32, cell: f32) -> (f32, f32) {
    let (across, down) = (dx as f32, -dy as f32);
    let side = std::f32::consts::FRAC_1_SQRT_2 * cell;
    ((across + down) * side, (down - across) * side)
}

/// The kit colour of a surface.
fn colour_of(material: TerrainMaterial, snowy: bool, colours: &MapColors) -> [u8; 3] {
    match material {
        TerrainMaterial::Grass if snowy => colours.snow,
        TerrainMaterial::Water => colours.water,
        TerrainMaterial::Sand => colours.sand,
        TerrainMaterial::Ground => colours.ground,
        TerrainMaterial::Grass => colours.grass,
        TerrainMaterial::Path | TerrainMaterial::Stairs => colours.path,
        TerrainMaterial::Ice => colours.ice,
    }
}

/// `colour` lighter the higher the ground rises and darker the lower it falls.
pub(crate) fn shade(colour: [u8; 3], elevation: i32) -> [u8; 3] {
    let factor = (1.0 + SHADE_STEP * elevation as f32).clamp(SHADE_RANGE.0, SHADE_RANGE.1);
    colour.map(|channel| (f32::from(channel) * factor).round().min(255.0) as u8)
}

/// The grid as RGBA bytes, row by row: transparent outside the round edge.
pub(crate) fn paint(grid: &MapGrid, colours: &MapColors) -> Vec<u8> {
    grid.cells()
        .iter()
        .flat_map(|cell| {
            let (rgb, alpha) = match cell {
                MapCell::Outside => ([0, 0, 0], 0),
                MapCell::Unseen => (colours.unseen, 255),
                MapCell::Land {
                    material,
                    elevation,
                    snowy,
                } => (
                    shade(colour_of(*material, *snowy, colours), *elevation),
                    255,
                ),
            };
            [rgb[0], rgb[1], rgb[2], alpha]
        })
        .collect()
}

/// When the picture must be redrawn.
#[derive(Debug, Default)]
pub(crate) struct Refresh {
    centre: Option<(i32, i32)>,
    age_ms: f64,
}

impl Refresh {
    /// Ages the picture by `elapsed_ms` and says whether it must be redrawn for a player on
    /// `centre`; if so, it is counted as redrawn.
    pub(crate) fn due(&mut self, centre: (i32, i32), elapsed_ms: f64) -> bool {
        self.age_ms += elapsed_ms;
        if self.centre == Some(centre) && self.age_ms < REFRESH_MS {
            return false;
        }
        self.centre = Some(centre);
        self.age_ms = 0.0;
        true
    }
}

/// The minimap's texture and the column it was drawn for.
#[derive(Debug, Default)]
pub(crate) struct MinimapView {
    refresh: Refresh,
    texture: Option<Texture2D>,
    /// The column at the middle of the picture.
    pub(crate) centre: (i32, i32),
    /// The merchants' buildings on the picture.
    pub(crate) marks: Vec<MapMark>,
}

impl MinimapView {
    /// Whether the picture must be redrawn for a player on `centre`.
    pub(crate) fn due(&mut self, centre: (i32, i32), elapsed_ms: f64) -> bool {
        self.refresh.due(centre, elapsed_ms)
    }

    /// Paints `grid` into the texture, around the column `centre`.
    pub(crate) fn store(
        &mut self,
        grid: &MapGrid,
        colours: &MapColors,
        centre: (i32, i32),
        marks: Vec<MapMark>,
    ) {
        self.marks = marks;
        let side = grid.side() as u16;
        let image = Image {
            bytes: paint(grid, colours),
            width: side,
            height: side,
        };
        self.centre = centre;
        match self.texture.as_ref() {
            Some(texture) => texture.update(&image),
            None => {
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Linear);
                self.texture = Some(texture);
            }
        }
    }

    /// The texture, once the first picture was painted.
    pub(crate) fn texture(&self) -> Option<&Texture2D> {
        self.texture.as_ref()
    }
}

#[cfg(test)]
#[path = "minimap.test.rs"]
mod tests;
