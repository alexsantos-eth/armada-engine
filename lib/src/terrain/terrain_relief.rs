use std::rc::Rc;

use iso::grid::WorldCoord;
use iso::projection::{GridPoint, ProjectionConfig, project_block};
use iso::terrain::{TerrainColumn, TerrainMaterial};

use crate::assets::sprites::{ShadeLattice, SpriteDraw, ground_key};
use crate::lighting::shadow_view::GROUND_SHADOW_LAYER;

/// Subdivisions of a tile's lattice per side.
const STEPS: u32 = 8;
/// Darkest coverage of the contact shadow, at the foot of the taller neighbour.
const CONTACT_STRENGTH: f32 = 0.40;
/// How far the contact shadow fades out across the lower tile, as a fraction of a tile.
const CONTACT_REACH: f64 = 0.55;
/// Brightest coverage of the lip, right on the edge.
const LIP_STRENGTH: f32 = 0.35;
/// Width of the lip, as a fraction of a tile.
const LIP_WIDTH: f64 = 0.16;

/// Contact shadow at `along` a tile, `0` on the edge shared with a neighbour `rise` levels taller.
///
/// The first `hidden` of the tile sits behind that neighbour, so the fade starts where the
/// ground reappears.
pub fn contact_coverage(along: f64, rise: i32, hidden_per_level: f64) -> f32 {
    if rise <= 0 {
        return 0.0;
    }
    let seen = (along - f64::from(rise) * hidden_per_level).max(0.0);
    CONTACT_STRENGTH * (1.0 - seen / CONTACT_REACH).clamp(0.0, 1.0).powi(2) as f32
}

/// Lip brightness at `along` a tile whose far edge is `drop` levels above its neighbour.
pub fn lip_coverage(along: f64, drop: i32) -> f32 {
    if drop <= 0 {
        return 0.0;
    }
    LIP_STRENGTH * ((along - (1.0 - LIP_WIDTH)) / LIP_WIDTH).clamp(0.0, 1.0) as f32
}

fn lattice(coverage: impl Fn(f64, f64) -> f32, bright: bool) -> Rc<ShadeLattice> {
    let mut grid = Vec::with_capacity(((STEPS + 1) * (STEPS + 1)) as usize);
    for row in 0..=STEPS {
        for column in 0..=STEPS {
            let u = f64::from(column) / f64::from(STEPS);
            let v = f64::from(row) / f64::from(STEPS);
            grid.push(coverage(u, v));
        }
    }
    let mut lattice = ShadeLattice::from_coverage(STEPS, STEPS, grid);
    lattice.set_bright(bright);
    Rc::new(lattice)
}

/// Queues the relief cues for the edges the camera sees no side face of: a shadow on the lower
/// ground at the foot of a taller neighbour in front of it, and a pale lip on the taller tile's
/// far edge. They give back the sense of height that the hidden face would have carried.
pub fn collect_relief<H, S>(
    columns: &[TerrainColumn],
    projection: ProjectionConfig,
    height_at: &H,
    surface_at: &S,
    screen: (f64, f64),
    out: &mut Vec<SpriteDraw>,
) where
    H: Fn(WorldCoord) -> Option<i32>,
    S: Fn(WorldCoord) -> Option<TerrainMaterial>,
{
    let step = projection
        .elevation_step
        .unwrap_or(projection.tile_height / 2.0);
    let hidden_per_level = step / projection.tile_height;
    let solid = |x: i32, y: i32| {
        let at = WorldCoord { x, y };
        match surface_at(at) {
            Some(TerrainMaterial::Stairs | TerrainMaterial::Water) | None => None,
            Some(_) => height_at(at),
        }
    };
    for &column in columns {
        if matches!(
            column.surface,
            TerrainMaterial::Stairs | TerrainMaterial::Water
        ) {
            continue;
        }
        let (x, y, level) = (column.coord.x, column.coord.y, column.elevation);
        let rise_x = solid(x - 1, y).map_or(0, |h| (h - level).max(0));
        let rise_y = solid(x, y - 1).map_or(0, |h| (h - level).max(0));
        let drop_x = solid(x + 1, y).map_or(0, |h| (level - h).max(0));
        let drop_y = solid(x, y + 1).map_or(0, |h| (level - h).max(0));
        if rise_x + rise_y + drop_x + drop_y == 0 {
            continue;
        }
        let corner = |dx: f64, dy: f64| {
            let point = project_block(
                GridPoint {
                    x: f64::from(x) + dx,
                    y: f64::from(y) + dy,
                },
                f64::from(level),
                projection,
            );
            (point.screen_x, point.screen_y)
        };
        let corners = [
            corner(0.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 1.0),
        ];
        let left = corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
        let right = corners
            .iter()
            .map(|c| c.0)
            .fold(f64::NEG_INFINITY, f64::max);
        let top = corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
        let bottom = corners
            .iter()
            .map(|c| c.1)
            .fold(f64::NEG_INFINITY, f64::max);
        if right < 0.0 || left > screen.0 || bottom < 0.0 || top > screen.1 {
            continue;
        }
        let key = ground_key(
            f64::from(x) + 0.5,
            f64::from(y) + 0.5,
            f64::from(level),
            GROUND_SHADOW_LAYER,
            projection.tile_height,
        );
        if rise_x + rise_y > 0 {
            let shade = lattice(
                |u, v| {
                    contact_coverage(u, rise_x, hidden_per_level).max(contact_coverage(
                        v,
                        rise_y,
                        hidden_per_level,
                    ))
                },
                false,
            );
            out.push(SpriteDraw::face_shadow(key, corners, shade, 1.0));
        }
        if drop_x + drop_y > 0 {
            let shade = lattice(
                |u, v| lip_coverage(u, drop_x).max(lip_coverage(v, drop_y)),
                true,
            );
            out.push(SpriteDraw::face_shadow(key, corners, shade, 1.0));
        }
    }
}

#[cfg(test)]
#[path = "terrain_relief.test.rs"]
mod tests;
