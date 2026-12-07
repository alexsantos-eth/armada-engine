use super::*;
use iso::player::voxel_faces;

fn unit() -> VoxelFaces {
    voxel_faces(1.0, 64.0, 32.0, 32.0)
}

#[test]
fn a_blob_has_a_middle_and_two_rings() {
    let blob = blob(&unit());
    assert_eq!(blob.corners.len(), 1 + 2 * SEGMENTS);
    assert_eq!(blob.indices.len(), 9 * SEGMENTS);
    assert!(
        blob.indices
            .iter()
            .all(|&i| (i as usize) < blob.corners.len())
    );
}

#[test]
fn the_rim_stays_inside_the_voxels_box_and_touches_its_sides() {
    let faces = unit();
    let blob = blob(&faces);
    let rim = &blob.corners[1 + SEGMENTS..];
    let widest = rim.iter().map(|c| c.at.0.abs()).fold(0.0, f32::max);
    assert!((widest - 32.0).abs() < 0.5);
    assert!(rim.iter().all(|c| c.at.1 >= -48.1 && c.at.1 <= 16.1));
}

#[test]
fn the_weights_of_every_corner_add_up_to_one() {
    for corner in blob(&unit()).corners {
        let sum: f32 = corner.weights.iter().sum();
        assert!((sum - 1.0).abs() < 1e-5);
        assert!(corner.weights.iter().all(|w| *w >= -1e-6));
    }
}

#[test]
fn the_top_of_a_blob_faces_up_and_the_bottom_faces_its_sides() {
    let top = weights(0.0, -1.0);
    let bottom = weights(0.0, 1.0);
    assert!(top[0] > 0.99);
    assert!(bottom[0] < 0.01);
}

#[test]
fn the_left_leans_to_the_left_face_and_the_right_to_the_right() {
    let left = weights(-1.0, 0.8);
    let right = weights(1.0, 0.8);
    assert!(left[1] > left[2]);
    assert!(right[2] > right[1]);
}

#[test]
fn an_unlit_corner_takes_the_mix_of_the_face_colours() {
    let colours = [
        Color::new(1.0, 0.0, 0.0, 1.0),
        Color::new(0.0, 1.0, 0.0, 0.5),
        Color::new(0.0, 0.0, 1.0, 0.5),
    ];
    let corner = Corner {
        at: (0.0, 0.0),
        weights: [0.5, 0.25, 0.25],
    };
    let mixed = shaded(&corner, &colours);
    assert_eq!((mixed.r, mixed.g, mixed.b), (0.5, 0.25, 0.25));
    assert_eq!(mixed.a, 0.75);
}
