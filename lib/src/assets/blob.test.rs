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
        solid: 1.0,
    };
    let mixed = shaded(&corner, &colours);
    assert_eq!((mixed.r, mixed.g, mixed.b), (0.5, 0.25, 0.25));
    assert_eq!(mixed.a, 0.75);
}

#[test]
fn a_cloud_has_a_third_ring_for_its_soft_rim() {
    let cloud = cloud(&unit());
    assert_eq!(cloud.corners.len(), 1 + 3 * CLOUD_SEGMENTS);
    assert_eq!(cloud.indices.len(), 15 * CLOUD_SEGMENTS);
    assert!(
        cloud
            .indices
            .iter()
            .all(|&i| (i as usize) < cloud.corners.len())
    );
}

#[test]
fn a_cloud_is_lumpy_all_round() {
    let rim: Vec<f32> = (0..CLOUD_SEGMENTS)
        .map(|s| cloud_radius(std::f32::consts::TAU * s as f32 / CLOUD_SEGMENTS as f32))
        .collect();
    let (low, high) = rim
        .iter()
        .fold((f32::MAX, 0.0_f32), |(l, h), r| (l.min(*r), h.max(*r)));
    assert!(high - low > 0.12, "the outline bulges and dips");
    assert!(high < 1.05, "it stays inside the voxel's box");
    let down = std::f32::consts::FRAC_PI_2;
    assert!(
        cloud_radius(down) > 0.6,
        "the underside is lobed, not cut flat"
    );
}

#[test]
fn a_clouds_weights_add_up_to_one() {
    for corner in cloud(&unit()).corners {
        let sum: f32 = corner.weights.iter().sum();
        assert!((sum - 1.0).abs() < 1e-5);
    }
}

#[test]
fn seeds_grow_different_clouds_and_the_same_seed_the_same_one() {
    let shape = |seed| {
        cloud_of(&unit(), seed)
            .corners
            .iter()
            .map(|c| c.at)
            .collect::<Vec<_>>()
    };
    assert_ne!(shape(1), shape(2));
    assert_ne!(shape(7), shape(123_456));
    assert_eq!(shape(9), shape(9));
    let plain: Vec<_> = cloud(&unit()).corners.iter().map(|c| c.at).collect();
    assert_eq!(shape(0), plain);
}

#[test]
fn a_seeded_cloud_stays_in_its_box_and_keeps_its_weights() {
    for seed in 1..200 {
        let grown = cloud_of(&unit(), seed);
        assert_eq!(grown.corners.len(), 1 + 3 * CLOUD_SEGMENTS);
        for corner in &grown.corners {
            let sum: f32 = corner.weights.iter().sum();
            assert!((sum - 1.0).abs() < 1e-5);
        }
        let rim = lobes_for(seed);
        for step in 0..CLOUD_SEGMENTS {
            let angle = std::f32::consts::TAU * step as f32 / CLOUD_SEGMENTS as f32;
            assert!(reach_of(&rim, angle) < 1.25, "seed {seed} bulges too far");
        }
    }
}

#[test]
fn a_cloud_fades_out_at_its_rim_and_a_blob_does_not() {
    let cloud = cloud(&unit());
    let rim = &cloud.corners[1 + 2 * CLOUD_SEGMENTS..];
    assert!(rim.iter().all(|c| c.solid == 0.0));
    assert!(
        cloud.corners[..1 + 2 * CLOUD_SEGMENTS]
            .iter()
            .all(|c| c.solid == 1.0)
    );
    assert!(blob(&unit()).corners.iter().all(|c| c.solid == 1.0));
}
