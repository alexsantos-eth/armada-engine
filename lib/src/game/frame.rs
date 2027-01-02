use iso::camera::{CAMERA_FOLLOW_HALF_LIFE_MS, Camera, ScreenSize, follow_camera, visible_chunks};
use iso::grid::{WorldCoord, to_chunk_coord};
use iso::lighting::phase_at;
use iso::player::physics::{
    get_player_render_position, jump_player, set_player_jetpack, set_player_jump_held,
    set_player_run, step_player,
};
use iso::player::{PLAYER_JUMP_SPEED, PlayerMotionType};
use iso::projection::{GridPoint, ProjectionConfig};
use iso::services::{
    AudioService, Footing, InputService, NormalizedInput, SoundEvent, SoundLoop, UiEvent, UiService,
};
use macroquad::prelude::*;

use crate::combat::{OwnedLayout, PlaceLayout};
use crate::controls::{self, Action};
use crate::game::config::{
    BUMP_LOUD_SPEED, BUMP_MIN_VOLUME, CHUNK_CULL_MARGIN, LAND_SOUND_MIN_IMPACT,
    UNBOUNDED_CAMERA_LIMITS,
};
use crate::game::ground::ChunkGround;
use crate::game::scene::frame_projection;
use crate::game::state::Game;
use crate::save::{restore_discovered_from_archive, save_archive, sync_manager_to_archive};
use crate::services::MacroquadInput;
use iso_engine::camera::LookInput;
use iso_engine::input::screen_rect;
use iso_engine::presentation::DepthFrame;

/// Ticks to simulate this frame, saturating rather than wrapping at the top of `u32`.
fn frame_ticks(consumed: u64) -> u32 {
    u32::try_from(consumed).unwrap_or(u32::MAX)
}

/// The translation of `camera` a frame after `elapsed_ms`, chasing `target` with the follow half- life.
fn camera_after_follow(camera: Camera, target: GridPoint, elapsed_ms: f64) -> Camera {
    follow_camera(
        camera,
        target,
        elapsed_ms,
        UNBOUNDED_CAMERA_LIMITS,
        CAMERA_FOLLOW_HALF_LIFE_MS,
    )
}

/// The loop the motion state wants playing on `footing`, if any.
fn loop_for_motion(motion: PlayerMotionType, footing: Footing) -> Option<SoundLoop> {
    match motion {
        PlayerMotionType::Walking => Some(SoundLoop::Walk(footing)),
        PlayerMotionType::Running => Some(SoundLoop::Run(footing)),
        PlayerMotionType::Flying => Some(SoundLoop::Jetpack),
        _ => None,
    }
}

/// The one-shot the motion wants when the player enters it, if any.
fn shot_for_entering(motion: PlayerMotionType) -> Option<SoundEvent> {
    match motion {
        PlayerMotionType::Skidding => Some(SoundEvent::Skid),
        PlayerMotionType::Climbing => Some(SoundEvent::Climb),
        _ => None,
    }
}

/// What the player's feet are on: the surface of the column under them, bare earth where it is not known.
fn footing_under(game: &Game) -> Footing {
    let cell = iso::player::physics::get_player_column(GridPoint {
        x: game.player.x,
        y: game.player.y,
    });
    let footing = game
        .manager
        .column_at(cell.x, cell.y)
        .and_then(|column| Footing::of(column.surface))
        .unwrap_or(Footing::Dirt);
    let snowy = game
        .manager
        .biomes()
        .is_some_and(|world| world.biome(cell.x, cell.y).snowy);
    snowed_on(footing, snowy)
}

/// Snow muffles the grass, the paths and the stairs of a snowy biome; sand and bare earth keep their own sound.
fn snowed_on(footing: Footing, snowy: bool) -> Footing {
    match footing {
        Footing::Grass | Footing::Stone if snowy => Footing::Snow,
        other => other,
    }
}

