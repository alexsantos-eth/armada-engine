use iso::inventory::Tools;

use iso::camera::CameraFocus;
use iso::combat::CombatEvent;
use iso::grid::to_chunk_coord;
use iso::player::physics::{create_player, get_player_render_position};
use iso::projection::GridPoint;
use iso::services::{AmbientLoop, NormalizedInput};
use iso::testbed::{
    Scene, SceneBlow, SceneEdit, SceneOwned, SceneRaid, ScriptFrame, apply_edit, entities_in,
    player_of, refusal_note,
};
use serde_json::{Map, Value};

use crate::combat::fx::{AMBER, over};
use crate::combat::{BuildPress, OwnedPress, PlacePress, Plan, Shelf};
use crate::game::Game;
use crate::game::ground::ChunkGround;
use crate::services::MacroquadAudio;
use crate::testbed::SceneFile;
use crate::testbed::run::{ScriptRun, phase_name};

/// Opens the run `file` describes: pins its light, frames its camera.
pub(crate) fn begin(game: &mut Game, file: &SceneFile) {
    begin_with(game, &file.scene, ScriptRun::new(file));
}

/// Opens the world part of `run`, which may already have taken its first steps in space.
pub(crate) fn begin_with(game: &mut Game, scene: &Scene, mut run: ScriptRun) {
    if let Some(phase) = scene.phase {
        game.phase_override = Some(phase.bake());
    }
    for edit in &scene.edits {
        take_edit(game, &mut run, edit);
    }
    if let Some(at) = scene.player {
        place_player(game, at);
    }
    for carry in &scene.extras.carry {
        let left = game
            .carried
            .inventory
            .add(&carry.item, carry.amount, &game.items);
        if left > 0 {
            run.note(format!("{} of {} did not fit", left, carry.item));
        }
    }
    for tool in &scene.extras.tools {
        if !game.carried.belt.gain(tool, &game.items) {
            run.note(format!("unknown tool {tool}"));
        }
    }
    game.wallet = iso::economy::Wallet::with(scene.extras.wallet);
    if scene.extras.touch {
        game.touch = crate::touch::touch_controls(true);
    }
    println!(
        "scene: {} edit(s), {} step(s), shots to write: {}",
        scene.edits.len(),
        scene.steps.len(),
        scene.shots().collect::<Vec<_>>().join(", ")
    );
    game.script = Some(run);
}

/// The frame the script asks for, carried out: the world changed, the player placed.
pub(crate) fn advance(game: &mut Game) -> Option<(NormalizedInput, Vec<String>)> {
    let mut run = game.script.take()?;
    let frame = run.frame(game.lit);
    carry_out(game, &mut run, &frame);
    if frame.done {
        finish(game, &run);
        return None;
    }
    let shots = frame.shots.clone();
    game.script = Some(run);
    Some((frame.input, shots))
}

/// Everything a frame changes before the world is stepped.
fn carry_out(game: &mut Game, run: &mut ScriptRun, frame: &ScriptFrame) {
    if let Some(phase) = frame.phase {
        game.phase_override = Some(phase);
    }
    for edit in &frame.edits {
        take_edit(game, run, edit);
    }
    if let Some(at) = frame.teleport {
        place_player(game, at);
    }
    game.scripted_trade.extend(frame.trade.iter().copied());
    for step in &frame.pack {
        match step {
            iso::testbed::ScenePack::Open => {
                game.clay_hud.inventory_open = true;
                game.clay_hud.pack_tab = crate::ui::PackTab::Items;
            }
            iso::testbed::ScenePack::Items => game.clay_hud.pack_tab = crate::ui::PackTab::Items,
            iso::testbed::ScenePack::Tools => game.clay_hud.pack_tab = crate::ui::PackTab::Tools,
            iso::testbed::ScenePack::Build => game.clay_hud.pack_tab = crate::ui::PackTab::Build,
            iso::testbed::ScenePack::Close => game.clay_hud.inventory_open = false,
        }
    }
    for step in &frame.raid {
        take_raid_step(game, run, step.clone());
    }
    for step in &frame.clock {
        game.clay_hud.clock_open = matches!(step, iso::testbed::SceneClock::Open);
    }
    for step in &frame.minimap {
        game.clay_hud.minimap_open = matches!(step, iso::testbed::SceneMinimap::Open);
    }
}

/// The cell `[x, y]` as a point, and the level of its ground.
fn ground_at(game: &Game, [x, y]: [i32; 2]) -> (iso::projection::GridPoint, f64) {
    let level = game
        .manager
        .column_at(x, y)
        .map_or(0.0, |column| f64::from(column.elevation));
    let at = iso::projection::GridPoint {
        x: f64::from(x),
        y: f64::from(y),
    };
    (at, level)
}

