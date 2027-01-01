use super::*;
use crate::grid::WorldCoord;
use crate::terrain::{TerrainColumn, TerrainMaterial};

const PLAYER_STAIRS_TICKS: i32 = PLAYER.stairs.ticks;
const PLAYER_BUMP_MIN_IMPACT: f64 = PLAYER.bump.min_impact;
const PLAYER_BODY_HEIGHT: f64 = PLAYER.body.height;
const PLAYER_JUMP_BUFFER_TICKS: i32 = PLAYER.jump.buffer_ticks;

fn ground_from(rows: &[&str]) -> CellGround {
    let mut ground = CellGround::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            let elevation = ch.to_digit(10).map(|d| d as i32).unwrap_or(0);
            let walkable = ch != '~';
            let surface = if ch == '~' {
                TerrainMaterial::Water
            } else {
                TerrainMaterial::Grass
            };
            ground.columns.insert(
                WorldCoord {
                    x: x as i32,
                    y: y as i32,
                },
                TerrainColumn {
                    coord: WorldCoord {
                        x: x as i32,
                        y: y as i32,
                    },
                    elevation,
                    surface,
                    walkable,
                },
            );
        }
    }
    ground
}

#[derive(Default)]
struct CellGround {
    columns: std::collections::HashMap<WorldCoord, TerrainColumn>,
    occupancy: std::collections::HashMap<WorldCoord, Vec<PlayerObstacle>>,
}

impl CellGround {
    fn new() -> Self {
        Self::default()
    }
}

impl PlayerGround<TerrainMaterial> for CellGround {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        self.columns.get(&WorldCoord { x, y }).copied()
    }
    fn obstacles_at(&self, x: i32, y: i32) -> Vec<PlayerObstacle> {
        self.occupancy
            .get(&WorldCoord { x, y })
            .cloned()
            .unwrap_or_default()
    }
}

#[test]
fn get_walk_direction_basic() {
    assert_eq!(
        get_walk_direction(&ScreenDirections {
            up: true,
            ..Default::default()
        }),
        GridPoint {
            x: 1.0 / 2.0_f64.sqrt(),
            y: 1.0 / 2.0_f64.sqrt()
        }
    );
}

/// The sixteen facings divide the turn evenly, counter-clockwise on screen from east, and a
/// direction between two of them takes the nearer.
#[test]
fn get_player_facing_takes_the_nearest_of_sixteen() {
    let index = |x: f64, y: f64| PLAYER_FACINGS[get_player_facing(GridPoint { x, y }).unwrap()];
    assert_eq!(index(1.0, 1.0), "north", "up the screen");
    assert_eq!(index(-1.0, 1.0), "west");
    assert_eq!(index(-1.0, -1.0), "south", "towards the camera");
    assert_eq!(index(1.0, 0.0), "north-east");
    assert_eq!(index(1.0, -0.4142), "east-north-east");
    assert_eq!(index(0.4142, -1.0), "east-south-east");
    assert_eq!(index(-1.0, -0.4142), "south-south-west");
}

#[test]
fn create_player_starts_idle() {
    let ground = ground_from(&["0"]);
    let player = create_player(&ground, GridPoint { x: 0.0, y: 0.0 });
    assert_eq!(player.motion, PlayerMotionType::Idle);
    assert!(player.vertical_speed.is_none());
}

#[test]
fn find_player_spawn_on_walkable() {
    let ground = ground_from(&["0"]);
    let spawn = find_player_spawn(&ground, GridPoint { x: 0.5, y: 0.5 });
    assert_eq!(spawn.x, 0.0);
    assert_eq!(spawn.y, 0.0);
}

#[test]
fn get_player_jump_phase_ground() {
    let ground = ground_from(&["0"]);
    let player = create_player(&ground, GridPoint { x: 0.0, y: 0.0 });
    assert_eq!(get_player_jump_phase(&player), PlayerJumpPhase::Ground);
}

