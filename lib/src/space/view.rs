//! Draws a [`SpaceState`]: the nebula, star, planets with their violet rim and halo, meteors, the jump gate,
//! the ship with its thruster flame, and the ship's wobble when it is hit (never a camera shake).
//!
//! Every position is drawn relative to the ship, so large world coordinates never reach an `f32`
//! matrix. Meshes face +x as the nose; the matrices here map that to the domain's forward.

use iso::space::{Meteor, Planet, Pose, SpaceEvent, SpaceState, planet_position};
use std::cell::Cell;

use macroquad::models::Vertex;
use macroquad::prelude::*;

use super::backdrop::{HALO, HALO_HALF, lighting as loading_lighting};
use super::camera::{CameraView, ChaseCamera, glam_of};
use super::glow::{Falloff, GlowMaterial, SmokeMaterial, Twinkle, billboard, mesh_of};
use super::material::{Lighting, SpaceMaterial, Surface, sun_direction};
use super::mesh_asset::{self, SpaceMesh};
use super::nebula::{Nebula, heading, pan_for, unwrap_turn};
use super::thrusters::{Flame, Thrusters};

/// The ship's mesh scale: its 42-unit hull becomes a ship a little under nine units long, about a
/// quarter of the screen wide from the chase camera.
pub(crate) const SHIP_SCALE: f32 = 0.184;
/// How much bigger than a meteor's collision radius its rock is drawn.
pub(crate) const METEOR_FIT: f32 = 1.1;
/// Seconds a hit wobbles the ship.
pub(crate) const WOBBLE_SECS: f32 = 0.7;
/// Where the thruster nozzles are in ship-mesh units.
const NOZZLES: [Vec3; 2] = [vec3(-21.0, -3.75, 5.15), vec3(-21.0, -3.75, -5.15)];
/// Axial tilt of the planets, radians.
const PLANET_TILT: f32 = 0.35;
/// The far plane of the camera: beyond the sky sphere.
const Z_FAR: f32 = 20000.0;

const METEORS: [&str; 4] = ["meteor_a", "meteor_b", "meteor_c", "meteor_d"];

/// The meshes of the scene.
pub(crate) struct SpaceMeshes {
    pub(crate) ship: SpaceMesh,
    pub(crate) meteors: Vec<SpaceMesh>,
    pub(crate) planet: SpaceMesh,
    pub(crate) star: SpaceMesh,
    pub(crate) gate: SpaceMesh,
}

impl SpaceMeshes {
    async fn load() -> Result<Self, String> {
        let mut meteors = Vec::new();
        for name in METEORS {
            meteors.push(mesh_asset::load(name).await?);
        }
        Ok(Self {
            ship: mesh_asset::load("ship").await?,
            meteors,
            planet: mesh_asset::load("planet_home").await?,
            star: mesh_asset::load("star").await?,
            gate: mesh_asset::load("gate").await?,
        })
    }
}

/// The ship's shake after a hit: a roll and a jolt that die away.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wobble {
    age: f32,
}

impl Default for Wobble {
    fn default() -> Self {
        Self { age: WOBBLE_SECS }
    }
}

impl Wobble {
    /// Starts the wobble.
    pub(crate) fn hit(&mut self) {
        self.age = 0.0;
    }

    /// Advances `dt` seconds.
    pub(crate) fn step(&mut self, dt: f32) {
        self.age = (self.age + dt).min(WOBBLE_SECS);
    }

    fn strength(&self) -> f32 {
        let left = 1.0 - self.age / WOBBLE_SECS;
        left * left
    }

    /// Extra roll, radians.
    pub(crate) fn roll(&self) -> f32 {
        (self.age * 38.0).sin() * 0.5 * self.strength()
    }

    /// Jolt along the ship's up axis, world units.
    pub(crate) fn jolt(&self) -> f32 {
        (self.age * 55.0).sin() * 0.14 * self.strength()
    }
}

