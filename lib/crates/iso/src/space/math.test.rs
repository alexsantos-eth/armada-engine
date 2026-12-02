use super::*;

#[test]
fn rng_is_reproducible_and_in_range() {
    let mut a = Rng::new(7);
    let mut b = Rng::new(7);
    for _ in 0..100 {
        let u = a.unit();
        assert_eq!(u, b.unit());
        assert!((0.0..1.0).contains(&u));
    }
    assert_ne!(Rng::new(1).next_u64(), Rng::new(2).next_u64());
}

#[test]
fn forward_is_unit_and_faces_yaw() {
    let f = forward_from(0.0, 0.0);
    assert!((f.z - 1.0).abs() < 1e-5);
    let g = forward_from(1.2, 0.4);
    assert!((g.length() - 1.0).abs() < 1e-5);
    let yaw = yaw_toward(3.0, 4.0);
    let h = forward_from(yaw, 0.0);
    assert!((h.x - 0.6).abs() < 1e-5 && (h.z - 0.8).abs() < 1e-5);
}

#[test]
fn axes_are_orthonormal() {
    let p = Pose {
        yaw: 0.7,
        pitch: 0.3,
        roll: 0.5,
        ..Pose::default()
    };
    let (r, u, f) = p.axes();
    assert!(r.dot(u).abs() < 1e-4 && r.dot(f).abs() < 1e-4 && u.dot(f).abs() < 1e-4);
    assert!((r.length() - 1.0).abs() < 1e-4);
}

#[test]
fn wrap_angle_stays_in_half_turn() {
    for a in [-10.0_f32, -3.2, 0.0, 3.2, 10.0] {
        let w = wrap_angle(a);
        assert!(w > -PI - 1e-5 && w <= PI + 1e-5);
    }
}