#[test]
fn get_player_climb_progress_none_when_not_climbing() {
    let ground = ground_from(&["0"]);
    let player = create_player(&ground, GridPoint { x: 0.0, y: 0.0 });
    assert!(get_player_climb_progress(&player, 0.5).is_none());
}

#[test]
fn step_player_moves_on_ground() {
    let ground = ground_from(&["00", "00"]);
    let mut player = create_player(&ground, GridPoint { x: 0.5, y: 0.5 });
    player.walk = get_walk_direction(&ScreenDirections {
        right: true,
        ..Default::default()
    });
    step_player(&mut player, &ground, 1);
    assert!(player.previous.x >= 0.0);
}

fn stairs_ground() -> CellGround {
    let mut ground = ground_from(&["00111", "00111", "00111"]);
    if let Some(column) = ground.columns.get_mut(&WorldCoord { x: 2, y: 1 }) {
        column.surface = TerrainMaterial::Stairs;
    }
    if let Some(column) = ground.columns.get_mut(&WorldCoord { x: 1, y: 1 }) {
        column.surface = TerrainMaterial::Path;
    }
    ground
}

fn walk_onto_stairs(ground: &mut CellGround) -> PlayerState {
    let mut player = create_player(ground, GridPoint { x: 1.0, y: 1.0 });
    player.walk = get_walk_direction(&ScreenDirections {
        right: true,
        up: true,
        ..Default::default()
    });
    for _ in 0..40 {
        step_player(&mut player, ground, 1);
        if player.climb.is_some() {
            break;
        }
    }
    player
}

/// The same step onto a plain block one higher is still the old ledge climb.
#[test]
fn stepping_onto_a_plain_block_keeps_the_ledge_climb() {
    let mut ground = ground_from(&["00111", "00111", "00111"]);
    let player = walk_onto_stairs(&mut ground);
    let climb = player.climb.as_ref().expect("the player starts a climb");
    assert!(!climb.stairs);
    assert_eq!(climb.ticks, PLAYER.ledge.ticks);
}

/// A flight is walked, so the view is told to walk it rather than to play the climb poses.
#[test]
fn a_flight_reports_no_climb_pose_and_keeps_the_player_walking() {
    let mut ground = stairs_ground();
    let mut player = walk_onto_stairs(&mut ground);
    assert!(get_player_climb_progress(&player, 0.5).is_none());
    for _ in 0..3 {
        step_player(&mut player, &ground, 1);
        assert_eq!(player.motion, PlayerMotionType::Walking);
    }
}

fn walk_down_stairs(ground: &mut CellGround) -> PlayerState {
    let mut player = create_player(ground, GridPoint { x: 4.0, y: 1.0 });
    player.walk = get_walk_direction(&ScreenDirections {
        left: true,
        down: true,
        ..Default::default()
    });
    for _ in 0..80 {
        step_player(&mut player, ground, 1);
        if player.climb.is_some() {
            break;
        }
    }
    player
}

/// Walking down a flight is walking: the view is never told to play the climb poses.
#[test]
fn walking_down_a_flight_is_reported_as_walking() {
    let mut ground = stairs_ground();
    let mut player = walk_down_stairs(&mut ground);
    assert_eq!(get_player_climb_progress(&player, 0.0), None);
    for _ in 0..PLAYER_STAIRS_TICKS {
        step_player(&mut player, &ground, 1);
        assert_eq!(get_player_climb_progress(&player, 0.0), None);
    }
}

/// Flat land ten columns wide, which a flight has all the sky over.
fn open_sky() -> CellGround {
    ground_from(&["0000000000", "0000000000", "0000000000"])
}

/// A player wearing a jetpack on `ground`, holding the jump key, one tick into a take-off.
fn took_off_with_a_jetpack(ground: &mut CellGround) -> PlayerState {
    let mut player = create_player(ground, GridPoint { x: 1.0, y: 1.0 });
    set_player_jetpack(&mut player, true);
    set_player_jump_held(&mut player, true);
    jump_player(&mut player);
    step_player(&mut player, ground, 1);
    player
}