/// Shows on the cell `at` what `blow` looks like.
fn show_blow(game: &mut Game, blow: SceneBlow, at: [i32; 2]) {
    let (at, level) = ground_at(game, at);
    let way = iso::projection::GridPoint { x: 1.0, y: 0.0 };
    let (foot, chest) = (over(at, level), over(at, level + 0.3));
    let fx = &mut game.combat.fx;
    match blow {
        SceneBlow::Stone => fx.hit(chest, way, 0x7a4aa8, true),
        SceneBlow::Dart => fx.hit(chest, way, 0x7a4aa8, false),
        SceneBlow::Scorch => fx.scorch(chest, 0.9),
        SceneBlow::Storm => fx.lightning(foot, iso::combat::STORM_RADIUS),
        SceneBlow::Bolt => {
            let path = [
                chest,
                chest.moved(1.6, 0.6, 0.0),
                chest.moved(2.4, -0.8, 0.0),
            ];
            fx.bolt(&path, AMBER);
        }
        SceneBlow::Breath => fx.breath(over(at, level + 1.05), way, 2.4),
        SceneBlow::Pulse => fx.pulse(foot, 1.6),
        SceneBlow::Nova => fx.nova(foot, 2.2),
        SceneBlow::Hard => fx.hard(chest),
        SceneBlow::Burst => fx.burst(chest, 0x7a4aa8, 1.0),
    }
}

/// Shows on every raider what a blow that takes `damage` looks like.
fn wound_all(game: &mut Game, damage: f64, critical: bool) {
    let hurt: Vec<CombatEvent> = game
        .combat
        .fight
        .raiders()
        .iter()
        .map(|raider| CombatEvent::Damaged {
            id: raider.id,
            kind: raider.kind,
            at: raider.at,
            level: raider.level,
            damage,
            critical,
        })
        .collect();
    let hero = game.hero_at();
    for event in hurt {
        game.answer(event, hero);
    }
}

/// Carries out a step about the raids: the first one lets them come.
fn take_raid_step(game: &mut Game, run: &mut ScriptRun, step: SceneRaid) {
    game.combat.live |= game.maker.is_none();
    match step {
        SceneRaid::Start { wave } => {
            game.combat.fight.raids = iso::combat::Raids::before(wave);
            game.combat.fight.raids.hurry();
        }
        SceneRaid::Build { kind, at, level } => {
            let [x, y] = at;
            if !game.put_structure(kind, iso::grid::WorldCoord { x, y }, level) {
                run.note(format!("no room for a {} on {at:?}", kind.key()));
            }
        }
        SceneRaid::Upgrade { upgrade, ranks } => {
            let hero = &game.combat.fight.hero;
            let mut held = hero.ranks();
            held.retain(|(one, _)| *one != upgrade);
            held.push((upgrade, ranks));
            game.combat.fight.hero = iso::combat::Hero::restored(hero.level, hero.xp, &held);
        }
        SceneRaid::Boon { kind, at } => {
            let (at, level) = ground_at(game, at);
            game.combat.fight.leave_boon(kind, at, level);
        }
        SceneRaid::Blast { at, tenths } => {
            let (at, level) = ground_at(game, at);
            game.blow_up((at, level), (level, f64::from(tenths) / 10.0));
        }
        SceneRaid::Wound { damage, critical } => wound_all(game, f64::from(damage), critical),
        SceneRaid::Show { blow, at } => show_blow(game, blow, at),
        SceneRaid::Ail { kind, ticks } => {
            let ails = &mut game.combat.fight.hero.ails;
            ails.clear();
            ails.catch(kind, 1.0, ticks);
        }
        SceneRaid::Give(gift) => {
            let bag = &mut game.carried.inventory;
            let _ = bag.add(&gift.item, gift.amount, &game.items);
        }
        SceneRaid::Learn(worth) => {
            let _ = game.combat.fight.hero.learn(worth);
        }
        SceneRaid::Pick(index) => game.combat.scripted_choice = Some(index),
        SceneRaid::Row(index) => {
            let _ = game.press_builds(BuildPress::Row(index));
        }
        SceneRaid::More => {
            let _ = game.press_builds(BuildPress::More);
        }
        SceneRaid::Shelf(open) => {
            game.combat.shelf = Shelf {
                open: Some(open),
                page: 0,
            };
        }
        SceneRaid::Turn => game.press_placing(PlacePress::Turn),
        SceneRaid::Hold(held) => game.combat.scripted_hold = held,
        SceneRaid::Put { entry, look, at } => {
            let [x, y] = at;
            let mut plan = Plan::entry(&entry);
            for _ in 0..look {
                plan.turn(&game.building);
            }
            let _ = game.put_plan(&plan, iso::grid::WorldCoord { x, y });
        }
        SceneRaid::Place => game.press_placing(PlacePress::Build),
        SceneRaid::Cancel => game.press_placing(PlacePress::Cancel),
        SceneRaid::Owned(step) => game.press_owned(match step {
            SceneOwned::Open => OwnedPress::Open,
            SceneOwned::Raise => OwnedPress::Raise,
            SceneOwned::Raze => OwnedPress::Raze,
            SceneOwned::Close => OwnedPress::Close,
        }),
        SceneRaid::Guide(step) => {
            let guide = iso::guide::Guide {
                lessons: iso::guide::Lessons::all(),
                ..iso::guide::Guide::at(step)
            };
            game.guide = crate::guide::GuideView::new(guide);
        }
        SceneRaid::Lesson(lesson) => game.teach(lesson),
    }
}

