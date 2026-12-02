use super::*;
use crate::space::{Galaxy, MeteorId, Pose, SystemId};

fn meteor_at(position: Vec3, radius: f32) -> Meteor {
    Meteor {
        id: MeteorId(1),
        position,
        radius,
        mesh_variant: 0,
        spin_axis: Vec3::Y,
        spin_speed: 0.0,
        angle: 0.0,
        spin_phase: 0.0,
        drift: Vec3::ZERO,
        shade: 1.0,
    }
}

#[test]
fn miss_does_nothing() {
    let mut ship = Ship::new(Pose::default());
    let m = meteor_at(Vec3::new(0.0, 0.0, 50.0), 3.0);
    assert!(collide_meteors(&mut ship, &[m]).is_none());
    assert_eq!(ship.pose.position, Vec3::ZERO);
}

#[test]
fn head_on_meteor_bounces_ship_back() {
    let mut ship = Ship::new(Pose::default());
    let m = meteor_at(Vec3::new(0.0, 0.0, 4.0), 3.0);
    let impact = collide_meteors(&mut ship, std::slice::from_ref(&m)).expect("hit");
    assert!(impact.normal.z < -0.99);
    assert!(impact.strength > 50.0);
    assert!(ship.velocity.z < 0.0);
    assert!(ship.pose.position.distance(m.position) >= m.radius + SHIP_RADIUS - 1e-4);
}

#[test]
fn star_and_planets_push_ship_out() {
    let system = Galaxy::from_seed(3).system(SystemId(0));
    let mut ship = Ship::new(Pose {
        position: Vec3::new(1.0, 0.0, 0.0),
        ..Pose::default()
    });
    assert!(collide_star(&mut ship, &system).is_some());
    assert!(ship.pose.position.length() >= system.star.radius + SHIP_RADIUS - 1e-3);

    let p = &system.planets[0];
    let c = planet_position(p, 5.0);
    let mut ship = Ship::new(Pose {
        position: c,
        ..Pose::default()
    });
    assert!(collide_planets(&mut ship, &system, 5.0).is_some());
    assert!(ship.pose.position.distance(c) >= p.radius + SHIP_RADIUS - 1e-3);
}