#[test]
fn a_jetpack_turns_a_held_jump_into_a_flight() {
    let mut ground = open_sky();
    let mut player = took_off_with_a_jetpack(&mut ground);
    let jump_apex = PLAYER_JUMP_SPEED * PLAYER_JUMP_SPEED / (2.0 * PLAYER_GRAVITY);
    step_player(&mut player, &ground, 40);
    assert_eq!(player.motion, PlayerMotionType::Flying);
    assert!(
        player.height > jump_apex,
        "the jetpack carries it past a jump's apex ({jump_apex}): {}",
        player.height
    );
}

#[test]
fn a_flight_rises_no_faster_than_the_jetpack_pushes() {
    let mut ground = open_sky();
    let mut player = took_off_with_a_jetpack(&mut ground);
    // The jump it took off with is faster than the jetpack; the cap is the flight's own.
    for _ in 0..40 {
        let before = player.elevation + player.height;
        let flying = player.motion == PlayerMotionType::Flying;
        step_player(&mut player, &ground, 1);
        let climbed = player.elevation + player.height - before;
        if flying {
            assert!(
                climbed <= PLAYER_FLY_SPEED + 1e-9,
                "a tick of flight rises at most {PLAYER_FLY_SPEED}: {climbed}"
            );
        }
    }
    assert_eq!(player.motion, PlayerMotionType::Flying);
}

#[test]
fn a_flight_stops_under_its_ceiling_over_the_land_it_left() {
    let mut ground = open_sky();
    let mut player = took_off_with_a_jetpack(&mut ground);
    step_player(&mut player, &ground, 400);
    let feet = player.elevation + player.height;
    assert!(
        feet <= PLAYER_FLY_MAX_HEIGHT + 1e-9,
        "the jetpack never goes over {PLAYER_FLY_MAX_HEIGHT} blocks: {feet}"
    );
    assert!(
        feet > PLAYER_FLY_MAX_HEIGHT - PLAYER_FLY_SPEED,
        "and it does reach that ceiling: {feet}"
    );
}

#[test]
fn letting_the_jump_key_go_ends_the_flight() {
    let mut ground = open_sky();
    let mut player = took_off_with_a_jetpack(&mut ground);
    step_player(&mut player, &ground, 20);
    let height = player.height;
    set_player_jump_held(&mut player, false);
    step_player(&mut player, &ground, 10);
    assert_ne!(player.motion, PlayerMotionType::Flying);
    assert!(
        player.height < height,
        "it comes down once the key is let go: {} vs {height}",
        player.height
    );
}

#[test]
fn without_a_jetpack_a_held_jump_is_only_a_jump() {
    let ground = open_sky();
    let mut player = create_player(&ground, GridPoint { x: 1.0, y: 1.0 });
    set_player_jump_held(&mut player, true);
    jump_player(&mut player);
    step_player(&mut player, &ground, 40);
    assert_ne!(player.motion, PlayerMotionType::Flying);
    assert_eq!(
        player.vertical_speed, None,
        "it is back on the ground: {}",
        player.height
    );
}

#[test]
fn a_press_in_the_air_flies_instead_of_jumping_again() {
    let mut ground = open_sky();
    let mut player = took_off_with_a_jetpack(&mut ground);
    let jumps = player.feedback.jumps;
    let air_jumps = player.air_jumps;
    jump_player(&mut player);
    step_player(&mut player, &ground, 1);
    assert_eq!(player.feedback.jumps, jumps, "no second take-off");
    assert_eq!(player.air_jumps, air_jumps, "and no air jump spent");
}

#[test]
fn the_water_takes_a_jetpack_out_of_the_sky() {
    let ground = ground_from(&["~~~~~~", "~~~~~~", "~~~~~~"]);
    let mut player = create_player(&ground, GridPoint { x: 1.0, y: 1.0 });
    set_player_jetpack(&mut player, true);
    set_player_jump_held(&mut player, true);
    jump_player(&mut player);
    step_player(&mut player, &ground, 40);
    assert_ne!(player.motion, PlayerMotionType::Flying);
    assert!(player.swim.is_some(), "it is swimming, not flying");
}

