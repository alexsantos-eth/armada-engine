use iso::space::{MeteorId, PlanetId, SystemId, Vec3 as DomainVec3};

use super::*;

fn pose(yaw: f32, pitch: f32, roll: f32) -> Pose {
    Pose {
        position: DomainVec3::ZERO,
        yaw,
        pitch,
        roll,
    }
}

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-4
}

#[test]
fn the_ship_mesh_nose_points_where_the_pose_flies() {
    for (yaw, pitch) in [(0.0, 0.0), (1.2, 0.3), (-2.5, -0.6), (3.0, 0.9)] {
        let p = pose(yaw, pitch, 0.0);
        let matrix = pose_matrix(&p, Vec3::ZERO, 1.0);
        let (right, up, forward) = p.axes();
        assert!(close(matrix.transform_vector3(Vec3::X), glam_of(forward)));
        assert!(close(matrix.transform_vector3(Vec3::Y), glam_of(up)));
        assert!(close(matrix.transform_vector3(Vec3::Z), glam_of(right)));
    }
}

#[test]
fn at_yaw_zero_the_nose_faces_plus_z_and_the_right_wing_minus_x() {
    let matrix = pose_matrix(&pose(0.0, 0.0, 0.0), Vec3::ZERO, 1.0);
    assert!(close(matrix.transform_vector3(Vec3::X), Vec3::Z));
    assert!(close(matrix.transform_vector3(Vec3::Z), -Vec3::X));
}

#[test]
fn the_ship_matrix_keeps_handedness_so_back_faces_stay_back() {
    for roll in [0.0, 0.7, -0.7] {
        let matrix = pose_matrix(&pose(0.4, 0.2, roll), Vec3::ZERO, 0.5);
        assert!(matrix.determinant() > 0.0);
    }
}

#[test]
fn a_ship_never_hit_does_not_wobble() {
    let wobble = Wobble::default();
    assert_eq!(wobble.roll(), 0.0);
    assert_eq!(wobble.jolt(), 0.0);
}

#[test]
fn the_wobble_rolls_the_ship_then_stops() {
    let mut wobble = Wobble::default();
    wobble.hit();
    wobble.step(0.02);
    assert!(wobble.roll().abs() > 0.05);
    let rolled = ship_matrix(&pose(0.0, 0.0, 0.0), &wobble);
    let still = ship_matrix(&pose(0.0, 0.0, 0.0), &Wobble::default());
    assert!(!close(
        rolled.transform_vector3(Vec3::Y),
        still.transform_vector3(Vec3::Y)
    ));
    wobble.step(WOBBLE_SECS);
    assert_eq!(wobble.roll(), 0.0);
    assert_eq!(wobble.jolt(), 0.0);
}

#[test]
fn the_ship_matrix_scales_the_mesh_to_its_size() {
    let matrix = ship_matrix(&pose(0.0, 0.0, 0.0), &Wobble::default());
    let nose = matrix.transform_point3(vec3(21.0, 0.0, 0.0));
    assert!((nose.length() - 21.0 * SHIP_SCALE).abs() < 1e-4);
}

fn planet() -> Planet {
    Planet {
        id: PlanetId {
            system: SystemId(0),
            index: 0,
        },
        orbit_radius: 300.0,
        orbit_speed: 0.01,
        phase: 0.5,
        height: 0.0,
        radius: 12.0,
        spin: 0.3,
        tint: [255, 255, 255],
        approach_radius: 50.0,
    }
}

#[test]
fn a_planet_body_comes_out_at_the_planets_radius() {
    let matrix = planet_matrix(&planet(), vec3(5.0, 0.0, 0.0), 10.0, 26.0);
    let surface = matrix.transform_point3(vec3(26.0, 0.0, 0.0)) - vec3(5.0, 0.0, 0.0);
    assert!((surface.length() - 12.0).abs() < 1e-3);
}

#[test]
fn a_meteor_is_drawn_a_little_over_its_collision_radius() {
    let meteor = Meteor {
        id: MeteorId(1),
        position: DomainVec3::ZERO,
        radius: 4.0,
        mesh_variant: 1,
        spin_axis: DomainVec3::new(0.0, 0.0, 0.0),
        spin_speed: 1.0,
        angle: 1.0,
        spin_phase: 0.0,
        drift: DomainVec3::ZERO,
        shade: 0.8,
    };
    let matrix = meteor_matrix(&meteor, Vec3::ZERO, 20.0);
    let far = matrix.transform_point3(vec3(20.0, 0.0, 0.0));
    assert!((far.length() - 4.0 * METEOR_FIT).abs() < 1e-3);
}

#[test]
fn the_gate_ring_axis_points_at_the_star() {
    let at = vec3(300.0, 0.0, 100.0);
    let matrix = gate_matrix(at, 0.0, 1.0);
    let axis = matrix.transform_vector3(Vec3::X);
    assert!(close(axis, (-at).normalize()));
    assert!(matrix.determinant() > 0.0);
    let spun = gate_matrix(at, 3.0, 1.0);
    assert!(close(spun.transform_vector3(Vec3::X), axis));
}

#[test]
fn a_cool_star_keeps_a_cool_tint() {
    let blue = star_tint([200, 220, 255]);
    assert!(blue.z >= blue.x);
    assert!(blue.max_element() <= 1.0);
}

#[test]
fn planets_wear_the_loading_rim_with_a_brighter_fill() {
    let (planet, loading) = (planet_lighting(), super::super::backdrop::lighting());
    assert_eq!(
        (planet.rim, planet.rim_edge),
        (loading.rim, loading.rim_edge)
    );
    assert!(planet.ambient_top.min_element() > loading.ambient_top.max_element());
}

#[test]
fn a_planets_halo_is_wider_than_the_planet_and_faces_the_camera() {
    let view = CameraView {
        eye: vec3(0.0, 0.0, -10.0),
        target: Vec3::ZERO,
        up: Vec3::Y,
        fov: 1.0,
    };
    let (right, up) = facing(&view);
    assert!(right.dot(up).abs() < 1e-6);
    let quad = planet_halo(vec3(1.0, 2.0, 3.0), 10.0, right, up);
    let width = (quad[0].position - quad[1].position).length();
    assert!(width > 20.0, "{width}");
    assert!(quad.iter().all(|v| (v.position.z - 3.0).abs() < 1e-4));
}
