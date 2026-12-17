//! The planet behind the loading screen: the clay planet of the space minigame (bare, without its
//! cloud shell), turning over a violet nebula, drawn into an offscreen target so the screen can fade it like any picture.

use std::cell::RefCell;

use macroquad::prelude::*;

use super::glow::{Falloff, GlowMaterial, Twinkle, billboard, mesh_of};
use super::material::{Lighting, SpaceMaterial, Surface};
use super::mesh_asset::{self, SpaceMesh};
use super::nebula::Nebula;

/// Vertical field of view of the camera, radians.
const FOVY: f32 = 0.6;
/// How much of the screen's short side the planet's width takes.
const PLANET_SHARE: f32 = 0.66;
/// How far above the middle of the screen the planet sits, in planet radii: the message and the
/// bar take the bottom.
const LIFT: f32 = 0.16;
/// Axial tilt, radians, and the turn of the planet in radians a second.
const TILT: f32 = 0.35;
const SPIN: f32 = 0.32;
/// The light that rings the whole edge of the planet: a deep violet that reaches well inside the
/// outline (colour and strength), turning lavender-pink right at it (colour and tightness).
pub(super) const RIM: Vec4 = vec4(0.48, 0.3, 1.0, 1.15);
pub(super) const RIM_EDGE: Vec4 = vec4(0.9, 0.62, 1.0, 1.8);
/// The glow around the planet: its half-size in radii and its colour.
pub(super) const HALO_HALF: f32 = 1.45;
pub(super) const HALO: [u8; 4] = [150, 110, 255, 190];
/// The draw-call capacity the planet's chunks need, which is also the game's from the first frame
/// (the sprites fit it as well): see [`BASE_VERTICES`].
pub(crate) const BASE_VERTICES: usize = 10000;
pub(crate) const BASE_INDICES: usize = 18000;

/// The unit vector towards the star: high, left and in front.
fn sun() -> Vec3 {
    vec3(-0.55, 0.5, 0.67).normalize()
}

/// Where the eye sits for a screen of `aspect` (width over height), on +z looking at the origin,
/// so the planet (radius one) takes `PLANET_SHARE` of the short side.
pub(super) fn eye_for(aspect: f32) -> Vec3 {
    let aspect = if aspect.is_finite() && aspect > 0.0 {
        aspect
    } else {
        1.0
    };
    let distance = 1.0 / (PLANET_SHARE * aspect.min(1.0) * (FOVY / 2.0).tan());
    vec3(0.0, 0.0, distance)
}

/// The planet's matrix at `seconds`: lifted, tilted and turning, its body scaled to radius one.
pub(super) fn planet_matrix(seconds: f64, body_radius: f32) -> Mat4 {
    Mat4::from_translation(vec3(0.0, LIFT, 0.0))
        * Mat4::from_rotation_z(TILT)
        * Mat4::from_rotation_y(SPIN * seconds as f32)
        * Mat4::from_scale(Vec3::splat(1.0 / body_radius))
}

/// A white key light with a dim violet fill, so the clay keeps its colours, and the strong violet
/// rim the planet wears on the loading screen.
pub(super) fn lighting() -> Lighting {
    Lighting {
        sun_color: vec3(0.95, 0.92, 0.88),
        ambient_top: vec3(0.2, 0.2, 0.3),
        ambient_bottom: vec3(0.1, 0.08, 0.18),
        rim: RIM,
        rim_edge: RIM_EDGE,
    }
}

/// The camera looking at the planet from `eye`, before it is pointed at a target.
pub(super) fn lens(eye: Vec3) -> Camera3D {
    Camera3D {
        position: eye,
        target: Vec3::ZERO,
        up: Vec3::Y,
        fovy: FOVY,
        projection: Projection::Perspective,
        z_near: 1.0,
        z_far: 20000.0,
        ..Default::default()
    }
}