/// The matrix of a mesh whose +x is the nose, +y up and +z the right wing, for a body posed as
/// `pose`, drawn at `at` with uniform `scale`.
pub(crate) fn pose_matrix(pose: &Pose, at: Vec3, scale: f32) -> Mat4 {
    let (right, up, forward) = pose.axes();
    Mat4::from_cols(
        (glam_of(forward) * scale).extend(0.0),
        (glam_of(up) * scale).extend(0.0),
        (glam_of(right) * scale).extend(0.0),
        at.extend(1.0),
    )
}

/// The ship's matrix, with the hit wobble.
pub(crate) fn ship_matrix(pose: &Pose, wobble: &Wobble) -> Mat4 {
    let shaken = Pose {
        roll: pose.roll + wobble.roll(),
        ..*pose
    };
    let (_, up, _) = shaken.axes();
    pose_matrix(&shaken, glam_of(up) * wobble.jolt(), SHIP_SCALE)
}

/// A planet's matrix: tilted, spinning, scaled so the mesh body has the planet's radius.
pub(crate) fn planet_matrix(planet: &Planet, at: Vec3, time: f64, body_radius: f32) -> Mat4 {
    let turn = planet.spin * time as f32 + planet.phase;
    Mat4::from_translation(at)
        * Mat4::from_rotation_z(PLANET_TILT)
        * Mat4::from_rotation_y(turn)
        * Mat4::from_scale(Vec3::splat(planet.radius / body_radius))
}

/// A meteor's matrix: spinning on its axis, scaled to its radius.
pub(crate) fn meteor_matrix(meteor: &Meteor, at: Vec3, mesh_radius: f32) -> Mat4 {
    let axis = glam_of(meteor.spin_axis).try_normalize().unwrap_or(Vec3::Y);
    Mat4::from_translation(at)
        * Mat4::from_axis_angle(axis, meteor.angle)
        * Mat4::from_scale(Vec3::splat(meteor.radius * METEOR_FIT / mesh_radius))
}

/// The gate's matrix: its ring axis (mesh x) points at the star, spinning slowly about it.
pub(crate) fn gate_matrix(at: Vec3, time: f64, scale: f32) -> Mat4 {
    let axis = (-at).try_normalize().unwrap_or(Vec3::X);
    let side = axis.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::Z);
    let up = side.cross(axis);
    Mat4::from_cols(
        axis.extend(0.0),
        up.extend(0.0),
        side.extend(0.0),
        at.extend(1.0),
    ) * Mat4::from_rotation_x(time as f32 * 0.25)
        * Mat4::from_scale(Vec3::splat(scale))
}

/// The star's tint: its colour, kept close to the baked warm of the mesh.
pub(crate) fn star_tint(color: [u8; 3]) -> Vec3 {
    let star = vec3(
        f32::from(color[0]),
        f32::from(color[1]),
        f32::from(color[2]),
    ) / 255.0;
    star.lerp(Vec3::ONE, 0.35)
}

/// The planets' light: the loading screen's (white key, violet rim) with a brighter fill, so a
/// planet seen against its star still shows its colours on the night side.
pub(crate) fn planet_lighting() -> Lighting {
    Lighting {
        ambient_top: vec3(0.46, 0.44, 0.6),
        ambient_bottom: vec3(0.32, 0.28, 0.44),
        ..loading_lighting()
    }
}

/// The camera's right and up, for quads that face it.
pub(crate) fn facing(view: &CameraView) -> (Vec3, Vec3) {
    let forward = (view.target - view.eye).normalize();
    let right = forward.cross(view.up).normalize();
    (right, right.cross(forward))
}

/// The violet glow round a planet of `radius` at `at`, facing the camera.
pub(crate) fn planet_halo(at: Vec3, radius: f32, right: Vec3, up: Vec3) -> [Vertex; 4] {
    billboard(at, right, up, radius * HALO_HALF, HALO, Twinkle::default())
}