/// Fires the skid and climb shots and keeps the loop bound to the player's motion state.
fn update_motion_audio(game: &mut Game) {
    let motion = game.player.motion;
    if game.last_motion != Some(motion) {
        game.last_motion = Some(motion);
        if let Some(shot) = shot_for_entering(motion) {
            game.audio.play(shot);
        }
    }
    let footing = footing_under(game);
    game.audio.play_loop(loop_for_motion(motion, footing));
}

/// Whether the save should fire now: only with unsaved changes, and only on quit.
fn should_save_on_quit(unsaved_changes: bool, quitting: bool) -> bool {
    unsaved_changes && quitting
}

/// What a frame spent editing hands to its view: the same measurements an ordinary frame takes.
struct EditedFrame {
    rp: iso::player::physics::PlayerRenderPosition,
    projection: ProjectionConfig,
    depth: DepthFrame,
    width: f32,
    height: f32,
    frame_ms: f64,
    /// When the frame's world work started, for the performance accounting.
    stream_start: f64,
    /// The shots a scripted frame asks for once this frame is on screen.
    shots: Vec<String>,
}

/// What the view half of the frame needs after the update half ran.
pub(crate) struct FrameView {
    pub(crate) rp: iso::player::physics::PlayerRenderPosition,
    pub(crate) projection: ProjectionConfig,
    /// Where this frame's depths sit on screen, for the depth of field.
    pub(crate) depth: DepthFrame,
    pub(crate) culled: Vec<iso::grid::ChunkCoord>,
    pub(crate) frame_ms: f64,
    /// When the simulation landed, for the frame's performance accounting.
    pub(crate) after_simulation: f64,
    /// Chunk lifecycle work this frame: generation, placement, roads, archive and unload.
    pub(crate) stream_ms: f64,
    /// Shadow bake work this frame: selection, rebake and atlas upload.
    pub(crate) bake_ms: f64,
    /// The shots a scripted frame asks for once this frame is on screen.
    pub(crate) shots: Vec<String>,
}

impl Game {
    /// Straps the jetpack on, or takes it off, on every route. Returns whether it is worn now.
    pub(crate) fn toggle_jetpack(&mut self) -> bool {
        self.jetpack = !self.jetpack;
        self.audio.play(if self.jetpack {
            SoundEvent::JetpackOn
        } else {
            SoundEvent::JetpackOff
        });
        self.jetpack
    }

    /// The characters' share of the fixed step.
    fn step_npcs(&mut self, ticks: u32) {
        if self.script.is_some() {
            for coord in self.manager.visible_chunks() {
                self.manager.ensure_entities(coord);
            }
        }
        let manager = &self.manager;
        let live: Vec<iso::grid::ChunkCoord> = manager
            .visible_chunks()
            .into_iter()
            .filter(|coord| manager.entities_chunk(*coord).is_some())
            .collect();
        let ground = ChunkGround { manager };
        let seed = self.world_seed;
        let in_village = |x: i32, y: i32| {
            manager
                .settlements()
                .is_some_and(|settlements| settlements.settlement_at(x, y).is_some())
        };
        self.npcs.sync(&live, |chunk| {
            iso::npc::spawn_npcs_in(seed, chunk, &ground, manager.catalog(), &in_village)
        });
        let player = iso::player::physics::get_player_column(GridPoint {
            x: self.player.x,
            y: self.player.y,
        });
        self.npcs.set_presser(Some(iso::npc::npc_presser(
            GridPoint {
                x: self.player.x,
                y: self.player.y,
            },
            self.player.elevation + self.player.height,
        )));
        self.npcs.set_threat(
            (self.player.motion == iso::player::PlayerMotionType::Running).then_some(player),
        );
        let before: Vec<(u64, u32)> = self
            .npcs
            .iter()
            .map(|npc| (npc.id, npc.footfalls))
            .collect();
        self.npcs.step(&ground, |cell| cell == player, ticks);
        let listener = GridPoint {
            x: self.player.x,
            y: self.player.y,
        };
        for (event, gain) in
            iso::services::soundscape::footfall_sounds(&before, self.npcs.iter(), listener)
        {
            self.audio.play_with_volume(event, gain);
        }
    }

