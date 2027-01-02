use iso::inventory::Tools;
use std::path::{Path, PathBuf};

use iso::camera::CameraFocus;
use iso::grid::to_chunk_coord;
use iso::player::physics::{create_player, get_player_render_position};
use iso::projection::GridPoint;
use iso::services::NormalizedInput;
use iso::testbed::{
    Report, Scene, SceneEdit, SceneOwned, SceneRaid, ScriptFrame, apply_edit, entities_in,
    player_of, refusal_note,
};
use macroquad::prelude::*;

use crate::combat::{BuildPress, OwnedPress, PlacePress, Plan, Shelf};
use crate::game::Game;
use crate::game::ground::ChunkGround;
use crate::testbed::run::{ScriptRun, phase_name, shots_asked, summary};
use crate::testbed::scene_file::{REPORT_FILE, shot_path};

/// Opens the run `scene` describes: pins its light, frames its camera.
pub(crate) fn begin(game: &mut Game, scene: &Scene, out: PathBuf) {
    begin_with(game, scene, ScriptRun::new(scene, out));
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
    for carry in &scene.carry {
        let left = game
            .carried
            .inventory
            .add(&carry.item, carry.amount, &game.items);
        if left > 0 {
            run.note(format!("{} of {} did not fit", left, carry.item));
        }
    }
    for tool in &scene.tools {
        if !game.carried.belt.gain(tool, &game.items) {
            run.note(format!("unknown tool {tool}"));
        }
    }
    game.wallet = iso::economy::Wallet::with(scene.wallet);
    if scene.touch {
        game.touch = crate::touch::touch_controls(true);
    }
    println!(
        "scene: {} edit(s), {} step(s), shots to write: {}",
        scene.edits.len(),
        scene.steps.len(),
        shots_asked(scene).join(", ")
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
            let [x, y] = at;
            let level = game
                .manager
                .column_at(x, y)
                .map_or(0.0, |column| f64::from(column.elevation));
            let at = iso::projection::GridPoint {
                x: f64::from(x),
                y: f64::from(y),
            };
            game.combat.fight.leave_boon(kind, at, level);
        }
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
    for name in names {
        match shot_path(run.out(), name).map(|path| write_png(&path)) {
            Some(Ok(())) => run.wrote(name),
            Some(Err(reason)) => run.note(reason),
            None => run.note(format!("{name} is not a shot name")),
        }
    }
}

/// Writes what is on screen to `path`.
fn write_png(path: &Path) -> Result<(), String> {
    make_parent(path)?;
    get_screen_data().export_png(&path.to_string_lossy());
    println!("shot: {}", path.display());
    Ok(())
}

/// Writes the report of a finished run and says in one line what happened.
fn finish(game: &Game, run: &ScriptRun) {
    let phase = game
        .phase_override
        .unwrap_or_else(|| iso::lighting::phase_at(game.clock.tick));
    let mut report = run.report(
        Some(player_of(
            game.player.x,
            game.player.y,
            game.player.elevation,
        )),
        entities_in(&game.manager, &game.shown),
        phase,
    );
    report.sounds = game
        .audio
        .mixer
        .played()
        .iter()
        .map(|event| format!("{event:?}"))
        .collect();
    report.ambience = [
        iso::services::AmbientLoop::Wind,
        iso::services::AmbientLoop::Geyser,
        iso::services::AmbientLoop::Waves,
        iso::services::AmbientLoop::Flies,
    ]
    .into_iter()
    .map(|bed| (format!("{bed:?}"), game.audio.mixer.bed_level(bed)))
    .filter(|(_, level)| *level > 0.0)
    .collect();
    conclude(run, &report);
    println!("phase: {}", phase_name(phase));
}

/// Writes the report of a finished run and says in one line what happened.
pub(crate) fn conclude(run: &ScriptRun, report: &Report) {
    let path = run.out().join(REPORT_FILE);
    match serde_json::to_string_pretty(report) {
        Ok(json) => write_report(&path, &json),
        Err(err) => eprintln!("warning: could not write the report: {err}"),
    }
    println!("{}", summary(report));
}

/// Makes the folder `path` goes into, if it has one.
fn make_parent(path: &Path) -> Result<(), String> {
    match path.parent() {
        Some(directory) => std::fs::create_dir_all(directory)
            .map_err(|err| format!("could not make {}: {err}", directory.display())),
        None => Ok(()),
    }
}

/// Writes the report to `path`, folder included, or says why it could not.
fn save_report(path: &Path, json: &str) -> Result<(), String> {
    make_parent(path)?;
    std::fs::write(path, json.as_bytes())
        .map_err(|err| format!("could not write the report at {}: {err}", path.display()))
}

/// Writes the report, warning rather than failing when it cannot.
fn write_report(path: &Path, json: &str) {
    match save_report(path, json) {
        Ok(()) => println!("report: {}", path.display()),
        Err(reason) => eprintln!("warning: {reason}"),
    }
}

#[cfg(test)]
#[path = "drive.test.rs"]
mod tests;
