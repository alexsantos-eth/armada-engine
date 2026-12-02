use super::*;

fn centre(quad: &[Vertex; 4]) -> Vec3 {
    quad.iter().map(|v| v.position).sum::<Vec3>() / 4.0
}

#[test]
fn the_same_seed_gives_the_same_sky() {
    let a = star_quads(7, 50);
    let b = star_quads(7, 50);
    assert_eq!(a.len(), 50);
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(x[0].position, y[0].position);
    }
    assert_ne!(star_quads(8, 50)[0][0].position, a[0][0].position);
}

#[test]
fn every_star_sits_on_the_far_sphere_facing_the_centre() {
    for quad in star_quads(3, 200) {
        let at = centre(&quad);
        assert!((at.length() - SKY_RADIUS).abs() < 1.0);
        let side_a = quad[1].position - quad[0].position;
        let side_b = quad[3].position - quad[0].position;
        let normal = side_a.cross(side_b).normalize();
        assert!(normal.dot(at.normalize()).abs() > 0.999);
    }
}

#[test]
fn stars_are_small_and_the_nebula_is_faint() {
    for quad in star_quads(3, 100) {
        let size = (quad[1].position - quad[0].position).length();
        assert!(size < 0.02 * SKY_RADIUS);
    }
    for quad in nebula_quads(3) {
        assert!(quad[0].color[3] < 64);
    }
    assert_eq!(nebula_quads(3).len(), CLUSTERS * BLOBS_PER_CLUSTER);
}

#[test]
fn the_gradient_runs_from_a_deep_blue_top_to_a_purple_bottom() {
    let mesh = gradient(800.0, 600.0);
    assert_eq!(mesh.vertices[2].position, vec3(800.0, 600.0, 0.0));
    assert!(mesh.vertices[0].color[2] < mesh.vertices[2].color[2]);
    assert!(mesh.vertices[0].color[0] < mesh.vertices[2].color[0]);
}

#[test]
fn tangents_are_perpendicular_even_at_the_poles() {
    for direction in [Vec3::Y, -Vec3::Y, vec3(1.0, 1.0, 0.0).normalize()] {
        let (right, up) = tangents(direction);
        assert!(right.dot(direction).abs() < 1e-5);
        assert!(up.dot(direction).abs() < 1e-5);
        assert!(right.dot(up).abs() < 1e-5);
    }
}