    /// What the player is striking: the harvest's target while the player is in the gathering state.
    pub(crate) fn struck_target(&self) -> Option<iso::harvest::HarvestTarget> {
        (self.player.motion == iso::player::PlayerMotionType::Gathering)
            .then(|| self.harvest_status.target().cloned())
            .flatten()
    }

    /// The harvest's share of the fixed step: picks what is in reach from the chunks around the player.
    fn step_harvest(&mut self, held: bool, ticks: u32) {
        let at = GridPoint {
            x: self.player.x,
            y: self.player.y,
        };
        let centre = to_chunk_coord(iso::player::physics::get_player_column(at));
        let manager = &self.manager;
        let nearby = (-1..=1)
            .flat_map(|dx| {
                (-1..=1).map(move |dy| iso::grid::ChunkCoord {
                    cx: centre.cx + dx,
                    cy: centre.cy + dy,
                })
            })
            .filter_map(|coord| manager.entities_chunk(coord))
            .flatten();
        let feet = iso::harvest::Feet {
            at,
            elevation: self.player.elevation,
        };
        let target = iso::harvest::pick_harvest_target(feet, nearby, &self.items);
        let status = self.harvester.step(
            iso::harvest::HarvestInput {
                held,
                target: target.as_ref(),
                ticks,
            },
            &self.carried,
            &self.items,
        );
        let color = status
            .target()
            .and_then(|target| self.items.harvest_rule(&target.blueprint))
            .and_then(|rule| rule.yields.first())
            .and_then(|first| self.items.item(&first.item))
            .and_then(iso::items::ItemDef::color);
        let mut felled = None;
        if let iso::harvest::HarvestStatus::Done { target, yields } = &status {
            let neighbours = {
                let manager = &self.manager;
                let nearby = (-1..=1)
                    .flat_map(|dx| {
                        (-1..=1).map(move |dy| iso::grid::ChunkCoord {
                            cx: centre.cx + dx,
                            cy: centre.cy + dy,
                        })
                    })
                    .filter_map(|coord| manager.entities_chunk(coord))
                    .flatten();
                iso::harvest::area_targets(target, nearby, &self.carried, &self.items)
            };
            felled = self.fell(target, yields, GridPoint::default());
            for extra in neighbours {
                let yields =
                    iso::harvest::perk_yields(&extra.blueprint, &self.carried, &self.items);
                self.fell(&extra, &yields, GridPoint::default());
            }
        }
        let struck = held.then(|| status.target()).flatten();
        let blow = self
            .impacts
            .notice(self.harvester.strikes(), struck, felled.as_ref(), color);
        match blow {
            Some(crate::harvest::impact::Blow::Strike) => {
                self.audio.play(SoundEvent::HarvestHit);
            }
            Some(crate::harvest::impact::Blow::Felled) => {
                self.audio.play(SoundEvent::HarvestFell);
            }
            None => {}
        }
        self.gathering = held;
        self.harvest_status = status;
        self.pick_up_drops(ticks);
    }

