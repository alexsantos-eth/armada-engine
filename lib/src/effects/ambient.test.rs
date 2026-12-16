//! Tests for the ambient particles: when they spawn, where they go and how they leave.

use super::*;
use iso::terrain::TerrainMaterial;

/// A flat, generated world over grass at elevation two.
fn env(phase: BakePhase, surface: TerrainMaterial) -> SpawnEnv<'static> {
    let height_at: &'static dyn Fn(i32, i32) -> Option<f64> =
        Box::leak(Box::new(|_x, _y| Some(2.0)));
    let surface_at: &'static dyn Fn(i32, i32) -> Option<TerrainMaterial> =
        Box::leak(Box::new(move |_x, _y| Some(surface)));
    let wind_at: &'static dyn Fn(i32, i32) -> f64 = Box::leak(Box::new(|_x, _y| 4.0));
    SpawnEnv {
        center_x: 8.0,
        center_y: 8.0,
        phase,
        time_ms: 0.0,
        height_at,
        surface_at,
        wind_at,
        snowy_at: &|_x, _y| false,
    }
}

/// Runs `seconds` of frames at 16 ms, returning the particle system afterwards.
fn run(particles: &mut AmbientParticles, seconds: f64, env: &SpawnEnv<'static>) {
    let frames = (seconds * 1000.0 / 16.0).ceil() as i32;
    for _ in 0..frames {
        particles.update(16.0, env);
    }
}

#[test]
fn a_new_swarm_is_empty() {
    let particles = AmbientParticles::new(7);
    assert_eq!(particles.live(), 0);
}

#[test]
fn pollen_spawns_in_day_and_stays_off_the_water() {
    let mut day = AmbientParticles::new(7);
    run(&mut day, 2.0, &env(BakePhase::Day, TerrainMaterial::Grass));
    assert!(day.live() > 0, "a bright day over grass grows motes");
    assert!(
        day.particles.iter().all(|p| p.kind == AmbientKind::Pollen),
        "and in the day they are pollen"
    );

    let mut on_water = AmbientParticles::new(7);
    run(
        &mut on_water,
        2.0,
        &env(BakePhase::Day, TerrainMaterial::Water),
    );
    assert_eq!(on_water.live(), 0, "no motes over open water");
}

#[test]
fn fireflies_belong_to_the_night_and_the_grass() {
    let mut night = AmbientParticles::new(7);
    run(
        &mut night,
        2.0,
        &env(BakePhase::Night, TerrainMaterial::Grass),
    );
    assert!(night.live() > 0, "a dark night over grass grows fireflies");
    assert!(
        night
            .particles
            .iter()
            .all(|p| p.kind == AmbientKind::Firefly),
        "and nothing else flies at night"
    );

    let mut day = AmbientParticles::new(7);
    run(&mut day, 2.0, &env(BakePhase::Day, TerrainMaterial::Grass));
    assert!(
        day.particles.iter().all(|p| p.kind != AmbientKind::Firefly),
        "no fireflies in the daylight"
    );

    let mut over_water = AmbientParticles::new(7);
    run(
        &mut over_water,
        2.0,
        &env(BakePhase::Night, TerrainMaterial::Water),
    );
    assert_eq!(over_water.live(), 0, "and none over the water");
}

#[test]
fn the_pool_never_grows_past_its_cap() {
    let mut particles = AmbientParticles::new(7);
    for index in 0..MAX_PARTICLES {
        particles.particles.push(Particle::pollen(
            8.0,
            8.0,
            2.0,
            (0.0, 0.0),
            0.5,
            index as f64,
            60_000.0,
        ));
    }
    run(
        &mut particles,
        2.0,
        &env(BakePhase::Day, TerrainMaterial::Grass),
    );
    assert_eq!(
        particles.live(),
        MAX_PARTICLES,
        "a full pool spawns nothing more"
    );
}

#[test]
fn a_long_day_keeps_a_good_share_of_the_pool_in_the_air() {
    let mut particles = AmbientParticles::new(7);
    run(
        &mut particles,
        60.0,
        &env(BakePhase::Day, TerrainMaterial::Grass),
    );
    assert!(
        particles.live() >= 60,
        "motes hang in the air all day: {}",
        particles.live()
    );
}

#[test]
fn a_particle_ends_without_lingering() {
    let mut particles = AmbientParticles::new(7);
    run(
        &mut particles,
        1.0,
        &env(BakePhase::Day, TerrainMaterial::Grass),
    );
    assert!(particles.live() > 0);
    let still = env(BakePhase::Night, TerrainMaterial::Water);
    run(&mut particles, 15.0, &still);
    assert_eq!(
        particles.live(),
        0,
        "everything faded once nothing more spawns"
    );
}

#[test]
fn fade_is_zero_at_both_ends_and_full_in_the_middle() {
    let life = 5000.0;
    assert_eq!(fade(0.0, life), 0.0);
    assert_eq!(fade(life, life), 0.0);
    assert_eq!(fade(life / 2.0, life), 1.0);
    assert!(fade(100.0, life) > 0.0 && fade(100.0, life) < 1.0);
    assert!(fade(life - 100.0, life) > 0.0 && fade(life - 100.0, life) < 1.0);
}

#[test]
fn the_firefly_pulse_stays_within_its_bounds() {
    for step in 0..200 {
        let age = f64::from(step) * 40.0;
        let pulse = firefly_pulse(age, 0.37);
        assert!((0.1..=1.0).contains(&pulse), "pulse {pulse} out of bounds");
    }
}

