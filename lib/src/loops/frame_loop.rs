use iso::services::AudioService;
use iso_engine::lights::{Lamp, LampConfig, LightView};
use iso_engine::perf::FrameSample;
use iso_engine::presentation::{BlurFade, FrameLook, GradeTransition};
use macroquad::prelude::*;

use crate::assets::sprites::{draw_depth, draw_sorted};
use crate::combat::BuildPress;
use crate::controls::{self, Action};
use crate::game::Game;
use crate::gui::{Route, draw_hud, push_hud_update};
use crate::loops::clock::{FrameClock, frame_timestamp_seconds};
use crate::rendering::scene_material::SceneMaterial;

/// Whether the mouse or a finger is down on the HUD's action button.
fn action_pressed(layout: &crate::ui::HudLayout) -> bool {
    let (mx, my) = mouse_position();
    (is_mouse_button_down(MouseButton::Left) && layout.action_hit(mx, my))
        || touches().iter().any(|touch| {
            !matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled)
                && layout.action_hit(touch.position.x, touch.position.y)
        })
}

/// The row of the build list a number key picked this frame, if any.
fn build_key() -> Option<BuildPress> {
    (0..4)
        .find(|row| controls::pressed(Action::Pick(*row)))
        .map(|row| BuildPress::Row(usize::from(row)))
}

/// How long a scripted frame counts as, whatever the window measured: one fixed step.
const SCRIPTED_FRAME_MS: f64 = iso::simulation::STEP_MS;

/// The instants the loop takes through a frame, in macroquad's seconds.
struct FrameMarks {
    frame_start: f64,
    after_simulation: f64,
    after_collect: f64,
    after_draw: f64,
}

/// The frame's measurements for the perf log: each section's cost is the gap between two.
fn frame_sample(
    frame_ms: f64,
    marks: FrameMarks,
    stream_ms: f64,
    bake_ms: f64,
    sprites: usize,
    chunks: usize,
    chunks_alive: usize,
) -> FrameSample {
    FrameSample {
        frame_ms,
        simulation_ms: (marks.after_simulation - marks.frame_start) * 1000.0,
        scene_ms: (marks.after_collect - marks.after_simulation) * 1000.0,
        draw_ms: (marks.after_draw - marks.after_collect) * 1000.0,
        stream_ms,
        bake_ms,
        sprites,
        chunks,
        chunks_alive,
    }
}