    /// Takes `target` out of the world, its pieces driven by `push`; returns it when it was still there.
    pub(crate) fn fell(
        &mut self,
        target: &iso::harvest::HarvestTarget,
        yields: &[iso::items::HarvestYield],
        push: GridPoint,
    ) -> Option<iso::harvest::HarvestTarget> {
        let taken = self
            .manager
            .remove_entity_at(target.anchor.x, target.anchor.y)?;
        if taken.id() != target.id {
            self.manager.put_entity(taken);
            return None;
        }
        let seed = iso::terrain::derive_seed(self.world_seed, &target.id);
        let felled_at = iso::drops::Felled {
            id: &target.id,
            anchor: target.anchor,
            elevation: target.elevation,
            push,
        };
        let mut rest = Vec::new();
        if let Some(parts) = self.entity_parts.of_sprite(taken.texture_source()) {
            let mut plan = iso::drops::plan_pieces(parts, yields, &self.items, seed);
            if self
                .items
                .harvest_rule(&target.blueprint)
                .is_some_and(|rule| rule.built)
            {
                rest = plan.load(yields);
            }
            let manager = &self.manager;
            let ground = |x: i32, y: i32| crate::harvest::debris_view::floor_at(manager, x, y);
            self.drops
                .spawn_pieces(felled_at, parts, seed, &plan.picks, &ground);
            self.debris
                .spawn(parts, target.anchor, target.elevation, seed, &plan.parts());
            self.debris.drive(push);
        }
        if let Some(shadows) = self.shadows.as_mut() {
            shadows.erase(&self.manager, iso::harvest::shadow_area(target.anchor));
        }
        for left in &rest {
            let at = GridPoint {
                x: f64::from(target.anchor.x),
                y: f64::from(target.anchor.y),
            };
            let level = f64::from(target.elevation);
            self.leave_loot((&left.item, left.amount), at, level);
        }
        self.unsaved_changes = true;
        Some(target.clone())
    }

    /// Picks up the heaps the player stands on: what fits goes to the inventory with a note of it.
    fn pick_up_drops(&mut self, ticks: u32) {
        let feet = iso::harvest::Feet {
            at: GridPoint {
                x: self.player.x,
                y: self.player.y,
            },
            elevation: self.player.elevation,
        };
        self.forage(feet.at);
        let magnet = iso::harvest::magnet_factor(&self.carried, &self.items);
        let collected = self.drops.collect_magnetic(
            feet,
            &mut self.carried.inventory,
            &self.items,
            ticks,
            magnet,
        );
        if !collected.gained.is_empty() {
            let raised = self.combo.pick();
            let rarest = collected
                .gained
                .iter()
                .filter_map(|gain| self.items.item(&gain.item))
                .map(|def| def.rarity)
                .max()
                .unwrap_or(iso::items::ItemRarity::Common);
            self.audio.play_pitched(SoundEvent::ItemCollect, raised);
            self.arpeggio
                .queue(raised, rarest.chime_intervals(), crate::services::MAX_PITCH);
            self.pending_sparks = self.pending_sparks.max(Some(rarest));
            self.pending_gains.extend(collected.stacks);
            self.gain_note = Some((
                crate::harvest::hotbar::gain_text(&collected.gained, &self.items),
                crate::harvest::hotbar::GAIN_NOTE_MS,
            ));
            self.unsaved_changes = true;
        } else if collected.refused && self.clay_hud.shake_full() {
            self.audio.play(SoundEvent::InventoryFull);
        }
    }

    /// Lets loose items turn up around a player who explores; a scripted scene has them once raids are on.
    fn forage(&mut self, at: GridPoint) {
        if !self.streams || (self.script.is_some() && !self.combat.live) {
            return;
        }
        let manager = &self.manager;
        let spot_at = |x: i32, y: i32| {
            let column = manager.column_at(x, y)?;
            let cell = iso::grid::WorldCoord { x, y };
            let taken = manager
                .entities_chunk(to_chunk_coord(cell))?
                .iter()
                .any(|entity| iso::entities::get_entity_footprint_for(entity).contains(&cell));
            (!taken).then_some(iso::drops::Spot {
                surface: column.surface,
                elevation: f64::from(column.elevation),
            })
        };
        let content = (&self.items, &self.entity_parts);
        self.forage.step(at, &mut self.drops, content, &spot_at);
    }

    /// Writes the game to its save now.
    pub(crate) fn write_save(&mut self) {
        sync_manager_to_archive(&mut self.manager, &mut self.archive);
        save_archive(
            &self.archive,
            self.world_seed,
            crate::save::SavedSystems {
                carried: &self.carried,
                wallet: &self.wallet,
                drops: &self.drops,
                combat: (&self.combat.fight, &self.combat.catalog),
                guide: &self.guide.guide,
            },
        );
        self.unsaved_changes = false;
        self.last_save = get_time();
    }