/// Everything the scene needs to draw, and the state that only the picture has.
pub(crate) struct SpaceView {
    meshes: SpaceMeshes,
    lit: SpaceMaterial,
    glow: GlowMaterial,
    smoke: SmokeMaterial,
    nebula: Nebula,
    /// The camera's heading so far, unwrapped, and its last raw value: the sky follows it.
    turn: Cell<(f32, f32)>,
    camera: ChaseCamera,
    thrusters: Thrusters,
    wobble: Wobble,
}

impl SpaceView {
    /// Loads the meshes and compiles the shaders; `seed` shapes the flame.
    pub(crate) async fn load(seed: u64, ship: &Pose) -> Result<Self, String> {
        Ok(Self {
            meshes: SpaceMeshes::load().await?,
            lit: SpaceMaterial::load()?,
            glow: GlowMaterial::load()?,
            smoke: SmokeMaterial::load()?,
            nebula: Nebula::load()?,
            turn: Cell::new((0.0, 0.0)),
            camera: ChaseCamera::new(ship),
            thrusters: Thrusters::new(seed),
            wobble: Wobble::default(),
        })
    }

    /// Advances the picture by `dt` seconds after the state stepped and said `events`.
    pub(crate) fn update(&mut self, state: &SpaceState, events: &[SpaceEvent], dt: f32) {
        for event in events {
            match event {
                SpaceEvent::Hit => self.wobble.hit(),
                SpaceEvent::Respawn | SpaceEvent::Jump(_) => self.camera.snap(&state.ship.pose),
                _ => {}
            }
        }
        self.wobble.step(dt);
        self.camera.step(&state.ship.pose, state.ship.boost, dt);
        let pose = &state.ship.pose;
        let ship_to_world = pose_matrix(pose, glam_of(pose.position), 1.0);
        let nozzles: Vec<Vec3> = NOZZLES
            .iter()
            .map(|nozzle| ship_to_world.transform_point3(*nozzle * SHIP_SCALE))
            .collect();
        self.thrusters.update(
            &Flame {
                nozzles: &nozzles,
                exhaust: -glam_of(pose.forward()),
                up: glam_of(pose.axes().1),
                velocity: glam_of(state.ship.velocity),
                boost: state.ship.boost,
            },
            dt,
        );
    }

    /// Puts the camera and the flame straight behind the ship of `state`, as after a jump.
    pub(crate) fn snap(&mut self, state: &SpaceState) {
        self.camera.snap(&state.ship.pose);
    }

    /// The camera of the frame, relative to the ship.
    pub(crate) fn camera_view(&self, state: &SpaceState) -> CameraView {
        self.camera.view(&state.ship.pose)
    }

    /// Paints the frame: the scene over the window.
    pub(crate) fn draw(&self, state: &SpaceState) {
        let origin = glam_of(state.ship.pose.position);
        let view = self.camera_view(state);
        clear_background(BLACK);
        set_default_camera();
        let forward = (view.target - view.eye).normalize_or_zero();
        let (total, last) = self.turn.get();
        let now = heading(forward);
        let total = unwrap_turn(total, last, now);
        self.turn.set((total, now));
        let (width, height) = (screen_width(), screen_height());
        self.nebula.draw(
            width,
            height,
            state.time,
            pan_for(total, forward, view.fov, height),
        );
        set_camera(&Camera3D {
            position: view.eye,
            target: view.target,
            up: view.up,
            fovy: view.fov,
            projection: Projection::Perspective,
            z_near: 1.0,
            z_far: Z_FAR,
            ..Default::default()
        });
        // Halos go first: the bodies then cover their middles (glows are not hidden by depth here).
        self.draw_halos(state, origin, &view);
        self.draw_bodies(state, origin, &view);
        self.draw_flame(origin, &view);
        set_default_camera();
    }

