use std::cell::RefCell;
use std::f32::consts::FRAC_PI_4;
use std::rc::Rc;

/// The corner of a cell that faces the camera, at its lowest `x` and `y`.
pub const FRONT: u8 = 1;
/// The corner at the far left of the cell on screen, at its lowest `x` and highest `y`.
pub const LEFT: u8 = 2;
/// The corner at the far right of the cell on screen, at its highest `x` and lowest `y`.
pub const RIGHT: u8 = 4;
/// The corner hidden behind the cell, at its highest `x` and `y`.
pub const BACK: u8 = 8;

/// How far a rounded corner reaches into the cell, as a share of its side.
pub const RADIUS: f32 = iso::lighting::CORNER_RADIUS as f32;

/// Where a terrain sprite's ground anchor sits in the 512-wide template the blocks are drawn on.
pub const ANCHOR: (f32, f32) = (256.0, 299.0);
/// The width of the template in pixels, which is one tile.
pub const TEMPLATE_WIDTH: f32 = 512.0;

/// Half the height of the diamond a cell makes on the template.
const HALF_DIAMOND: f32 = 128.0;
/// The height of a block's side on the template.
const SIDE: f32 = 171.0;
/// The share of a block's side at which its top face lies, under the turf's rim.
const SURFACE: f32 = 0.93;
/// How far above its diamond a block's artwork reaches, in template pixels: tufts on the far edges.
const OVERHANG: f32 = 9.0;
/// How many segments one half of a rounded corner is cut into.
const STEPS: usize = 6;

/// One corner of the rounded outline: the arc's centre and the angle it starts at.
const ARCS: [(u8, (f32, f32), f32); 4] = [
    (FRONT, (0.0, 0.0), 180.0),
    (RIGHT, (1.0, 0.0), 270.0),
    (BACK, (1.0, 1.0), 0.0),
    (LEFT, (0.0, 1.0), 90.0),
];

/// One point of a rounded block's mesh, on the template.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundVertex {
    /// Where the point is drawn.
    pub at: (f32, f32),
    /// Where the artwork is read for it: the point as the flat block draws it.
    pub from: (f32, f32),
    /// How far the lighting turns the artwork's normal around the vertical axis, in radians.
    pub spin: f32,
}

/// The triangles that redraw one block with some corners rounded.
#[derive(Debug, Default, PartialEq)]
pub struct RoundMesh {
    pub vertices: Vec<RoundVertex>,
    pub indices: Vec<u16>,
}

/// One column of a wall: where its flat artwork is read, where it is drawn and how it turns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallColumn {
    /// How far along the flat wall the artwork is read, from `0` at the front corner to `1`.
    pub read: f32,
    /// How far along the wall the column is drawn.
    pub along: f32,
    /// How far the column is pushed into the cell by the corner's curve.
    pub inset: f32,
    /// How far the corner has turned the wall's normal here, in radians.
    pub turn: f32,
}

/// Whether blocks of `material` are drawn with rounded corners: the trial so far is the grass.
pub fn rounds(material: iso::terrain::TerrainMaterial) -> bool {
    material == iso::terrain::TerrainMaterial::Grass
}

/// Which corners of the block at `level` on column `(x, y)`, topped at `top`, are rounded.
///
/// A corner is rounded where, at that block or any above it in the column, both sides are lower;
/// `around` gives the elevation of a neighbour and whether it counts, or `None` where it is unknown.
pub fn corners_of(
    (x, y): (i32, i32),
    level: i32,
    top: i32,
    around: impl Fn(i32, i32) -> Option<(i32, bool)>,
) -> u8 {
    let mut mask = 0;
    for block in level..=top.max(level) {
        let below = |dx: i32, dy: i32| {
            around(x + dx, y + dy).is_some_and(|(height, counts)| counts && height < block)
        };
        for (bit, _, sides) in iso::lighting::ROUNDED_CORNERS {
            if sides.iter().all(|&(dx, dy)| below(dx, dy)) {
                mask |= bit;
            }
        }
    }
    mask
}

/// The template point of the cell's plan point `(fx, fy)` at `share` of the block's side height.
pub fn template_point(fx: f32, fy: f32, share: f32) -> (f32, f32) {
    (
        ANCHOR.0 + (fx - fy) * TEMPLATE_WIDTH / 2.0,
        HALF_DIAMOND * (2.0 - fx - fy) + SIDE * (1.0 - share),
    )
}

/// The outline of a cell's top with `mask`'s corners rounded, as plan points `(fx, fy)` going round.
pub fn outline(mask: u8) -> Vec<(f32, f32)> {
    let mut points = Vec::new();
    for (corner, centre, start) in ARCS {
        if mask & corner == 0 {
            points.push(match corner {
                FRONT => (0.0, 0.0),
                RIGHT => (1.0, 0.0),
                BACK => (1.0, 1.0),
                _ => (0.0, 1.0),
            });
            continue;
        }
        for step in 0..=2 * STEPS {
            let angle = (start + 90.0 * step as f32 / (2 * STEPS) as f32).to_radians();
            let c = (
                RADIUS * angle.cos() + inward(centre.0),
                RADIUS * angle.sin() + inward(centre.1),
            );
            points.push(c);
        }
    }
    points
}

/// Where a corner's arc is centred along one axis: `RADIUS` in from the cell's edge.
fn inward(edge: f32) -> f32 {
    if edge < 0.5 { RADIUS } else { 1.0 - RADIUS }
}