/// Runs the game until the player quits or the editor asks to start a world.
pub(crate) async fn run(mut game: Game, route: Route) -> Option<crate::maker::WorldStart> {
    let scripted = game.script.is_some();
    let initial_phase = game
        .shadows
        .as_ref()
        .map(crate::lighting::shadow_view::ShadowScene::phase)
        .unwrap_or_else(|| iso::lighting::phase_at(game.clock.tick));
    let mut grade_transition = GradeTransition::with_seconds(
        crate::rendering::grade::grade_for(initial_phase),
        crate::game::config::PHASE_TRANSITION_SECONDS,
    );
    let mut clock = FrameClock::new();
    loop {
        let frame_start = get_time();
        let frame_ms = if scripted {
            SCRIPTED_FRAME_MS
        } else {
            clock.tick(
                frame_timestamp_seconds(),
                f64::from(get_frame_time()) * 1000.0,
            )
        };

        let view = game.update(frame_ms)?;
        if let Some(start) = game.start_world.take() {
            return Some(start);
        }
        let after_simulation = view.after_simulation;

        let phase = game
            .shadows
            .as_ref()
            .map(crate::lighting::shadow_view::ShadowScene::phase);
        let effective_phase = phase.unwrap_or_else(|| iso::lighting::phase_at(game.clock.tick));
        grade_transition.set_target(crate::rendering::grade::grade_for(effective_phase));
        let grade = grade_transition.advance((frame_ms / 1000.0) as f32);

        let width = screen_width();
        let height = screen_height();
        game.fire_response = LampConfig::DEFAULT.response(&grade);
        game.night_share = crate::rendering::grade::night_share(&grade);

        game.scene_target.resize(width, height);
        game.depth_target.resize(width, height);
        game.glow_target.resize(width, height);
        game.scene_target.begin();
        clear_background(Color::from_rgba(21, 29, 42, 255));
        let stats = game.collect_scene(&view);

        let lamps_of = |spots: &[crate::effects::fire::FireSpot], max: usize| {
            LampConfig {
                max,
                ..LampConfig::DEFAULT
            }
            .lamps(
                spots,
                game.wind_ms,
                view.projection,
                game.fire_response,
                (width, height),
            )
        };
        let mut lamps = lamps_of(&game.lit_fires, LampConfig::DEFAULT.max);
        lamps.extend(lamps_of(
            &game.fight_lamps(&view),
            crate::combat::fx::FIGHT_LAMPS,
        ));
        let panes = crate::effects::windows::pane_lights(
            &game.window_glows,
            view.projection,
            game.night_share,
        );
        let light_view = LightView {
            screen: (width, height),
            tile: (
                view.projection.tile_width as f32,
                view.projection.tile_height as f32,
            ),
        };
        if let Some(material) = game.material.as_ref() {
            let shaping = Lamp::dimmed(&lamps, game.night_share);
            game.fire_map.paint_aim(&shaping, &panes, light_view);
            material.set_light(
                (grade.sun, game.night_share),
                (grade.relief, grade.shade),
                (&game.fire_map, !shaping.is_empty() || !panes.is_empty()),
                (width, height),
            );
            material.set_time((game.wind_ms / 1000.0) as f32);
            material.set_wake(&game.wake.points());
            let projection = view.projection;
            let step = projection
                .elevation_step
                .unwrap_or(projection.tile_height / 2.0);
            material.set_water_plane(
                (
                    projection.origin_x as f32,
                    (projection.origin_y - f64::from(iso::terrain::WATER_LEVEL) * step) as f32,
                ),
                (
                    (projection.tile_width / 2.0) as f32,
                    (projection.tile_height / 2.0) as f32,
                ),
            );
        }

        game.fire_map
            .paint_glow(&lamps, &panes, light_view, game.fire_response);

        let after_collect = get_time();
        let scene_material = game.material.as_ref().map(SceneMaterial::material);
        draw_sorted(&mut game.atlas, scene_material, &mut game.draws);
        game.draw_clouds(frame_ms, &view.projection);
        game.draw_light_shafts(frame_ms, effective_phase, grade.sun, &view.projection);
        let marks_in_scene = game.menu_open() || game.menu_blur > 0.0 || game.mode_choice.is_some();
        if marks_in_scene && let Some(skin) = game.clay_skin.as_ref().filter(|_| game.streams) {
            crate::ui::draw_market_marks(skin, &game.market_marks, game.clay_hud.clock_ms);
        }
        let depth_drawn = game.depth_material.is_some() && game.grade.is_some();
        if let Some(depth) = game
            .depth_material
            .as_ref()
            .filter(|_| game.grade.is_some())
        {
            game.depth_target.begin(depth, &view.depth);
            draw_depth(&mut game.atlas, &game.draws, &view.depth);
            game.depth_target.end();
        }
        game.menu_blur = match game.intro.filter(|intro| intro.blur_share() > 0.0) {
            Some(intro) => BlurFade::DEFAULT.radius * intro.blur_share(),
            None => BlurFade::DEFAULT.step(
                game.menu_blur,
                game.menu_open() || game.mode_choice.is_some(),
                frame_ms,
            ),
        };
        let glow_on = depth_drawn && game.atlas.has_glow_material() && {
            let queue = &mut game.glow_queue;
            queue.clear();
            queue.extend(game.emissive.extract_if(.., |draw| {
                matches!(draw.kind, crate::assets::sprites::DrawKind::Glow { .. })
            }));
            !queue.is_empty()
        };
        if glow_on {
            game.atlas.aim_glow(&game.depth_target, &view.depth);
            game.glow_target.begin();
            draw_sorted(&mut game.atlas, None, &mut game.glow_queue);
            game.atlas.release_glow();
        }
        if let Some(material) = &game.grade {
            material.set_effect(
                crate::rendering::ailment_lens::AILS,
                Vec4::from_array(game.combat.feeling.lens()),
            );
        }
        let lit = !lamps.is_empty() || !panes.is_empty();
        game.scene_target.present(
            game.grade.as_ref(),
            &FrameLook {
                grade,
                night: game.night_share,
                depth: Some((&game.depth_target, &view.depth)),
                glow: glow_on.then_some(&game.glow_target),
                lamps: lit.then_some(&game.fire_map),
                blur: game.menu_blur,
            },
        );
        if !game.emissive.is_empty() {
            if !glow_on {
                crate::assets::sprites::hide_behind_scene(
                    &game.atlas,
                    &game.draws,
                    &mut game.emissive,
                );
            }
            draw_sorted(&mut game.atlas, None, &mut game.emissive);
        }
        if !marks_in_scene && let Some(skin) = game.clay_skin.as_ref().filter(|_| game.streams) {
            crate::ui::draw_market_marks(skin, &game.market_marks, game.clay_hud.clock_ms);
        }
        if game.intro.is_none() && game.mode_choice.is_none() {
            crate::ui::draw_scrim(game.menu_blur, BlurFade::DEFAULT.radius);
        }
        let picked = std::mem::take(&mut game.pending_gains);
        let mut stick_tool = None;
        let mut build_row = None;
        let mut placed = None;
        let mut owned = None;
        let mut guide_away = false;
        let hud_away = game.intro.is_some() || game.mode_choice.is_some();
        game.update_news(frame_ms);
        if let Some(skin) = game
            .clay_skin
            .as_ref()
            .filter(|_| game.streams && !hud_away)
        {
            let chest = game.player_chest(&view);
            let at = crate::harvest::hud_frame::screen_share(chest.x, chest.y, width, height);
            let progress_at = game.harvest_status.target().map(|_target| {
                let chest = game.player_chest(&view);
                (chest.x as f32, chest.y as f32)
            });
            let mut frame = crate::harvest::hud_frame::hud_frame(
                &game.carried,
                &game.items,
                &game.harvest_status,
                game.touch.visible(),
                progress_at,
                game.merchant.is_some() && !game.menu_open(),
            );
            if game.placing_shown() {
                frame.action = None;
            }
            let gains = crate::harvest::hud_frame::gains(&picked, &game.items, at);
            let layout = crate::ui::HudLayout::new(width, height, frame.slots.len(), frame.touch);
            let pack =
                crate::ui::PackLayout::new(width, height, frame.slots.len(), frame.tools.len());
            game.clay_hud.apply(&frame, &gains, (width, height));
            game.clay_hud.advance(frame_ms);
            game.clay_hud.held =
                frame.action.is_some() && !game.menu_open() && action_pressed(&layout);
            let menu_up =
                game.shop.is_some() || game.combat.choosing() || game.combat.owned.menu.is_some();
            game.clay_hud.lacks_compass = game.carried.toolbelt.count("compass") == 0;
            game.clay_hud.lacks_clock = game.carried.toolbelt.count("clock") == 0;
            game.clay_hud
                .keep_one_menu(menu_up, game.editor_menu_open());
            game.clay_hud.minimap_open &= !game.clay_hud.lacks_compass;
            game.clay_hud.clock_open &= !game.clay_hud.lacks_clock;
            if game.clay_hud.minimap_open {
                let column = iso::player::physics::get_player_column(iso::projection::GridPoint {
                    x: game.player.x,
                    y: game.player.y,
                });
                let centre = (column.x, column.y);
                if game.clay_hud.minimap.due(centre, frame_ms) {
                    let radius = crate::ui::MINIMAP_RADIUS;
                    let grid = iso::minimap::MapGrid::sample(
                        centre,
                        radius,
                        |x, y| game.manager.column_at(x, y),
                        |x, y| {
                            game.manager
                                .biomes()
                                .is_some_and(|biomes| biomes.biome(x, y).snowy)
                        },
                    );
                    let chunk = |at: i32| at.div_euclid(iso::grid::CHUNK_SIZE);
                    let merchants = (chunk(centre.0 - radius)..=chunk(centre.0 + radius))
                        .flat_map(|cx| {
                            (chunk(centre.1 - radius)..=chunk(centre.1 + radius))
                                .map(move |cy| iso::grid::ChunkCoord { cx, cy })
                        })
                        .filter_map(|coord| game.manager.entities_chunk(coord))
                        .flatten()
                        .filter_map(|entity| {
                            let kind = if entity.type_() == iso::entities::crash_site::CRASHED_SHIP
                            {
                                Some(iso::minimap::MarkKind::Ship)
                            } else {
                                game.economy.merchant_kind(entity.type_()).map(Into::into)
                            };
                            kind.map(|kind| ((entity.x(), entity.y()), kind))
                        })
                        .chain(game.combat.fight.structures().iter().filter_map(|built| {
                            iso::minimap::MarkKind::of_structure(built.kind)
                                .map(|kind| ((built.cell.x, built.cell.y), kind))
                        }));
                    let marks = iso::minimap::marks_around(centre, radius, merchants);
                    game.clay_hud
                        .minimap
                        .store(&grid, &skin.palette.map, centre, marks);
                }
            }
            if game.clay_hud.clock_open {
                game.clay_hud.dial.set(
                    iso::time::dial_at(game.clock.tick, effective_phase),
                    &skin.palette.phases,
                );
            }
            if !menu_up && !game.combat.took_press {
                let presses: Vec<Touch> = crate::game::shop::pointer_taps()
                    .into_iter()
                    .filter(|(x, y)| {
                        !game.editor_menu_open()
                            && !game
                                .maker
                                .as_ref()
                                .is_some_and(|session| session.covers(*x, *y))
                    })
                    .map(|(x, y)| Touch {
                        id: 0,
                        phase: TouchPhase::Started,
                        position: vec2(x, y),
                    })
                    .collect();
                let buttons = game.place_layout().filter(|_| game.maker.is_none());
                placed = buttons.and_then(|buttons| {
                    presses
                        .iter()
                        .find_map(|press| buttons.press_at(press.position.x, press.position.y))
                        .or_else(crate::combat::place_key)
                });
                let taps = presses
                    .iter()
                    .map(|press| (press.position.x, press.position.y));
                owned = game.owned_press(taps);
                guide_away = game.guide_close().is_some_and(|close| {
                    presses.iter().any(|press| close.contains(press.position))
                });
                let typing = game.maker.as_ref().is_some_and(|session| session.typing());
                let map_sound = if game.menu_open() {
                    None
                } else if controls::pressed(Action::Map) && !typing && !game.clay_hud.lacks_compass
                {
                    Some(game.clay_hud.toggle_minimap())
                } else {
                    game.clay_hud.update_minimap(&layout, &presses)
                };
                if let Some(sound) = map_sound {
                    game.audio.play(sound);
                }
                let clock_sound = if game.menu_open() {
                    None
                } else if controls::pressed(Action::Clock) && !typing && !game.clay_hud.lacks_clock
                {
                    Some(game.clay_hud.toggle_clock())
                } else {
                    game.clay_hud.update_clock(&layout, &presses)
                };
                if let Some(sound) = clock_sound {
                    game.audio.play(sound);
                }
                let sound = if controls::pressed(Action::Pack) && !typing {
                    Some(game.clay_hud.toggle_inventory())
                } else if controls::pressed(Action::Builds) && !typing && !game.menu_open() {
                    Some(game.clay_hud.open_builds())
                } else if controls::pressed(Action::Back) {
                    game.clay_hud.close_inventory()
                } else {
                    game.clay_hud.update_inventory(&layout, &pack, &presses)
                };
                if let Some(sound) = sound {
                    game.audio.play(sound);
                }
                if game.clay_hud.inventory_open
                    && game.clay_hud.pack_tab == crate::ui::PackTab::Build
                {
                    build_row = presses
                        .iter()
                        .find_map(|press| pack.build_press_at(press.position.x, press.position.y))
                        .or_else(build_key);
                }
            }
            game.clay_hud
                .keep_one_menu(menu_up, game.editor_menu_open());
            let pack_up = game.clay_hud.inventory_open;
            game.clay_hud.menu_up = (game.toasts.clears_hud() || game.menu_open()) && !pack_up;
            game.draw_combat_bars(skin);
            if let Some(chip) = game
                .guide_chip()
                .filter(|_| !game.hud_cleared() || game.guide_clicks())
            {
                crate::ui::draw_guide(skin, &chip);
            }
            crate::ui::draw_clay_hud(skin, &game.clay_hud, &frame, &layout);
            game.toasts.advance(frame_ms);
            game.draw_economy(skin);
            game.draw_combat(skin, &pack);
            crate::ui::draw_toasts(skin, &game.toasts);
            stick_tool = frame.action.as_ref().map(|action| action.tool.clone());
        } else if game.streams && !hud_away {
            let prompt = crate::harvest::hotbar::prompt(&game.harvest_status);
            crate::harvest::hotbar::draw_hotbar(
                &game.carried,
                &game.items,
                prompt.as_ref(),
                game.gain_note.as_ref().map(|(text, _)| text.as_str()),
            );
        }
        if build_row.is_some_and(|row| game.press_builds(row)) {
            game.clay_hud.inventory_open = false;
        }
        if guide_away {
            game.close_guide();
        }
        if let Some(press) = placed {
            game.press_placing(press);
        }
        if let Some(press) = owned {
            game.press_owned(press);
        }
        let after_draw = get_time();

        game.perf.push(frame_sample(
            frame_ms,
            FrameMarks {
                frame_start,
                after_simulation,
                after_collect,
                after_draw,
            },
            view.stream_ms,
            view.bake_ms,
            stats.sprites,
            stats.chunks_drawn,
            game.manager.discovered_count(),
        ));
        let typing = game.maker.as_ref().is_some_and(|session| session.typing());
        if route.toggles_overlay() && controls::pressed(Action::Overlay) {
            game.show_overlay = !game.show_overlay;
        }
        if controls::pressed(Action::PerfLog) && !typing {
            info!("{}", game.perf.summary());
        }

        if game.show_overlay {
            let elevation = game.player.elevation.floor() as i32;
            let chunks_alive = game.manager.discovered_count();
            push_hud_update(
                &mut game.ui,
                &game.player,
                &game.animation,
                elevation,
                chunks_alive,
            );
            let time_text = iso::time::clock_time(game.clock.tick).to_string();
            draw_hud(
                &mut game.ui,
                &game.perf,
                crate::gui::PerfCounts {
                    dust: game.dust.live(),
                    air: game.particles.live() + game.fire.live() + game.emitters.live(),
                },
                frame_ms,
                crate::gui::HudWorld {
                    clock: &time_text,
                    seed: game.world_seed,
                },
            );
        } else {
            game.ui.messages.clear();
        }

        if let Some(skin) = game.clay_skin.as_ref().filter(|_| !game.streams) {
            game.draw_place_buttons(skin);
        }
        if let Some(session) = game.maker.take() {
            session.draw(
                &game.manager,
                view.projection,
                game.clay_skin.as_ref(),
                &game.atlas,
            );
            game.maker = Some(session);
        }
        if let (Some(share), Some(skin)) = (game.held_share, game.clay_skin.as_ref()) {
            crate::ui::draw_hold(game.loading_backdrop.as_ref(), skin, share);
        }

        if let Some(intro) = game.intro {
            crate::ui::draw_fade(game.loading_backdrop.as_ref(), intro.veil());
        }

        if let Some(choice) = game.mode_choice {
            crate::ui::draw_fade(game.loading_backdrop.as_ref(), choice.veil());
            if let Some(skin) = game.clay_skin.as_ref() {
                match (&choice.settings, &choice.signin) {
                    (Some(menu), _) => crate::ui::draw_controls(skin, menu),
                    (None, Some(_)) => crate::ui::draw_sign_in(skin),
                    (None, None) => crate::ui::draw_modes(
                        skin,
                        choice.set(!game.touch.visible()),
                        crate::save::cloud_email().as_deref(),
                    ),
                }
            }
        }

        if let (Some(show), Some(skin)) = (game.glove(), game.clay_skin.as_ref()) {
            crate::ui::draw_glove(skin, &show);
        }
        if let (Some(show), Some(skin)) = (game.keys(), game.clay_skin.as_ref()) {
            crate::ui::draw_keys(skin, &show);
        }

        crate::testbed::write_shots(&mut game, &view.shots);

        if game.touch.visible() && !game.hud_cleared() && game.held_share.is_none() && !hud_away {
            match game.clay_skin.as_ref() {
                Some(skin) => crate::ui::draw_clay_stick(
                    skin,
                    &game.touch.view(width, height),
                    stick_tool.as_deref(),
                    game.clay_hud.clock_ms,
                ),
                None => game.touch.draw(),
            }
        }

        next_frame().await;
    }
}

#[cfg(test)]
#[path = "frame_loop.test.rs"]
mod tests;
