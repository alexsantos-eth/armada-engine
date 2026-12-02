//! The backdrop: a dark nebula gradient behind everything, soft nebula clouds and a field of stars
//! fixed on a far sphere around the camera, twinkling a little.

use iso::space::Rng;
use macroquad::models::{Mesh, Vertex};
use macroquad::prelude::*;

use super::glow::{Falloff, GlowMaterial, Twinkle, billboard, mesh_of};

/// Radius of the sphere the stars sit on, in world units (inside the camera's far plane).
pub(crate) const SKY_RADIUS: f32 = 6000.0;
/// How many stars the sky holds.
pub(crate) const STAR_COUNT: usize = 1400;
/// Nebula clouds, as clusters of overlapping blobs.
const CLUSTERS: usize = 5;
const BLOBS_PER_CLUSTER: usize = 5;

/// Colour at the top of the screen.
pub(crate) const GRADIENT_TOP: Color = Color::new(0.027, 0.039, 0.102, 1.0);
/// Colour at the bottom of the screen.
pub(crate) const GRADIENT_BOTTOM: Color = Color::new(0.109, 0.082, 0.208, 1.0);

const STAR_TINTS: [[u8; 3]; 5] = [
    [255, 255, 255],
    [200, 220, 255],
    [255, 236, 200],
    [255, 205, 170],
    [190, 200, 255],
];

const NEBULA_TINTS: [[u8; 3]; 4] = [[70, 60, 190], [120, 50, 170], [40, 110, 170], [90, 70, 200]];

/// The unit vectors perpendicular to `direction`, to lay a quad that faces the centre.
pub(crate) fn tangents(direction: Vec3) -> (Vec3, Vec3) {
    let seed_axis = if direction.y.abs() > 0.9 {
        Vec3::X
    } else {
        Vec3::Y
    };
    let right = direction.cross(seed_axis).normalize();
    (right, right.cross(direction).normalize())
}

fn direction_of(rng: &mut Rng) -> Vec3 {
    let d = rng.direction();
    vec3(d.x, d.y, d.z)
}

/// The star quads of the sky of `seed`: points on the sphere of [`SKY_RADIUS`], each facing the
/// centre.
pub(crate) fn star_quads(seed: u64, count: usize) -> Vec<[Vertex; 4]> {
    let mut rng = Rng::new(seed ^ 0x5741_5253);
    (0..count)
        .map(|_| {
            let direction = direction_of(&mut rng);
            let (right, up) = tangents(direction);
            let size = rng.range(0.0016, 0.0042) * SKY_RADIUS;
            let tint = STAR_TINTS[rng.below(STAR_TINTS.len() as u32) as usize];
            let strength = rng.range(110.0, 255.0) as u8;
            let twinkles = rng.unit() < 0.45;
            billboard(
                direction * SKY_RADIUS,
                right,
                up,
                size,
                [tint[0], tint[1], tint[2], strength],
                Twinkle {
                    phase: rng.range(0.0, std::f32::consts::TAU),
                    speed: rng.range(1.0, 3.5),
                    depth: if twinkles { rng.range(0.15, 0.45) } else { 0.0 },
                },
            )
        })
        .collect()
}

/// The nebula quads: a few clouds of overlapping soft blobs, faint so the sky stays dark.
pub(crate) fn nebula_quads(seed: u64) -> Vec<[Vertex; 4]> {
    let mut rng = Rng::new(seed ^ 0x4e45_4255);
    let mut quads = Vec::new();
    for _ in 0..CLUSTERS {
        let centre = direction_of(&mut rng);
        let tint = NEBULA_TINTS[rng.below(NEBULA_TINTS.len() as u32) as usize];
        for _ in 0..BLOBS_PER_CLUSTER {
            let direction = (centre + direction_of(&mut rng) * 0.35).normalize();
            let (right, up) = tangents(direction);
            let size = rng.range(0.22, 0.5) * SKY_RADIUS;
            let strength = rng.range(22.0, 44.0) as u8;
            quads.push(billboard(
                direction * SKY_RADIUS * 1.2,
                right,
                up,
                size,
                [tint[0], tint[1], tint[2], strength],
                Twinkle::default(),
            ));
        }
    }
    quads
}

/// The screen-filling gradient quad for a window of `width` × `height` pixels.
pub(crate) fn gradient(width: f32, height: f32) -> Mesh {
    let corner = |x: f32, y: f32, color: Color| Vertex {
        position: vec3(x, y, 0.0),
        uv: Vec2::ZERO,
        color: (color).into(),
        normal: Vec4::ZERO,
    };
    Mesh {
        vertices: vec![
            corner(0.0, 0.0, GRADIENT_TOP),
            corner(width, 0.0, GRADIENT_TOP),
            corner(width, height, GRADIENT_BOTTOM),
            corner(0.0, height, GRADIENT_BOTTOM),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    }
}

/// Paints the gradient over the whole window with Macroquad's own pipeline; call it first, before
/// the 3D camera is set.
pub(crate) fn draw_backdrop() {
    set_default_camera();
    draw_mesh(&gradient(screen_width(), screen_height()));
}

/// The sky's meshes, built once.
pub(crate) struct Sky {
    stars: Vec<Mesh>,
    nebula: Vec<Mesh>,
}

impl Sky {
    /// The sky of `seed`.
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            stars: mesh_of(&star_quads(seed, STAR_COUNT)),
            nebula: mesh_of(&nebula_quads(seed)),
        }
    }

    /// Draws the clouds and the stars around the camera at `eye` (draw-origin coordinates).
    pub(crate) fn draw(&self, glow: &GlowMaterial, eye: Vec3) {
        let model = Mat4::from_translation(eye);
        glow.bind();
        glow.draw(&self.nebula, model, Falloff::Soft);
        glow.draw(&self.stars, model, Falloff::Sharp);
        glow.release();
    }
}

#[cfg(test)]
#[path = "sky.test.rs"]
mod tests;