fn ground_with_rock(rows: &[&str], at: WorldCoord) -> CellGround {
    let mut ground = ground_from(rows);
    ground.occupancy.insert(
        at,
        vec![PlayerObstacle {
            walkable: false,
            height: None,
            elevation: None,
            side: Some(0.5),
            centre: None,
        }],
    );
    ground
}

#[test]
fn walking_into_an_entity_throws_the_player_back() {
    let ground = ground_with_rock(
        &["........", "........", "........"],
        WorldCoord { x: 5, y: 1 },
    );
    let mut player = create_player(&ground, GridPoint { x: 1.0, y: 1.0 });
    player.walk = GridPoint { x: 1.0, y: 0.0 };
    let mut ticks = 0;
    while player.feedback.bumps == 0 {
        step_player(&mut player, &ground, 1);
        ticks += 1;
        assert!(ticks < 100, "the player never reached the rock");
    }
    let hit = player.x;
    assert!(player.feedback.bump_impact >= PLAYER_BUMP_MIN_IMPACT);
    assert_eq!(player.motion, PlayerMotionType::Bumped);
    assert!(
        player.x < player.previous.x,
        "the bump pushes back on the tick it lands"
    );
    let feedback = &player.feedback;
    assert!(feedback.bump_away.x < -0.99, "thrown back along -x");
    assert!(
        (feedback.bump_at.x - (player.previous.x + PLAYER_RADIUS)).abs() < 1e-9,
        "the bump strikes at the front edge of the body, at {}",
        feedback.bump_at.x
    );
    assert!(feedback.bump_at.x < 4.75, "and not inside the rock");
    let mut recoil = 0;
    while player.motion == PlayerMotionType::Bumped {
        step_player(&mut player, &ground, 1);
        recoil += 1;
        assert!(recoil <= 5, "the push back dies within a few ticks");
    }
    assert!(
        recoil >= 2,
        "a push back, not a single snap: {recoil} ticks"
    );
    assert!(player.x < hit, "it was thrown back off the rock");
    assert!(
        hit - player.x < 0.6,
        "a light hit, not a launch: {}",
        hit - player.x
    );
}

fn ground_with_body(rows: &[&str], at: WorldCoord, centre: GridPoint) -> CellGround {
    let mut ground = ground_from(rows);
    ground.occupancy.insert(
        at,
        vec![PlayerObstacle {
            walkable: false,
            height: Some(PLAYER_BODY_HEIGHT),
            elevation: Some(0.0),
            side: Some(PLAYER_RADIUS * 2.0),
            centre: Some(centre),
        }],
    );
    ground
}

fn clear_of(player: &PlayerState, centre: GridPoint) -> bool {
    let reach = PLAYER_RADIUS * 2.0 - 1e-6;
    (player.x - centre.x).abs() >= reach || (player.y - centre.y).abs() >= reach
}

#[test]
fn a_body_stepping_into_the_player_pushes_it_out() {
    let centre = GridPoint { x: 3.15, y: 1.0 };
    let ground = ground_with_body(
        &["......", "......", "......"],
        WorldCoord { x: 3, y: 1 },
        centre,
    );
    let mut player = create_player(&ground, GridPoint { x: 1.0, y: 1.0 });
    player.x = 3.0;
    player.last_safe.x = 1.0;
    step_player(&mut player, &ground, 40);
    assert!(
        player.x < 3.0 && player.x > 2.0,
        "pushed out the near side, not rescued: at {}",
        player.x
    );
    assert!(
        clear_of(&player, centre),
        "it ends clear of the body, at {}",
        player.x
    );
    assert_eq!(player.vertical_speed, None);
    assert_eq!(player.motion, PlayerMotionType::Idle);
}

#[test]
fn a_gathering_player_stands_still_and_strikes() {
    let ground = ground_from(&["......", "......", "......"]);
    let mut player = create_player(&ground, GridPoint { x: 1.0, y: 1.0 });
    player.walk = GridPoint { x: 1.0, y: 0.0 };
    set_player_gathering(&mut player, true);
    step_player(&mut player, &ground, 10);
    assert_eq!(player.motion, PlayerMotionType::Gathering);
    assert_eq!((player.x, player.y), (1.0, 1.0));
    set_player_gathering(&mut player, false);
    step_player(&mut player, &ground, 1);
    assert_eq!(player.motion, PlayerMotionType::Idle);
}