    /// The settings of the controls, while they are open.
    fn tuning(&self) -> Option<controls::ControlsMenu> {
        self.mode_choice.and_then(|choice| choice.settings)
    }

    /// Input, ticks and streaming for one frame.
    pub(crate) fn update(&mut self, frame_ms: f64) -> Option<FrameView> {
        let typing = self.maker.as_ref().is_some_and(|session| session.typing());
        if controls::pressed(Action::Terrain) && !typing {
            self.show_terrain = !self.show_terrain;
        }
        let save_requested = self.persists && self.tuning().is_none() && controls::saves();
        if save_requested {
            self.write_save();
            self.audio.play(SoundEvent::Save);
        }

        let width = screen_width();
        let height = screen_height();

        let touching = self.touch.visible();
        if let Some(session) = self.maker.as_ref() {
            let mut blocks = session.touch_blocks(touching);
            blocks.extend(self.place_layout().iter().flat_map(PlaceLayout::blocks));
            self.touch
                .set_blocks(blocks.into_iter().map(screen_rect).collect());
        } else {
            let hud = crate::ui::HudLayout::new(
                width,
                height,
                self.carried.inventory.capacity(),
                touching,
            );
            let mut blocks = vec![hud.compass, hud.clock];
            blocks.extend(hud.backpack);
            blocks.extend(self.guide_close());
            blocks.extend(self.place_layout().iter().flat_map(PlaceLayout::blocks));
            blocks.extend(
                self.combat
                    .owned
                    .buttons
                    .iter()
                    .flat_map(OwnedLayout::blocks),
            );
            self.touch
                .set_blocks(blocks.into_iter().map(screen_rect).collect());
        }

        let (input, shots): (NormalizedInput, Vec<String>) = if self.script.is_some() {
            let (frame, shots) = crate::testbed::advance(self)?;
            let mut input_service = crate::testbed::ScriptInput { frame };
            (input_service.poll(), shots)
        } else {
            let mut input_service = MacroquadInput {
                touch: &mut self.touch,
                action_held: self.clay_hud.held,
            };
            (input_service.poll(), Vec::new())
        };
        let mut input = input;
        let (screen_w, screen_h) = (screen_width(), screen_height());
        let signed = self
            .mode_choice
            .as_mut()
            .and_then(|choice| choice.ask(|picker| picker.read(screen_w, screen_h)));
        if signed == Some(crate::ui::SignInChoice::Google) {
            self.mode_choice = None;
            self.write_save();
            crate::save::cloud_login();
        }
        let picked = self.mode_choice.as_mut().and_then(|choice| {
            choice.tune(|menu| menu.update(screen_w, screen_h));
            let set = choice.set(!touching);
            choice.advance(frame_ms, |picker| picker.read(screen_w, screen_h, set))
        });
        match picked {
            Some(crate::ui::Mode::Survival) => {
                self.mode_choice = None;
                self.intro = Some(crate::game::intro::Intro::new());
            }
            Some(crate::ui::Mode::Creative) => crate::gui::open_maker(),
            Some(crate::ui::Mode::Continue) => self.mode_choice = None,
            Some(crate::ui::Mode::Account) => {
                if crate::save::cloud_status() == crate::save::CloudStatus::Linked {
                    crate::save::cloud_logout();
                } else if let Some(choice) = self.mode_choice.as_mut() {
                    choice.open_sign_in();
                }
            }
            Some(crate::ui::Mode::Save) => {
                if let Some(choice) = self.mode_choice.as_mut() {
                    choice.open_sign_in();
                }
            }
            Some(crate::ui::Mode::Settings) | None => {}
        }
        if let Some(intro) = self.intro.as_mut() {
            intro.advance(frame_ms, opening_tapped());
            if intro.is_done() {
                self.intro = None;
            }
        }
        let covered = self.script.is_some()
            || self.menu_open()
            || self.maker.is_some()
            || self.intro.is_some()
            || self.mode_choice.is_some();
        let mut looking = if covered {
            LookInput::default()
        } else {
            self.pointer.read(self.touch.camera_gesture(), frame_ms)
        };
        let looks = looking.pan != (0.0, 0.0) || looking.zoom_factor != 1.0;
        looking.idle = !covered
            && !typing
            && input.walk == GridPoint { x: 0.0, y: 0.0 }
            && !input.jump_pressed
            && !input.jump_held
            && !input.gather_held
            && !input.jetpack_pressed
            && self.player.motion == iso::player::PlayerMotionType::Idle;
        self.look.step(looking, frame_ms, (width, height));
        if typing || self.editor_menu_open() {
            input = NormalizedInput::default();
        }
        self.update_level_menu(frame_ms);
        self.update_shop(&mut input);
        self.update_guide(frame_ms);
        self.update_coach(&input, looks, frame_ms);
        if self.menu_open() || self.intro.is_some() || self.mode_choice.is_some() {
            input = NormalizedInput::default();
        }
        if self.combat.placing.is_some() {
            input.gather_held = false;
            let paused = self.menu_open();
            self.follow_placing(&mut input.walk, if paused { 0.0 } else { frame_ms });
        }
        self.player.walk = input.walk;
        set_player_run(&mut self.player, input.run);
        if input.jetpack_pressed {
            self.toggle_jetpack();
        }
        set_player_jetpack(&mut self.player, self.jetpack);
        let sought = match &self.harvest_status {
            iso::harvest::HarvestStatus::Ready { target }
            | iso::harvest::HarvestStatus::Approaching { target }
            | iso::harvest::HarvestStatus::Working { target, .. }
                if self.streams
                    && input.gather_held
                    && self.player.vertical_speed.is_none()
                    && self.player.swim.is_none() =>
            {
                Some(target.clone())
            }
            _ => None,
        };
        if let Some(target) = sought.as_ref().filter(|target| !target.in_reach) {
            self.player.walk = iso::harvest::approach_walk(
                target,
                GridPoint {
                    x: self.player.x,
                    y: self.player.y,
                },
            );
        }
        self.combat
            .feeling
            .advance(&self.combat.fight.hero, frame_ms);
        self.player.walk = self.combat.fight.hero.stride(self.player.walk);
        let engaged = sought.as_ref().is_some_and(|target| target.in_reach);
        iso::player::physics::set_player_gathering(&mut self.player, engaged);

        if input.jump_pressed {
            jump_player(&mut self.player);
        }
        set_player_jump_held(&mut self.player, input.jump_held);

        if self.streams {
            let focus = to_chunk_coord(WorldCoord {
                x: self.player.x.floor() as i32,
                y: self.player.y.floor() as i32,
            });
            self.manager.set_single_focus(focus);
        }

        self.combo.advance(frame_ms);
        for note in self.arpeggio.advance(frame_ms) {
            self.audio.play_pitched(SoundEvent::ItemCollect, note);
        }
        let consumed = if input.jump_pressed {
            self.stepper.consume_frame_early(frame_ms)
        } else {
            self.stepper.consume_frame(frame_ms)
        };
        let ticks = frame_ticks(consumed);
        if ticks > 0 {
            if !self.guide.guide.freezes_time() {
                let _ = self.clock.advance(u64::from(ticks));
            }
            let jumps_before = self.player.feedback.jumps;
            let landings_before = self.player.feedback.landings;
            let bumps_before = self.player.feedback.bumps;
            let ground = ChunkGround {
                manager: &self.manager,
            };
            step_player(&mut self.player, &ground, ticks);
            if self.streams {
                self.step_npcs(ticks);
                self.step_harvest(input.gather_held, ticks);
            }
            if self.streams || self.combat.drill {
                self.step_combat(ticks);
            }
            if self.player.feedback.jumps > jumps_before {
                let air = self.player.feedback.air_jump;
                self.audio.play(if air {
                    SoundEvent::AirJump
                } else {
                    SoundEvent::Jump
                });
            }
            if self.player.feedback.bumps > bumps_before {
                let hit = self.player.feedback.bump_impact;
                self.audio.play_with_volume(
                    SoundEvent::Bump,
                    (hit / BUMP_LOUD_SPEED).clamp(BUMP_MIN_VOLUME, 1.0),
                );
            }
            if self.player.feedback.landings > landings_before {
                let impact = self.player.feedback.impact;
                if impact >= LAND_SOUND_MIN_IMPACT {
                    self.audio.play_with_volume(
                        SoundEvent::Land,
                        (impact / PLAYER_JUMP_SPEED).clamp(0.0, 1.0),
                    );
                }
            }
        }
        update_motion_audio(self);
        if let Some((_, left)) = self.gain_note.as_mut() {
            *left -= frame_ms;
        }
        if self
            .gain_note
            .as_ref()
            .is_some_and(|(_, left)| *left <= 0.0)
        {
            self.gain_note = None;
        }

        let rp = get_player_render_position(&self.player, self.stepper.interpolation_alpha());

        let middle = GridPoint { x: rp.x, y: rp.y };
        self.camera = camera_after_follow(self.camera, middle, frame_ms);
        let level = self
            .camera_focus
            .advance(&rp, self.player.motion.lifts_camera(), frame_ms);
        let intro_zoom = if self.mode_choice.is_some() {
            crate::game::intro::START_ZOOM
        } else {
            self.intro.map_or(1.0, |intro| intro.zoom_factor())
        };
        let metrics = self
            .tile_metrics
            .scaled(f64::from(self.look.zoom() * intro_zoom));
        let mut projection = frame_projection(self.camera, level, width, height, metrics);
        let (pan_x, pan_y) = self.look.offset((width, height));
        projection.origin_x += f64::from(pan_x);
        projection.origin_y += f64::from(pan_y);
        let feet = GridPoint {
            x: rp.x + 0.5,
            y: rp.y + 0.5,
        };
        let depth = DepthFrame::new(projection, level, height, feet);

        let stream_start = get_time();
        let placing = self.placing_shown();
        if let Some(mut session) = self.maker.take() {
            let night = self.hero_night();
            let outcome = session.update(
                crate::maker::MakerFrame {
                    manager: &mut self.manager,
                    look: &mut self.terrain_look,
                    projection,
                    settings: crate::maker::Settings {
                        phase: self.phase_override,
                        jetpack: self.jetpack,
                        terrain: self.show_terrain,
                        overlay: self.show_overlay,
                        finger_paints: false,
                    },
                    touch: self.touch.visible(),
                    placing,
                    raiding: self.combat.drill && self.combat.fight.raids.raging(),
                    night,
                },
                frame_ms,
            );
            self.maker = Some(session);
            for change in outcome.changes {
                match change {
                    crate::maker::Change::Phase(clicked) => self.phase_override = clicked,
                    crate::maker::Change::Jetpack => {
                        self.toggle_jetpack();
                    }
                    crate::maker::Change::Terrain => self.show_terrain = !self.show_terrain,
                    crate::maker::Change::Overlay => self.show_overlay = !self.show_overlay,
                }
            }
            match outcome.raid {
                Some(crate::maker::RaidCall::Call(muster)) => self.call_raid(&muster),
                Some(crate::maker::RaidCall::Stop) => self.stand_down(),
                None => {}
            }
            if outcome.start.is_some() {
                self.start_world = outcome.start;
            }
            if let Some(shadows) = self.shadows.as_mut() {
                for chunk in outcome.rebake {
                    shadows.forget(chunk);
                }
            }
            self.update_editor_placing(placing);
        }
        if !self.streams {
            if is_quit_requested() {
                return None;
            }
            return Some(self.editing_view(EditedFrame {
                rp,
                projection,
                depth,
                width,
                height,
                frame_ms,
                stream_start,
                shots,
            }));
        }
        let discovered = self.manager.tick();
        if !discovered.is_empty() {
            self.unsaved_changes = true;
            for id in restore_discovered_from_archive(&mut self.manager, &self.archive, &discovered)
            {
                self.ui.push(UiEvent::Message {
                    text: format!("partida guardada con una entidad desconocida: {id}"),
                });
            }
        }

        if let Some(stale) = self.manager.next_unload_candidate()
            && let Some(saved) = self.manager.unload_chunk(stale)
        {
            self.archive.put(saved);
            self.unsaved_changes = true;
        }

        let quitting = is_quit_requested();
        if self.persists && should_save_on_quit(self.unsaved_changes, quitting) {
            self.write_save();
        }
        if quitting {
            return None;
        }
        let stream_ms = (get_time() - stream_start) * 1000.0;

        let after_simulation = get_time();

        let viewport = ScreenSize {
            width: f64::from(width),
            height: f64::from(height),
        };
        let culled = visible_chunks(self.camera, viewport, projection, CHUNK_CULL_MARGIN);
        let fade_dt = (frame_ms / 1000.0) as f32;
        let target_phase = self
            .phase_override
            .unwrap_or_else(|| phase_at(self.clock.tick));
        let bake_start = get_time();
        if let Some(shadows) = self.shadows.as_mut() {
            shadows.set_phase(target_phase);
            shadows.update(&self.manager, &culled, fade_dt);
        }
        let bake_ms = (get_time() - bake_start) * 1000.0;
        self.lit = self.settled(&culled);
        self.shown.clone_from(&culled);

        Some(FrameView {
            rp,
            projection,
            depth,
            culled,
            frame_ms,
            after_simulation,
            stream_ms,
            bake_ms,
            shots,
        })
    }