    fn draw_bodies(&self, state: &SpaceState, origin: Vec3, view: &CameraView) {
        let system = &state.system;
        let lighting = Lighting::for_star(system.star.color);
        self.lit.bind(&lighting, view.eye);
        let surface = |at: Vec3, tint: Vec3| Surface {
            sun_dir: sun_direction(at, origin),
            tint,
            emissive: 0.0,
        };
        let star_at = -origin;
        self.lit.draw(
            &self.meshes.star,
            Mat4::from_translation(star_at)
                * Mat4::from_scale(Vec3::splat(
                    system.star.radius / self.meshes.star.body_radius,
                )),
            &Surface {
                sun_dir: Vec3::Y,
                tint: star_tint(system.star.color),
                emissive: 1.0,
            },
        );
        // The planets are lit as on the loading screen: white key, violet rim, their own colours.
        self.lit.bind(&planet_lighting(), view.eye);
        for planet in &system.planets {
            let at = glam_of(planet_position(planet, state.time)) - origin;
            let body = self.meshes.planet.body_radius;
            self.lit.draw(
                &self.meshes.planet,
                planet_matrix(planet, at, state.time, body),
                &surface(at, Vec3::ONE),
            );
        }
        self.lit.bind(&lighting, view.eye);
        let gate_at = glam_of(system.gate.position) - origin;
        self.lit.draw(
            &self.meshes.gate,
            gate_matrix(
                gate_at,
                state.time,
                system.gate.radius / self.meshes.gate.body_radius,
            ),
            &surface(gate_at, Vec3::ONE),
        );
        for meteor in state.meteors.meteors() {
            let mesh = &self.meshes.meteors[usize::from(meteor.mesh_variant) % METEORS.len()];
            let at = glam_of(meteor.position) - origin;
            self.lit.draw(
                mesh,
                meteor_matrix(meteor, at, mesh.radius),
                &surface(at, Vec3::splat(meteor.shade)),
            );
        }
        let pose = &state.ship.pose;
        let ship_sun = sun_direction(Vec3::ZERO, origin);
        self.lit.draw(
            &self.meshes.ship,
            ship_matrix(pose, &self.wobble),
            &Surface {
                sun_dir: ship_sun,
                tint: Vec3::ONE,
                emissive: 0.0,
            },
        );
        self.lit.release();
    }

    fn draw_halos(&self, state: &SpaceState, origin: Vec3, view: &CameraView) {
        let (right, up) = facing(view);
        let star = &state.system.star;
        let color = star.color;
        let halo = [
            billboard(
                -origin,
                right,
                up,
                star.radius * 3.4,
                [color[0], color[1], color[2], 120],
                Twinkle::default(),
            ),
            billboard(
                -origin,
                right,
                up,
                star.radius * 8.0,
                [color[0], color[1], color[2], 34],
                Twinkle::default(),
            ),
        ];
        let halos: Vec<_> = state
            .system
            .planets
            .iter()
            .map(|planet| {
                let at = glam_of(planet_position(planet, state.time)) - origin;
                planet_halo(at, planet.radius, right, up)
            })
            .collect();
        self.glow.bind();
        self.glow
            .draw(&mesh_of(&halo), Mat4::IDENTITY, Falloff::Soft);
        self.glow
            .draw(&mesh_of(&halos), Mat4::IDENTITY, Falloff::Soft);
        self.glow.release();
    }

    fn draw_flame(&self, origin: Vec3, view: &CameraView) {
        let (right, up) = facing(view);
        let sparks = self.thrusters.quads(right, up, origin);
        self.smoke
            .draw(&mesh_of(&self.thrusters.smoke_quads(right, up, origin)));
        self.glow.bind();
        self.glow
            .draw(&mesh_of(&sparks), Mat4::IDENTITY, Falloff::Soft);
        self.glow.release();
    }
}

#[cfg(test)]
#[path = "view.test.rs"]
mod tests;