/// The columns of a wall whose near end (the front corner) and far end are rounded or not.
pub fn wall_columns(near: bool, far: bool) -> Vec<WallColumn> {
    let mut columns = Vec::new();
    let flat = |along: f32| WallColumn {
        read: along,
        along,
        inset: 0.0,
        turn: 0.0,
    };
    if near {
        for step in (0..=STEPS).rev() {
            let turn = FRAC_PI_4 * step as f32 / STEPS as f32;
            columns.push(WallColumn {
                read: RADIUS - RADIUS * turn,
                along: RADIUS - RADIUS * turn.sin(),
                inset: RADIUS * (1.0 - turn.cos()),
                turn,
            });
        }
    } else {
        columns.push(flat(0.0));
    }
    if far {
        for step in 0..=STEPS {
            let turn = FRAC_PI_4 * step as f32 / STEPS as f32;
            columns.push(WallColumn {
                read: 1.0 - RADIUS + RADIUS * turn,
                along: 1.0 - RADIUS + RADIUS * turn.sin(),
                inset: RADIUS * (1.0 - turn.cos()),
                turn: -turn,
            });
        }
    } else {
        columns.push(flat(1.0));
    }
    columns
}

/// The columns of a wall as `wall_columns` gives them, with the turn signed for the wall it is on.
fn wall_of(mask: u8, near: u8, far: u8, sign: f32) -> Vec<WallColumn> {
    let mut columns = wall_columns(mask & near != 0, mask & far != 0);
    for column in &mut columns {
        column.turn *= sign;
    }
    columns
}

/// The mesh that draws a block with `mask`'s corners rounded: its top, then its two walls.
pub fn mesh_of(mask: u8) -> Rc<RoundMesh> {
    thread_local! {
        static MESHES: RefCell<[Option<Rc<RoundMesh>>; 16]> = const { RefCell::new([const { None }; 16]) };
    }
    MESHES.with(|meshes| {
        let mut meshes = meshes.borrow_mut();
        let slot = &mut meshes[usize::from(mask & 15)];
        Rc::clone(slot.get_or_insert_with(|| Rc::new(build(mask & 15))))
    })
}

fn build(mask: u8) -> RoundMesh {
    let mut mesh = RoundMesh::default();
    add_top(&mut mesh, mask);
    let left = wall_of(mask, FRONT, LEFT, 1.0);
    add_wall(
        &mut mesh,
        &left,
        |read| (0.0, read),
        |along, inset| (inset, along),
    );
    let right = wall_of(mask, FRONT, RIGHT, -1.0);
    add_wall(
        &mut mesh,
        &right,
        |read| (read, 0.0),
        |along, inset| (along, inset),
    );
    mesh
}

/// The top face: the rounded outline as a fan, reaching up past its far edges for the tufts there.
fn add_top(mesh: &mut RoundMesh, mask: u8) {
    let points = outline(mask);
    let centre = template_point(0.5, 0.5, SURFACE);
    let first = mesh.vertices.len() as u16;
    mesh.vertices.push(RoundVertex {
        at: centre,
        from: centre,
        spin: 0.0,
    });
    for &(fx, fy) in &points {
        let flat = template_point(fx, fy, SURFACE);
        let reach = OVERHANG * far_edge_weight(fx, fy);
        let at = (flat.0, flat.1 - reach);
        mesh.vertices.push(RoundVertex {
            at,
            from: at,
            spin: 0.0,
        });
    }
    let count = points.len() as u16;
    for index in 0..count {
        mesh.indices.extend_from_slice(&[
            first,
            first + 1 + index,
            first + 1 + (index + 1) % count,
        ]);
    }
}

/// How much of the overhang a point of the outline keeps: only the far edges' flat stretches reach up.
fn far_edge_weight(fx: f32, fy: f32) -> f32 {
    let along = |edge: f32, other: f32| {
        if (edge - 1.0).abs() > 1e-4 {
            return 0.0;
        }
        let near_tip = other.min(1.0 - other);
        (near_tip / (0.1 * (1.0 - 2.0 * RADIUS)).max(0.05)).clamp(0.0, 1.0)
    };
    let on_right = along(fx, fy);
    let on_left = along(fy, fx);
    let tangent =
        |value: f32| (value - RADIUS).abs() < 1e-4 || (value - (1.0 - RADIUS)).abs() < 1e-4;
    if (fx - 1.0).abs() < 1e-4 && (fy - 1.0).abs() < 1e-4 {
        return 1.0;
    }
    if (fx - 1.0).abs() < 1e-4 && tangent(fy) && fy > 0.5 {
        return 0.0;
    }
    if (fy - 1.0).abs() < 1e-4 && tangent(fx) && fx > 0.5 {
        return 0.0;
    }
    on_right.max(on_left)
}

/// One wall as a strip of quads from its rim to its foot, over the columns it is read and drawn at.
fn add_wall(
    mesh: &mut RoundMesh,
    columns: &[WallColumn],
    flat: impl Fn(f32) -> (f32, f32),
    placed: impl Fn(f32, f32) -> (f32, f32),
) {
    let first = mesh.vertices.len() as u16;
    for column in columns {
        let (rx, ry) = flat(column.read);
        let (px, py) = placed(column.along, column.inset);
        for share in [SURFACE, 0.0] {
            mesh.vertices.push(RoundVertex {
                at: template_point(px, py, share),
                from: template_point(rx, ry, share),
                spin: column.turn,
            });
        }
    }
    for index in 0..columns.len().saturating_sub(1) as u16 {
        let a = first + 2 * index;
        mesh.indices
            .extend_from_slice(&[a, a + 2, a + 3, a, a + 3, a + 1]);
    }
}

#[cfg(test)]
#[path = "terrain_round.test.rs"]
mod tests;