#[test]
fn the_wind_pushes_a_mote_along() {
    let mut particle = Particle::pollen(4.0, 4.0, 2.0, (0.3, 0.2), 0.5, 0.25, 9000.0);
    let before = particle.height;
    drift(&mut particle, 1000.0);
    assert!(particle.x > 4.0, "a mote travels downwind: {}", particle.x);
    assert!(particle.y > 4.0, "and across it: {}", particle.y);
    assert!(particle.height < before, "and it sinks as it drifts");
}

#[test]
fn the_same_seed_grows_the_same_swarm() {
    let grassy = env(BakePhase::Day, TerrainMaterial::Grass);
    let mut first = AmbientParticles::new(42);
    let mut second = AmbientParticles::new(42);
    run(&mut first, 3.0, &grassy);
    run(&mut second, 3.0, &grassy);
    assert_eq!(first.particles.len(), second.particles.len());
    for (a, b) in first.particles.iter().zip(&second.particles) {
        assert_eq!(a.x.to_bits(), b.x.to_bits());
        assert_eq!(a.y.to_bits(), b.y.to_bits());
        assert_eq!(a.height.to_bits(), b.height.to_bits());
    }
}

#[test]
fn collect_queues_one_voxel_per_particle() {
    let projection = ProjectionConfig {
        tile_width: 280.0,
        tile_height: 140.0,
        elevation_step: Some(160.0),
        origin_x: 640.0,
        origin_y: 300.0,
    };
    let mut particles = AmbientParticles::new(7);
    run(
        &mut particles,
        2.0,
        &env(BakePhase::Night, TerrainMaterial::Grass),
    );

    let (mut draws, mut emissive) = (Vec::new(), Vec::new());
    particles.collect(projection, (&mut draws, &mut emissive), 1.0);
    let fireflies = particles
        .particles
        .iter()
        .filter(|p| p.kind == AmbientKind::Firefly)
        .count();
    assert_eq!(
        draws.len(),
        particles.live() - fireflies,
        "one chunky voxel each but the fireflies"
    );
    for draw in &draws {
        assert!(
            matches!(draw.kind, crate::assets::sprites::DrawKind::Voxel { .. }),
            "ambient particles draw as voxels"
        );
    }
    assert_eq!(emissive.len(), fireflies * 2, "a halo and a pinpoint each");
    assert!(fireflies > 0);
    assert!(
        emissive
            .iter()
            .all(|draw| matches!(draw.kind, crate::assets::sprites::DrawKind::Glow { .. }))
    );
}

#[test]
fn snow_falls_only_over_snowy_biomes_in_any_phase() {
    for phase in [BakePhase::Day, BakePhase::Night] {
        let mut snowy = AmbientParticles::new(7);
        let snowing = SpawnEnv {
            snowy_at: &|_x, _y| true,
            ..env(phase, TerrainMaterial::Grass)
        };
        run(&mut snowy, 4.0, &snowing);
        assert!(
            snowy.particles.iter().any(|p| p.kind == AmbientKind::Snow),
            "snow falls in the {phase:?}"
        );

        let mut dry = AmbientParticles::new(7);
        run(&mut dry, 4.0, &env(phase, TerrainMaterial::Grass));
        assert!(dry.particles.iter().all(|p| p.kind != AmbientKind::Snow));
    }
}

#[test]
fn a_snowflake_sinks_and_dies_before_it_reaches_the_ground() {
    let mut flake = Particle::snow(0.0, 0.0, 2.0, (0.0, 0.0), 1.5, 0.0);
    let start = flake.height;
    flake.age_ms = 400.0;
    drift(&mut flake, 400.0);
    assert!(flake.height < start, "it falls");
    let landing = 2.0 + 0.1;
    let reaches = start - SNOW_FALL * flake.life_ms / 1000.0;
    assert!(reaches >= landing - 1e-9, "it is gone before it lands");
}

/// A particle of `kind` with fixed numbers, for the pure helpers.
fn mote(kind: AmbientKind) -> Particle {
    Particle {
        kind,
        x: 1.0,
        y: 1.0,
        height: 2.0,
        vx: 0.0,
        vy: 0.0,
        age_ms: 300.0,
        life_ms: 1000.0,
        phase: 0.25,
        size: 0.1,
    }
}

#[test]
fn offset_moves_every_corner_of_every_face_by_the_same_amount() {
    let faces = iso::player::VoxelFaces {
        top: [(0.0, 0.0); 4],
        left: [(1.0, 2.0); 4],
        right: [(-1.0, 3.0); 4],
    };
    let moved = offset(faces, 5.0, -2.0);
    assert_eq!(moved.top, [(5.0, -2.0); 4]);
    assert_eq!(moved.left, [(6.0, 0.0); 4]);
    assert_eq!(moved.right, [(4.0, 1.0); 4]);
}

#[test]
fn each_kind_has_its_own_colours_and_keeps_the_given_alpha() {
    let pollen = colours(&mote(AmbientKind::Pollen), 0.5);
    let firefly = colours(&mote(AmbientKind::Firefly), 0.5);
    let snow = colours(&mote(AmbientKind::Snow), 0.5);
    assert_ne!(pollen[0], firefly[0]);
    assert_ne!(firefly[0], snow[0]);
    for face in pollen.iter().chain(&firefly).chain(&snow) {
        assert!((face.a - 0.5).abs() < 1e-6);
    }
}

#[test]
fn pollen_and_snow_flutter_gently_and_the_default_swarm_is_empty() {
    assert!(bob(&mote(AmbientKind::Pollen)).abs() <= 0.06);
    assert!(bob(&mote(AmbientKind::Snow)).abs() <= 0.03);
    assert!(AmbientParticles::default().particles.is_empty());
}
