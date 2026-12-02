use super::*;
use crate::space::Galaxy;

fn systems() -> Vec<StarSystem> {
    let g = Galaxy::from_seed(2024);
    (0..40).map(|i| g.system(SystemId(i))).collect()
}

#[test]
fn counts_are_in_range() {
    for s in systems() {
        assert!((3..=6).contains(&s.planets.len()));
        assert!((1..=2).contains(&s.belts.len()));
        for (i, p) in s.planets.iter().enumerate() {
            assert_eq!(p.id.index as usize, i);
            assert!((p.scale * PLANET_MESH_RADIUS - p.radius).abs() < 1e-4);
        }
    }
}

#[test]
fn planets_clear_star_and_each_other() {
    for s in systems() {
        let mut bands: Vec<(f32, f32)> = s
            .planets
            .iter()
            .map(|p| {
                (
                    p.orbit_radius - p.approach_radius,
                    p.orbit_radius + p.approach_radius,
                )
            })
            .collect();
        for p in &s.planets {
            assert!(p.orbit_radius - p.approach_radius > s.star.radius + 50.0);
        }
        bands.sort_by(|a, b| a.0.total_cmp(&b.0));
        for w in bands.windows(2) {
            assert!(w[0].1 < w[1].0, "orbit bands overlap");
        }
        for t in [0.0, 100.0, 5000.0] {
            for a in &s.planets {
                for b in &s.planets {
                    if a.id != b.id {
                        let d = planet_position(a, t).distance(planet_position(b, t));
                        assert!(d > a.radius + b.radius);
                    }
                }
            }
        }
    }
}

#[test]
fn belts_clear_of_planet_orbits_and_each_other() {
    for s in systems() {
        for b in &s.belts {
            assert!(b.inner_radius > s.star.radius);
            for p in &s.planets {
                let lo = p.orbit_radius - p.approach_radius;
                let hi = p.orbit_radius + p.approach_radius;
                assert!(b.outer_radius < lo || b.inner_radius > hi);
            }
            for o in &s.belts {
                if o != b {
                    assert!(b.outer_radius < o.inner_radius || b.inner_radius > o.outer_radius);
                }
            }
        }
    }
}

#[test]
fn gate_and_spawn_are_outside_and_spawn_faces_star() {
    for s in systems() {
        let outer = s
            .planets
            .iter()
            .map(|p| p.orbit_radius + p.approach_radius)
            .chain(s.belts.iter().map(|b| b.outer_radius))
            .fold(0.0, f32::max);
        assert!(s.gate.position.length() > outer);
        assert!(s.spawn.position.length() > outer);
        let toward_star = (-s.spawn.position).normalized();
        assert!(s.spawn.forward().dot(toward_star) > 0.999);
        assert!(s.gate.position.distance(s.spawn.position) > s.gate.trigger_radius * 2.0);
    }
}

#[test]
fn planet_orbits_around_star() {
    let s = &systems()[0];
    let p = &s.planets[0];
    for t in [0.0, 33.0, 900.0] {
        let pos = planet_position(p, t);
        let r = (pos.x * pos.x + pos.z * pos.z).sqrt();
        assert!((r - p.orbit_radius).abs() < 0.01);
    }
    assert_ne!(planet_position(p, 0.0), planet_position(p, 60.0));
}

#[test]
fn belt_density_only_inside_belts() {
    let s = &systems()[0];
    let b = &s.belts[0];
    let mid = (b.inner_radius + b.outer_radius) * 0.5;
    assert!(s.belt_density_at(Vec3::new(mid, 0.0, 0.0), 0.0) > 0.0);
    assert_eq!(
        s.belt_density_at(Vec3::new(mid, b.thickness, 0.0), 0.0),
        0.0
    );
    assert_eq!(s.belt_density_at(Vec3::ZERO, 0.0), 0.0);
}
