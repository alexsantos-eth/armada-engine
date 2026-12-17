use super::*;

fn quad() -> [Vertex; 4] {
    billboard(
        vec3(1.0, 2.0, 3.0),
        Vec3::X,
        Vec3::Y,
        2.0,
        [255, 128, 0, 200],
        Twinkle {
            phase: 1.0,
            speed: 2.0,
            depth: 0.5,
        },
    )
}

#[test]
fn a_billboard_surrounds_its_centre_in_the_plane_of_right_and_up() {
    let quad = quad();
    let sum: Vec3 = quad.iter().map(|v| v.position).sum::<Vec3>() / 4.0;
    assert!((sum - vec3(1.0, 2.0, 3.0)).length() < 1e-6);
    assert!(quad.iter().all(|v| (v.position.z - 3.0).abs() < 1e-6));
    assert!((quad[2].position - quad[0].position).length() > 5.0);
    assert_eq!(quad[0].uv, vec2(0.0, 0.0));
    assert_eq!(quad[2].uv, vec2(1.0, 1.0));
}

#[test]
fn the_twinkle_rides_in_the_normal() {
    let vertex = quad()[1];
    assert_eq!(vertex.normal, vec4(1.0, 2.0, 0.5, 0.0));
    assert_eq!(vertex.color, [255, 128, 0, 200]);
}

#[test]
fn many_quads_split_into_meshes_that_fit() {
    let quads = vec![quad(); QUADS_PER_MESH * 2 + 3];
    let meshes = mesh_of(&quads);
    assert_eq!(meshes.len(), 3);
    assert_eq!(meshes[0].vertices.len(), QUADS_PER_MESH * 4);
    assert_eq!(meshes[2].indices.len(), 18);
    assert!(
        meshes
            .iter()
            .all(|m| m.indices.iter().all(|&i| usize::from(i) < m.vertices.len()))
    );
}

#[test]
fn glows_add_up_and_smoke_blends_and_neither_writes_depth() {
    let (glow, smoke) = (glow_params(), smoke_params());
    assert!(!glow.pipeline_params.depth_write && !smoke.pipeline_params.depth_write);
    assert_ne!(
        glow.pipeline_params.color_blend,
        smoke.pipeline_params.color_blend
    );
    assert_eq!(glow.uniforms.len(), 1);
    assert!(smoke.uniforms.is_empty());
}