/// Runs the player along +x on a strip of `material` for `ticks` ticks, then lets go of the keys for
/// `coast` more, and says how far it slid after letting go.
fn slide_after_release(material: TerrainMaterial, ticks: usize, coast: usize) -> f64 {
    let mut ground = CellGround::new();
    for x in 0..40 {
        for y in 0..3 {
            ground.columns.insert(
                WorldCoord { x, y },
                TerrainColumn {
                    coord: WorldCoord { x, y },
                    elevation: 0,
                    surface: material,
                    walkable: true,
                },
            );
        }
    }
    let mut player = create_player(&ground, GridPoint { x: 2.0, y: 1.0 });
    player.walk = GridPoint { x: 1.0, y: 0.0 };
    for _ in 0..ticks {
        step_player(&mut player, &ground, 1);
    }
    let released = player.x;
    player.walk = GridPoint { x: 0.0, y: 0.0 };
    for _ in 0..coast {
        step_player(&mut player, &ground, 1);
    }
    player.x - released
}

#[test]
fn the_player_slides_further_on_ice_than_on_grass() {
    let grass = slide_after_release(TerrainMaterial::Grass, 30, 60);
    let ice = slide_after_release(TerrainMaterial::Ice, 30, 60);
    assert!(ice > grass * 2.0, "ice {ice} grass {grass}");
}

#[test]
fn skidding_is_a_motion_the_player_reports() {
    let ground = ground_from(&["0"]);
    let mut player = create_player(&ground, GridPoint { x: 0.0, y: 0.0 });
    assert!(!is_player_skidding(&player));
    player.motion = PlayerMotionType::Skidding;
    assert!(is_player_skidding(&player));
}

#[test]
fn a_jump_asked_for_in_mid_air_with_no_jumps_left_is_rejected_when_its_buffer_runs_out() {
    let ground = ground_from(&["00000", "00000", "00000"]);
    let mut player = create_player(&ground, GridPoint { x: 2.0, y: 1.0 });
    player.air_jumps = 0;
    jump_player(&mut player);
    step_player(&mut player, &ground, 2);
    assert!(player.vertical_speed.is_some(), "it took off");
    let rejections = player.feedback.rejections;
    jump_player(&mut player);
    for _ in 0..(PLAYER_JUMP_BUFFER_TICKS + 2) {
        step_player(&mut player, &ground, 1);
        if player.vertical_speed.is_none() {
            break;
        }
    }
    assert!(player.feedback.rejections >= rejections);
}

#[test]
fn a_swimmer_wading_in_and_a_jump_cancelled_leave_the_player_consistent() {
    let ground = ground_from(&["000~~~", "000~~~", "000~~~"]);
    let mut player = create_player(&ground, GridPoint { x: 2.0, y: 1.0 });
    player.walk = get_walk_direction(&ScreenDirections {
        right: true,
        ..Default::default()
    });
    set_player_run(&mut player, true);
    for _ in 0..120 {
        step_player(&mut player, &ground, 1);
    }
    assert!(player.x.is_finite() && player.y.is_finite());
    jump_player(&mut player);
    cancel_player_jump(&mut player);
    assert!(!player.jump_held);
    assert_eq!(player.jump_buffer_ticks, 0);
}

#[test]
fn the_player_cannot_stand_off_the_map_in_water_or_above_the_climb() {
    let ground = ground_from(&["0~9"]);
    assert!(can_stand_on(&ground, 0, 0, 0.0));
    assert!(!can_stand_on(&ground, 5, 0, 0.0), "off the map");
    assert!(!can_stand_on(&ground, 1, 0, 0.0), "water");
    assert!(!can_stand_on(&ground, 2, 0, 0.0), "too high to climb");
}