    /// The view of a frame spent editing: the one chunk in hand, its light baked again when a stroke changed it.
    fn editing_view(&mut self, frame: EditedFrame) -> FrameView {
        let EditedFrame {
            rp,
            projection,
            depth,
            width,
            height,
            frame_ms,
            stream_start,
            shots,
        } = frame;
        let stream_ms = (get_time() - stream_start) * 1000.0;
        let after_simulation = get_time();
        let viewport = ScreenSize {
            width: f64::from(width),
            height: f64::from(height),
        };
        let culled = visible_chunks(self.camera, viewport, projection, CHUNK_CULL_MARGIN);
        let target_phase = self
            .phase_override
            .unwrap_or_else(|| phase_at(self.clock.tick));
        let bake_start = get_time();
        if let Some(shadows) = self.shadows.as_mut() {
            shadows.set_phase(target_phase);
            shadows.update(&self.manager, &culled, (frame_ms / 1000.0) as f32);
        }
        let bake_ms = (get_time() - bake_start) * 1000.0;
        self.lit = self.settled(&culled);
        self.shown.clone_from(&culled);
        FrameView {
            rp,
            projection,
            depth,
            culled,
            frame_ms,
            after_simulation,
            stream_ms,
            bake_ms,
            shots,
        }
    }

    /// Whether what is on screen is ready to be looked at: every chunk shown generated, and its shadows baked.
    fn settled(&self, culled: &[iso::grid::ChunkCoord]) -> bool {
        if !culled.iter().all(|coord| self.manager.is_visible(*coord)) {
            return false;
        }
        self.shadows
            .as_ref()
            .is_none_or(|shadows| shadows.settled(&self.manager, culled))
    }
}

/// Whether the player tapped, clicked or pressed a key this frame, to cut the opening shot short.
fn opening_tapped() -> bool {
    controls::any_pressed()
        || is_mouse_button_pressed(MouseButton::Left)
        || touches()
            .iter()
            .any(|touch| touch.phase == TouchPhase::Started)
}

#[cfg(test)]
#[path = "frame.test.rs"]
mod tests;
