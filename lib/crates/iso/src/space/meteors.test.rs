use super::*;
use crate::space::{Galaxy, SystemId};

fn system() -> StarSystem {
    Galaxy::from_seed(9).system(SystemId(0))
}

fn belt_point(s: &StarSystem) -> Vec3 {
    let b = &s.belts[0];
    Vec3::new((b.inner_radius + b.outer_radius) * 0.5, 0.0, 0.0)
}

fn flown(s: &StarSystem) -> MeteorField {
    let mut f = MeteorField::new();
    let mut pos = belt_point(s);
    for i in 0..120 {
        pos.z += 3.0;
        f.update(pos, s, f64::from(i) / 60.0, 1.0 / 60.0);
    }
    f
}

#[test]
fn same_seed_same_field() {
    let s = system();
    assert_eq!(flown(&s).meteors(), flown(&s).meteors());
}

#[test]
fn fresh_seed_is_path_independent() {
    let s = system();
    let p = belt_point(&s);
    let mut a = MeteorField::new();
    let mut b = MeteorField::new();
    a.update(p, &s, 0.0, 0.0);
    b.update(p, &s, 0.0, 0.0);
    assert_eq!(a.meteors(), b.meteors());
    assert!(!a.meteors().is_empty());
}

#[test]
fn capped_and_in_valid_ranges() {
    let s = system();
    let f = flown(&s);
    assert!(f.meteors().len() <= METEOR_CAP);
    for m in f.meteors() {
        assert!(m.mesh_variant < MESH_VARIANTS);
        assert!((0.6..=1.0).contains(&m.shade));
        assert!(m.radius > 0.0);
    }
}

#[test]
fn belts_are_denser_than_open_space() {
    let s = system();
    let mut belt = MeteorField::new();
    belt.update(belt_point(&s), &s, 0.0, 0.0);
    let far = Vec3::new(0.0, 2000.0, 0.0);
    let mut open = MeteorField::new();
    open.update(far, &s, 0.0, 0.0);
    assert!(
        belt.meteors().len() > open.meteors().len() + 10,
        "{} vs {}",
        belt.meteors().len(),
        open.meteors().len()
    );
}

#[test]
fn meteors_follow_the_ship() {
    let s = system();
    let mut f = MeteorField::new();
    f.update(belt_point(&s), &s, 0.0, 0.0);
    let away = Vec3::new(0.0, 5000.0, 0.0);
    f.update(away, &s, 1.0, 1.0 / 60.0);
    assert!(
        f.meteors()
            .iter()
            .all(|m| m.position.distance(away) < 5.0 * CELL_SIZE)
    );
}

#[test]
fn drift_moves_meteors() {
    let s = system();
    let mut f = MeteorField::new();
    let p = belt_point(&s);
    f.update(p, &s, 0.0, 0.0);
    let before = f.meteors().to_vec();
    f.update(p, &s, 1.0, 1.0);
    let moved = f
        .meteors()
        .iter()
        .filter_map(|m| before.iter().find(|b| b.id == m.id).map(|b| (m, b)))
        .any(|(m, b)| m.position != b.position && m.angle != b.angle);
    assert!(moved);
}
