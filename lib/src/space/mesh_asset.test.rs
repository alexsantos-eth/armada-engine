use super::*;

fn encode(positions: &[[f32; 3]], indices: &[u16]) -> Vec<u8> {
    let mut bytes = b"AMSH".to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((positions.len() as u32).to_le_bytes());
    bytes.extend((indices.len() as u32).to_le_bytes());
    for position in positions {
        for value in position {
            bytes.extend(value.to_le_bytes());
        }
    }
    for _ in positions {
        bytes.extend([0_u8, 127, 0, 0]);
    }
    for k in 0..positions.len() {
        bytes.extend([10 + (k % 200) as u8, 20, 30, 255]);
    }
    for index in indices {
        bytes.extend(index.to_le_bytes());
    }
    bytes
}

fn triangle() -> Vec<u8> {
    encode(
        &[[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 2.0, 0.0]],
        &[0, 1, 2],
    )
}

#[test]
fn a_synthetic_mesh_round_trips() {
    let data = parse(&triangle()).expect("valid mesh");
    assert_eq!(data.positions[1], [4.0, 0.0, 0.0]);
    assert_eq!(data.normals[0], [0, 127, 0]);
    assert_eq!(data.colors[2], [12, 20, 30, 255]);
    assert_eq!(data.indices, vec![0, 1, 2]);
}

#[test]
fn the_normal_travels_in_the_vertex_normal_scaled_to_unit() {
    let meshes = chunks(&parse(&triangle()).unwrap());
    assert_eq!(meshes.len(), 1);
    let vertex = meshes[0].vertices[0];
    assert!((vertex.normal.y - 1.0).abs() < 1e-6);
    assert_eq!(vertex.color, [10, 20, 30, 255]);
    assert_eq!(vertex.uv, Vec2::ZERO);
}

#[test]
fn a_bad_header_is_refused() {
    let mut bytes = triangle();
    bytes[0] = b'X';
    assert!(parse(&bytes).is_err());
    let mut bytes = triangle();
    bytes[4] = 2;
    assert!(parse(&bytes).unwrap_err().contains("version"));
    assert!(parse(&[1, 2, 3]).is_err());
}

#[test]
fn a_wrong_size_or_stray_index_is_refused() {
    let mut bytes = triangle();
    bytes.pop();
    assert!(parse(&bytes).is_err());
    let stray = encode(&[[0.0; 3], [1.0; 3], [2.0; 3]], &[0, 1, 9]);
    assert!(parse(&stray).unwrap_err().contains("index"));
    let partial = encode(&[[0.0; 3], [1.0; 3], [2.0; 3]], &[0, 1]);
    assert!(parse(&partial).is_err());
}

#[test]
fn a_big_mesh_is_split_into_chunks_that_each_fit() {
    let count = 2000_u16;
    let positions: Vec<[f32; 3]> = (0..count * 3).map(|k| [f32::from(k), 0.0, 0.0]).collect();
    let indices: Vec<u16> = (0..count * 3).collect();
    let data = parse(&encode(&positions, &indices)).unwrap();
    let meshes = chunks(&data);
    assert!(meshes.len() >= 2);
    let mut triangles = 0;
    for mesh in &meshes {
        assert!(mesh.vertices.len() <= CHUNK_VERTICES);
        assert!(mesh.indices.len() <= CHUNK_INDICES);
        assert!(
            mesh.indices
                .iter()
                .all(|&i| usize::from(i) < mesh.vertices.len())
        );
        triangles += mesh.indices.len() / 3;
    }
    assert_eq!(triangles, usize::from(count));
}

#[test]
fn shared_vertices_stay_shared_inside_a_chunk() {
    let positions = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]];
    let data = parse(&encode(&positions, &[0, 1, 2, 2, 1, 3])).unwrap();
    let meshes = chunks(&data);
    assert_eq!(meshes.len(), 1);
    assert_eq!(meshes[0].vertices.len(), 4);
}

#[test]
fn the_measures_come_from_the_vertices() {
    let data = parse(&triangle()).unwrap();
    let (radius, body) = measures(&data);
    assert!((radius - 4.0).abs() < 1e-6);
    assert!((body - 2.0).abs() < 1e-6);
}