/// What stands on a cell, by the blueprint it was built from.
fn standing_on(game: &Game, at: [i32; 2]) -> Option<String> {
    let [x, y] = at;
    let cell = iso::grid::WorldCoord { x, y };
    game.manager
        .entities_chunk(to_chunk_coord(cell))?
        .iter()
        .find(|entity| iso::entities::get_entity_footprint_for(entity).contains(&cell))
        .map(|entity| entity.type_().to_owned())
}

/// Applies one edit, and tells the report what it managed to change.
fn take_edit(game: &mut Game, run: &mut ScriptRun, edit: &SceneEdit) {
    let dressing = game.terrain_look.dressing_mut();
    match apply_edit(&mut game.manager, dressing, edit) {
        Ok(iso::maker::MakerStroke::Nothing) => {
            let at = edit.at();
            let column = game.manager.column_at(at[0], at[1]);
            run.note(refusal_note(at, column, standing_on(game, at).as_deref()));
        }
        Ok(_) => {
            let [x, y] = edit.at();
            if let Some(shadows) = game.shadows.as_mut() {
                shadows.forget(to_chunk_coord(iso::grid::WorldCoord { x, y }));
            }
        }
        Err(reason) => run.note(reason),
    }
}

/// Puts the player on the centre of a cell, with the camera already framing it.
fn place_player(game: &mut Game, at: [i32; 2]) {
    let [x, y] = at;
    let ground = ChunkGround {
        manager: &game.manager,
    };
    game.player = create_player(
        &ground,
        GridPoint {
            x: f64::from(x) + 0.5,
            y: f64::from(y) + 0.5,
        },
    );
    let placed = get_player_render_position(&game.player, 1.0);
    game.camera.x = placed.x;
    game.camera.y = placed.y;
    game.camera_focus = CameraFocus::new(&placed);
    game.drawn_at = (placed.x, placed.y);
}

/// Writes the shots this frame asked for, now that the frame is on screen.
pub(crate) fn write_shots(game: &mut Game, names: &[String]) {
    if names.is_empty() {
        return;
    }
    let Some(mut run) = game.script.take() else {
        return;
    };
    write_run_shots(&mut run, names);
    game.script = Some(run);
}

/// Writes the shots `names` of `run`, now that the frame is on screen.
pub(crate) fn write_run_shots(run: &mut ScriptRun, names: &[String]) {
    run.keep_shots(names);
}

/// Writes the report of a finished run and says in one line what happened.
fn finish(game: &Game, run: &ScriptRun) {
    let phase = phase_name(
        game.phase_override
            .unwrap_or_else(|| iso::lighting::phase_at(game.clock.tick)),
    );
    let player = player_of(game.player.x, game.player.y, game.player.elevation);
    let standing = entities_in(&game.manager, &game.shown);
    let mut report = run.report(Some(player), standing, phase);
    report.extras = heard(&game.audio);
    run.conclude(&report);
    println!("phase: {phase}");
}

/// What a run sounded like: the one-shot sounds in order, and the beds it ended with.
fn heard(audio: &MacroquadAudio) -> Map<String, Value> {
    let mixer = &audio.mixer;
    let played = mixer.played().iter().map(|one| format!("{one:?}"));
    let beds = [
        AmbientLoop::Wind,
        AmbientLoop::Geyser,
        AmbientLoop::Waves,
        AmbientLoop::Flies,
    ];
    let levels = beds.map(|bed| (format!("{bed:?}"), mixer.bed_level(bed)));
    let heard = levels.into_iter().filter(|(_, level)| *level > 0.0);
    Map::from_iter([
        ("sounds".to_owned(), played.collect()),
        (
            "ambience".to_owned(),
            heard
                .map(|(bed, level)| (bed, Value::from(level)))
                .collect(),
        ),
    ])
}

#[cfg(test)]
#[path = "drive.test.rs"]
mod tests;