/// What lights the planet: the star's side, with the clay's own colours.
pub(super) fn surface() -> Surface {
    Surface {
        sun_dir: sun(),
        tint: Vec3::ONE,
        emissive: 0.0,
    }
}

/// The glow behind the planet, as one quad facing the camera.
pub(super) fn halo() -> [macroquad::models::Vertex; 4] {
    billboard(
        vec3(0.0, LIFT, 0.0),
        Vec3::X,
        Vec3::Y,
        HALO_HALF,
        HALO,
        Twinkle::default(),
    )
}

/// The offscreen target and the size it was made for.
struct Canvas {
    target: RenderTarget,
    size: (u32, u32),
}

fn canvas(width: f32, height: f32) -> Canvas {
    let size = crate::rendering::render_target::render_target_size(width, height);
    let target = render_target_ex(
        size.0,
        size.1,
        RenderTargetParams {
            sample_count: 1,
            depth: true,
        },
    );
    target.texture.set_filter(FilterMode::Linear);
    Canvas { target, size }
}

/// The turning planet over its sky, ready to be drawn at any strength.
pub(crate) struct PlanetBackdrop {
    lit: SpaceMaterial,
    glow: GlowMaterial,
    nebula: Nebula,
    planet: SpaceMesh,
    canvas: RefCell<Canvas>,
}

impl PlanetBackdrop {
    /// Fetches the mesh and compiles the shaders. It also widens Macroquad's draw calls to
    /// what the mesh chunks need.
    pub(crate) async fn load() -> Result<Self, String> {
        let planet = mesh_asset::load("planet_home").await?;
        let lit = SpaceMaterial::load()?;
        let glow = GlowMaterial::load()?;
        let nebula = Nebula::load()?;
        gl_set_drawcall_buffer_capacity(BASE_VERTICES, BASE_INDICES);
        Ok(Self {
            lit,
            glow,
            nebula,
            planet,
            canvas: RefCell::new(canvas(screen_width(), screen_height())),
        })
    }

    /// Paints the planet over the whole screen at `alpha`, turned to the time of the moment. It
    /// goes back to the default camera, which is where every caller draws.
    pub(crate) fn draw(&self, alpha: f32) {
        if alpha <= 0.0 {
            return;
        }
        let (width, height) = (screen_width(), screen_height());
        let target = self.render(width, height, get_time());
        draw_texture_ex(
            &target.texture,
            0.0,
            0.0,
            Color::new(1.0, 1.0, 1.0, alpha),
            DrawTextureParams {
                dest_size: Some(vec2(width, height)),
                flip_y: true,
                ..Default::default()
            },
        );
    }

    /// Draws the nebula and the planet into the target, made again if the screen changed size.
    fn render(&self, width: f32, height: f32, seconds: f64) -> RenderTarget {
        let target = {
            let mut canvas = self.canvas.borrow_mut();
            let size = crate::rendering::render_target::render_target_size(width, height);
            if canvas.size != size {
                *canvas = self::canvas(width, height);
            }
            canvas.target.clone()
        };
        set_camera(&Camera2D {
            render_target: Some(target.clone()),
            ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, width, height))
        });
        clear_background(BLACK);
        self.nebula.draw(width, height, seconds, Vec2::ZERO);
        let eye = eye_for(width / height.max(1.0));
        set_camera(&Camera3D {
            render_target: Some(target.clone()),
            ..lens(eye)
        });
        // Behind the planet, which covers its middle: the glow only shows round the edge.
        let halo = [halo()];
        self.glow.bind();
        self.glow
            .draw(&mesh_of(&halo), Mat4::IDENTITY, Falloff::Soft);
        self.glow.release();
        self.lit.bind(&lighting(), eye);
        self.lit.draw(
            &self.planet,
            planet_matrix(seconds, self.planet.body_radius),
            &surface(),
        );
        self.lit.release();
        set_default_camera();
        target
    }
}

#[cfg(test)]
#[path = "backdrop.test.rs"]
mod tests;
