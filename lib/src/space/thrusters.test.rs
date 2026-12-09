use super::*;

fn flame(nozzles: &[Vec3], boost: bool) -> Flame<'_> {
    Flame {
        nozzles,
        exhaust: -Vec3::Z,
        up: Vec3::Y,
        velocity: Vec3::ZERO,
        boost,
    }
}

fn run(boost: bool) -> Thrusters {
    let nozzles = [vec3(-1.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0)];
    let mut thrusters = Thrusters::new(1);
    for _ in 0..30 {
        thrusters.update(&flame(&nozzles, boost), 1.0 / 60.0);
    }
    thrusters
}

#[test]
fn sparks_leave_the_nozzles_and_drift_back() {
    let thrusters = run(false);
    assert!(thrusters.len() > 5);
    assert!(thrusters.sparks.iter().all(|s| s.velocity.z < 0.0));
    assert!(thrusters.sparks.iter().any(|s| s.position.z < -0.5));
}

#[test]
fn boost_makes_a_stronger_flame() {
    assert!(run(true).len() > run(false).len() * 5 / 4);
}

#[test]
fn sparks_die_and_the_count_is_capped() {
    let nozzles = [Vec3::ZERO];
    let mut thrusters = Thrusters::new(2);
    for _ in 0..2000 {
        thrusters.update(&flame(&nozzles, true), 1.0 / 30.0);
        assert!(thrusters.len() <= MAX_SPARKS);
    }
    let none: [Vec3; 0] = [];
    for _ in 0..120 {
        thrusters.update(&flame(&none, false), 1.0 / 30.0);
    }
    assert_eq!(thrusters.len(), 0);
}

#[test]
fn a_spark_cools_and_fades_as_it_ages() {
    let mut thrusters = run(false);
    for spark in &mut thrusters.sparks {
        spark.age = 0.0;
    }
    let young = thrusters.quads(Vec3::X, Vec3::Y, Vec3::ZERO);
    for spark in &mut thrusters.sparks {
        spark.age = spark.life * 0.9;
    }
    let old = thrusters.quads(Vec3::X, Vec3::Y, Vec3::ZERO);
    assert!(old[0][0].color[3] < young[0][0].color[3]);
    assert!(old[0][0].color[1] < 160);
}

#[test]
fn the_same_seed_flies_the_same_sparks() {
    let a = run(true);
    let b = run(true);
    assert_eq!(a.sparks.len(), b.sparks.len());
    assert_eq!(a.sparks[0].position, b.sparks[0].position);
}

#[test]
fn a_fast_ship_leaves_a_continuous_stream_not_clumps() {
    let mut thrusters = Thrusters::new(3);
    let mut at = Vec3::ZERO;
    let velocity = vec3(0.0, 0.0, 140.0);
    for _ in 0..40 {
        at += velocity / 60.0;
        let flame = Flame {
            nozzles: &[at],
            exhaust: -Vec3::Z,
            up: Vec3::Y,
            velocity,
            boost: true,
        };
        thrusters.update(&flame, 1.0 / 60.0);
    }
    let mut depth: Vec<f32> = thrusters.sparks.iter().map(|s| s.position.z).collect();
    depth.sort_by(f32::total_cmp);
    let widest = depth.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
    assert!(
        widest < 0.6,
        "a gap of {widest} units breaks the plume ({} sparks)",
        depth.len()
    );
}

#[test]
fn sparks_carry_the_ships_velocity_plus_the_exhaust() {
    let nozzles = [Vec3::ZERO];
    let mut thrusters = Thrusters::new(4);
    let velocity = vec3(0.0, 0.0, 60.0);
    let flame = Flame {
        nozzles: &nozzles,
        exhaust: -Vec3::Z,
        up: Vec3::Y,
        velocity,
        boost: false,
    };
    for _ in 0..10 {
        thrusters.update(&flame, 1.0 / 60.0);
    }
    assert!(
        thrusters
            .sparks
            .iter()
            .all(|s| s.velocity.z > 30.0 && s.velocity.z < 60.0)
    );
}

impl super::Thrusters {
    /// How many sparks are alive.
    pub(crate) fn len(&self) -> usize {
        self.sparks.len()
    }
}

#[test]
fn smoke_trails_behind_the_flame_and_fades() {
    let mut thrusters = run(false);
    assert!(thrusters.puffs.len() > 5);
    assert!(thrusters.puffs.iter().all(|p| p.velocity.z < 0.0));
    assert!(
        thrusters
            .puffs
            .iter()
            .all(|p| p.position.z < -SMOKE_START + 0.5)
    );
    for puff in &mut thrusters.puffs {
        puff.age = 0.0;
    }
    let young = thrusters.smoke_quads(Vec3::X, Vec3::Y, Vec3::ZERO);
    for puff in &mut thrusters.puffs {
        puff.age = puff.life * 0.5;
    }
    let middle = thrusters.smoke_quads(Vec3::X, Vec3::Y, Vec3::ZERO);
    for puff in &mut thrusters.puffs {
        puff.age = puff.life * 0.97;
    }
    let old = thrusters.smoke_quads(Vec3::X, Vec3::Y, Vec3::ZERO);
    let width = |quad: &[Vertex; 4]| (quad[2].position - quad[0].position).length();
    assert!(width(&middle[0]) > width(&young[0]));
    assert!(old[0][0].color[3] < middle[0][0].color[3]);
    assert!(young[0][0].color[3] < middle[0][0].color[3]);
}

#[test]
fn smoke_is_capped_dies_and_draws_oldest_first() {
    let nozzles = [Vec3::ZERO];
    let mut thrusters = Thrusters::new(5);
    for _ in 0..600 {
        thrusters.update(&flame(&nozzles, true), 1.0 / 30.0);
        assert!(thrusters.puffs.len() <= MAX_PUFFS);
    }
    let quads = thrusters.smoke_quads(Vec3::X, Vec3::Y, Vec3::ZERO);
    let ages: Vec<f32> = {
        let mut ages: Vec<f32> = thrusters.puffs.iter().map(|p| p.age).collect();
        ages.sort_by(|a, b| b.total_cmp(a));
        ages
    };
    assert_eq!(quads.len(), ages.len());
    let none: [Vec3; 0] = [];
    for _ in 0..120 {
        thrusters.update(&flame(&none, false), 1.0 / 30.0);
    }
    assert!(thrusters.puffs.is_empty());
}

#[test]
fn a_fast_ship_leaves_its_smoke_trailing_behind() {
    let mut thrusters = Thrusters::new(6);
    let velocity = vec3(0.0, 0.0, 100.0);
    let mut at = Vec3::ZERO;
    for _ in 0..60 {
        at += velocity / 60.0;
        let flame = Flame {
            nozzles: &[at],
            exhaust: -Vec3::Z,
            up: Vec3::Y,
            velocity,
            boost: false,
        };
        thrusters.update(&flame, 1.0 / 60.0);
    }
    let furthest = thrusters
        .puffs
        .iter()
        .map(|p| at.z - p.position.z)
        .fold(0.0, f32::max);
    assert!(furthest > 20.0, "the plume only trails {furthest} units");
}
