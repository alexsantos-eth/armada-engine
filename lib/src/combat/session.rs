use iso::inventory::Tools;
use std::collections::HashSet;

use iso::building::has_needs;
use iso::combat::{
    Ailment, BOMB_RADIUS, BUILD_TICKS, Blow, BoonKind, CombatEvent, Cost, HeroAt, RAISE_TICKS,
    RaiderKind, STORM_RADIUS, STRUCTURE_KINDS, ShotKind, StructureKind, price_of, stands_as,
    stood_blueprint, times_affordable,
};
use iso::entities::Entity;
use iso::grid::{WorldCoord, to_chunk_coord};
use iso::harvest::{felled_chips, strike_chips_of};
use iso::lighting::{BakePhase, phase_at};
use iso::player::PlayerMotionType;
use iso::player::physics::{create_player, find_player_spawn, get_player_render_position};
use iso::projection::GridPoint;
use iso::services::{AudioService, SoundEvent};
use iso_engine::particles::AirPoint;
use macroquad::prelude::{screen_height, screen_width};

use super::build::{
    BUILD_ICON, BuildFoot, BuildPress, BuildRow, RowTake, Shelf, build_row, entry_row, shelf_rows,
};
use super::front::Chip;
use super::fx::{AMBER, LEAF, TEAL, over};
use super::menu::{Card, LevelMenu, MenuKey, MenuLayout, card_of};
use super::numbers::Tone;
use super::plan::Plan;
use crate::controls::{self, Action};
use crate::game::Game;
use crate::game::config::raider_art;
use crate::game::ground::ChunkGround;
use crate::ui::{Toast, ToastIcon};

/// Columns from which nothing of the fight is heard.
const HEARING: f64 = 13.0;
/// The clay of the chips that fly off the ground, a wall and a boulder, `0xRRGGBB`.
const EARTH: u32 = 0x8a6a4a;
const TIMBER: u32 = 0xb07a45;
const ROCK: u32 = 0xa7a49b;
/// The clay of the player.
const FUR: u32 = 0xb5733f;
/// Blocks under the middle of a raider its feet are, where a boulder bursts.
const BURST_DROP: f64 = 0.25;
/// Columns wide the ruin of a structure blows up over.
const RUIN: f64 = 1.1;
/// Real milliseconds of a tick.
const TICK_MS: f64 = 1000.0 / iso::time::TICKS_PER_SECOND as f64;
/// Blocks above the feet a hit lands on a raider.
const CHEST: f64 = 0.3;
/// Blocks above the feet the head of a raider as big as the player is.
const HEAD: f64 = 0.95;
/// Blocks over the ground the breath of a flame tower leaves at, and columns from its middle.
const BREATH_HEIGHT: f64 = 1.05;
const BREATH_OUT: f64 = 0.35;
/// Columns to one side a raider's loot lands, and the turn between one and the next.
const LOOT_FAR: f64 = 0.55;
const LOOT_TURN: f64 = 2.4;
/// The most bursts of chips a frame throws.
const CHIPS_MAX: usize = 6;
/// The world ticks read to bring in the ground around a far beacon.
const WAKE_READS: usize = 20;
/// The icons of the notes of a raid and of a fall.
const RAID_ICON: &str = "bone";
const FALL_ICON: &str = "mushroom";

/// How loud what happens at `at` is to a player at `hero`, from 0 to 1.
fn loudness(at: GridPoint, hero: GridPoint) -> f64 {
    (1.0 - (at.x - hero.x).hypot(at.y - hero.y) / HEARING).clamp(0.0, 1.0)
}

/// The sound of a shot leaving.
const fn shot_sound(kind: ShotKind) -> SoundEvent {
    match kind {
        ShotKind::Stone => SoundEvent::Throw,
        ShotKind::Dart => SoundEvent::DartShot,
        ShotKind::Boulder => SoundEvent::BoulderShot,
    }
}

/// The middle of the ground of `cell`.
pub(super) fn point_of(cell: WorldCoord) -> GridPoint {
    GridPoint {
        x: f64::from(cell.x),
        y: f64::from(cell.y),
    }
}

/// The way from `from` to `to`, one long, or nowhere when they are the same point.
pub(super) fn way_to(from: GridPoint, to: GridPoint) -> GridPoint {
    iso::combat::direction(from, to).unwrap_or_default()
}

/// The way on the ground a figure drawn in `facing` looks, the opposite of `get_player_facing`.
pub(super) fn heading_of(facing: usize) -> GridPoint {
    let angle = facing as f64 * std::f64::consts::TAU / iso::player::PLAYER_FACINGS.len() as f64;
    let (across, up) = (angle.cos(), angle.sin());
    GridPoint {
        x: (up + across) / 2.0,
        y: (up - across) / 2.0,
    }
}

/// What the controls pressed on the upgrade menu this frame, if any.
pub(super) fn menu_key() -> Option<MenuKey> {
    [
        (Action::MoveUp, MenuKey::Up),
        (Action::MoveDown, MenuKey::Down),
        (Action::Confirm, MenuKey::Confirm),
        (Action::Jump, MenuKey::Confirm),
        (Action::Pick(0), MenuKey::Card(0)),
        (Action::Pick(1), MenuKey::Card(1)),
        (Action::Pick(2), MenuKey::Card(2)),
    ]
    .into_iter()
    .find(|(action, _)| controls::pressed(*action))
    .map(|(_, key)| key)
}

impl Game {
    /// Where the player's feet are, in columns.
    pub(crate) fn hero_point(&self) -> GridPoint {
        GridPoint {
            x: self.player.x,
            y: self.player.y,
        }
    }

    /// The player as the raid sees it.
    pub(crate) fn hero_at(&self) -> HeroAt {
        let phase = self
            .phase_override
            .unwrap_or_else(|| phase_at(self.clock.tick));
        HeroAt {
            at: self.hero_point(),
            level: self.player.elevation + self.player.height,
            night: matches!(phase, BakePhase::Dusk | BakePhase::Night),
            sky: iso::time::sky_at(self.clock.tick),
            busy: self.player.motion == PlayerMotionType::Gathering,
            wet: self.player.swim.is_some(),
        }
    }

    /// The fight's share of the fixed step; it waits while a menu is open or the game has not begun.
    pub(crate) fn step_combat(&mut self, ticks: u32) {
        let waits = self.menu_open()
            || self.maker.is_some()
            || self.intro.is_some()
            || self.mode_choice.is_some();
        if !self.combat.live || waits {
            return;
        }
        if self.guide.guide.holds_raids(ticks) {
            self.combat.fight.raids.hold();
        }
        self.forget_missing_structures();
        self.dress_fences(self.hero_point());
        for _ in 0..ticks {
            let hero = self.hero_at();
            let ground = ChunkGround {
                manager: &self.manager,
            };
            self.combat.fight.step(&self.combat.catalog, &ground, hero);
            for event in self.combat.fight.take_events() {
                self.answer(event, hero);
            }
            if self.combat.choosing() {
                break;
            }
        }
        let hero = self.hero_point();
        let aim = self.combat.fight.winds_up(hero);
        self.combat.toss.wind(aim.map(|to| way_to(hero, to)));
    }

    /// Drops the structures whose entity is no longer in a chunk that is loaded.
    fn forget_missing_structures(&mut self) {
        let (manager, catalog) = (&self.manager, &self.combat.catalog);
        self.combat.fight.retain_structures(|one| {
            manager
                .entities_chunk(to_chunk_coord(one.cell))
                .is_none_or(|entities| {
                    let blueprint = &one.stats(catalog).blueprint;
                    entities.iter().any(|entity| {
                        entity.x() == one.cell.x
                            && entity.y() == one.cell.y
                            && stands_as(one.kind, blueprint, entity.type_())
                    })
                })
        });
    }

    /// Plays `event` as loud as `gain`, once a frame however many times it happened.
    pub(super) fn hear(&mut self, event: SoundEvent, gain: f64) {
        if gain > 0.02 && self.combat.first_heard(event) {
            self.audio.play_with_volume(event, gain);
        }
    }

    /// Queues chips of clay flying off `at`.
    fn chip_off(&mut self, at: GridPoint, level: f64, colour: u32, felled: bool) {
        if self.combat.chips.len() < CHIPS_MAX {
            let shape = if felled {
                felled_chips(colour)
            } else {
                strike_chips_of(Some(colour))
            };
            self.combat.chips.push(Chip { at, level, shape });
        }
    }

    /// Where the head of a raider of `kind` with its feet on `at` is.
    fn head_of(&self, kind: RaiderKind, at: GridPoint, level: f64) -> AirPoint {
        over(at, level + HEAD * self.combat.catalog.raider(kind).size)
    }

    /// Puts what happened in the fight on screen, in the ears and in the wallet.
    pub(crate) fn answer(&mut self, event: CombatEvent, hero: HeroAt) {
        match event {
            CombatEvent::RaidNears { wave } => {
                let text = iso::i18n::tr_with("raid.nears", &[("wave", &wave.to_string())]);
                self.toasts
                    .push(Toast::new(ToastIcon::Item(RAID_ICON.to_owned()), text));
                self.hear(SoundEvent::RaidHorn, 0.45);
            }
            CombatEvent::RaidStarts { king, .. } => {
                self.hear(SoundEvent::RaidHorn, 1.0);
                if king {
                    let text = iso::i18n::tr("raid.king");
                    let icon = ToastIcon::Item(RAID_ICON.to_owned());
                    self.toasts.push(Toast::new(icon, text).warning());
                }
            }
            CombatEvent::RaidCleared { wave, coins } => {
                self.wallet.earn(u64::from(coins));
                let text = iso::i18n::tr_with("raid.cleared", &[("wave", &wave.to_string())]);
                let icon = ToastIcon::Item(RAID_ICON.to_owned());
                self.toasts
                    .push(Toast::new(icon, text).with_coins(u64::from(coins), true));
                self.hear(SoundEvent::RaidCleared, 1.0);
                self.unsaved_changes = true;
            }
            CombatEvent::Rose { at, level, .. } => {
                self.combat.fx.dust(over(at, level), 0.5);
                self.chip_off(at, level, EARTH, false);
            }
            CombatEvent::Threw {
                kind,
                at,
                height,
                to,
            } => {
                let way = way_to(at, to);
                let gain = if kind == ShotKind::Stone { 0.55 } else { 0.75 };
                if kind == ShotKind::Stone && at == hero.at {
                    self.combat.toss.throw(way);
                }
                self.combat.fx.muzzle(kind, over(at, height), way);
                self.hear(shot_sound(kind), loudness(at, hero.at) * gain);
            }
            CombatEvent::Hurt {
                kind,
                at,
                level,
                by,
            } => self.show_hit((at, level), raider_art(kind).clay, by, hero),
            CombatEvent::Fell {
                kind,
                at,
                level,
                coins,
            } => {
                let clay = raider_art(kind).clay;
                let chest = over(at, level + CHEST);
                self.combat.fx.hit(chest, way_to(hero.at, at), clay, true);
                self.hear(SoundEvent::RaiderFall, loudness(at, hero.at) * 0.8);
                if coins > 0 {
                    self.wallet.earn(u64::from(coins));
                    self.unsaved_changes = true;
                }
            }
            CombatEvent::Gone { kind, at, level } => {
                let size = self.combat.catalog.raider(kind).size;
                let middle = over(at, level + CHEST * size);
                self.combat.fx.burst(middle, raider_art(kind).clay, size);
                if kind == RaiderKind::King {
                    self.blow_up((at, level), (level, size));
                    self.hear(SoundEvent::BoulderBurst, loudness(at, hero.at));
                }
                self.hear(SoundEvent::RaiderBurst, loudness(at, hero.at) * 0.8);
            }
            CombatEvent::Burst { at, level, radius } => {
                let foot = level - BURST_DROP;
                self.blow_up((at, foot), (foot, radius));
                self.chip_off(at, level, ROCK, true);
                self.hear(SoundEvent::BoulderBurst, loudness(at, hero.at));
            }
            CombatEvent::WispLeapt { at, to } => {
                self.combat.toss.cast(way_to(at, to));
                self.hear(SoundEvent::WispLeap, loudness(at, hero.at) * 0.6);
            }
            CombatEvent::WispStruck { at, level, radius } => {
                self.combat.fx.scorch(over(at, level + CHEST), radius);
                self.hear(SoundEvent::WispStrike, loudness(at, hero.at) * 0.8);
            }
            CombatEvent::Nova { radius } => {
                self.combat.fx.nova(over(hero.at, hero.level), radius);
                self.combat.toss.cast(heading_of(self.animation.facing()));
                self.hear(SoundEvent::Nova, 0.8);
            }
            CombatEvent::Pulsed { cell, radius } => {
                let level = self.ground_of(cell, hero.level);
                self.combat.fx.pulse(over(point_of(cell), level), radius);
            }
            CombatEvent::Damaged {
                id,
                kind,
                at,
                level,
                damage,
                critical,
            } => {
                self.combat.jolts.hit(id, critical);
                if critical {
                    self.combat.fx.hard(over(at, level + CHEST));
                }
                let tone = if critical { Tone::Critical } else { Tone::Blow };
                let head = self.head_of(kind, at, level);
                self.combat.numbers.add(id, head, damage, tone);
            }
            CombatEvent::Bitten {
                id,
                kind,
                at,
                level,
                damage,
                ailment,
            } => {
                let head = self.head_of(kind, at, level);
                let tone = Tone::Bite(ailment);
                self.combat.numbers.add(id, head, damage, tone);
            }
            CombatEvent::Lightning { at, level } => {
                self.combat.fx.lightning(over(at, level), STORM_RADIUS);
                self.hear(SoundEvent::Bolt, loudness(at, hero.at));
            }
            CombatEvent::Breathed { cell, way, reach } => {
                let level = self.ground_of(cell, hero.level) + BREATH_HEIGHT;
                let mouth = GridPoint {
                    x: point_of(cell).x + way.x * BREATH_OUT,
                    y: point_of(cell).y + way.y * BREATH_OUT,
                };
                self.combat.fx.breath(over(mouth, level), way, reach);
                let gain = loudness(mouth, hero.at) * 0.8;
                self.hear(SoundEvent::FlameBreath, gain);
            }
            CombatEvent::Discharged { path } => {
                let gain = path.first().map_or(0.0, |(at, _)| loudness(*at, hero.at));
                let points: Vec<_> = path
                    .into_iter()
                    .map(|(at, height)| over(at, height))
                    .collect();
                self.combat.fx.bolt(&points, AMBER);
                self.hear(SoundEvent::Bolt, gain * 0.8);
            }
            CombatEvent::Loot {
                item,
                amount,
                at,
                level,
            } => self.leave_loot((&item, amount), at, level),
            CombatEvent::BoonTaken { kind } => self.take_boon(kind, hero),
            CombatEvent::Blasted { cell, radius } => {
                let level = self.ground_of(cell, hero.level);
                let at = point_of(cell);
                self.blow_up((at, level), (level, radius));
                self.chip_off(at, level, EARTH, true);
                self.hear(SoundEvent::BoulderBurst, loudness(at, hero.at));
            }
            CombatEvent::HelperMoved { at, level } => {
                self.combat.fx.dust(over(at, level), 0.4);
                self.hear(SoundEvent::Land, loudness(at, hero.at) * 0.4);
            }
            CombatEvent::Cured { from, to } => {
                self.combat.fx.glint(over(from, hero.level + CHEST));
                self.combat.fx.boon(over(to, hero.level + CHEST), LEAF);
                self.hear(SoundEvent::Boon, 0.6);
            }
            CombatEvent::Mended { cell } => {
                let level = self.ground_of(cell, hero.level);
                self.chip_off(point_of(cell), level + CHEST, TIMBER, false);
                self.hear(
                    SoundEvent::HarvestHit,
                    loudness(point_of(cell), hero.at) * 0.35,
                );
            }
            CombatEvent::Built { cell } => {
                let level = self.ground_of(cell, hero.level);
                self.combat.fx.dust(over(point_of(cell), level), 1.0);
                let gain = loudness(point_of(cell), hero.at).max(0.2);
                self.hear(SoundEvent::TowerReady, gain);
            }
            CombatEvent::HeroHurt { .. } => {
                let chest = over(hero.at, hero.level + CHEST);
                self.combat.fx.hit(chest, GridPoint::default(), FUR, false);
                self.hear(SoundEvent::PlayerHurt, 1.0);
            }
            CombatEvent::HeroAiled { ailment } => {
                self.show_ailment(ailment, (hero.at, hero.level));
                self.hear(SoundEvent::PlayerHurt, 0.7);
            }
            CombatEvent::Ailed { ailment, at, level } => {
                self.show_ailment(ailment, (at, level));
            }
            CombatEvent::HeroFell { wake } => {
                let chest = over(hero.at, hero.level + CHEST);
                self.combat.fx.burst(chest, FUR, 1.6);
                self.wake_at(wake);
            }
            CombatEvent::StructureHurt { cell } => {
                let level = self.ground_of(cell, hero.level);
                self.chip_off(point_of(cell), level + CHEST, TIMBER, false);
                self.hear(
                    SoundEvent::HarvestHit,
                    loudness(point_of(cell), hero.at) * 0.6,
                );
            }
            CombatEvent::StructureFell { cell, kind, level } => {
                self.fall_structure(cell, (kind, level), hero);
            }
            CombatEvent::Sparks { .. } => {
                self.combat.show_xp();
                self.combat.fx.glint(over(hero.at, hero.level + CHEST));
                self.unsaved_changes = true;
                if self.combat.first_heard(SoundEvent::SparkCollect) {
                    let raised = self.combo.pick();
                    self.audio.play_pitched(SoundEvent::SparkCollect, raised);
                }
            }
            CombatEvent::LevelUp { .. } => self.hear(SoundEvent::LevelUp, 1.0),
        }
    }

    /// Leaves on the ground what a fallen raider carried or a structure gave back, tossed a little to one side.
    pub(crate) fn leave_loot(&mut self, (item, amount): (&str, u32), at: GridPoint, level: f64) {
        let Some(piece) = self.entity_parts.look(item).cloned() else {
            return;
        };
        let angle = self.drops.list().len() as f64 * LOOT_TURN;
        let near = GridPoint {
            x: at.x + angle.cos() * LOOT_FAR,
            y: at.y + angle.sin() * LOOT_FAR,
        };
        let column = iso::player::physics::get_player_column(near);
        let dry = crate::harvest::debris_view::floor_at(&self.manager, column.x, column.y)
            .is_some_and(|floor| !floor.water && (floor.top - level).abs() < 0.5);
        self.drops.leave(iso::drops::Left {
            item,
            amount,
            at: if dry { near } else { at },
            from: at,
            elevation: level,
            loose: false,
            piece,
        });
        self.unsaved_changes = true;
    }

    /// Shows and sounds a boon the player touched.
    fn take_boon(&mut self, kind: BoonKind, hero: HeroAt) {
        let chest = over(hero.at, hero.level + CHEST);
        match kind {
            BoonKind::Fruit => self.combat.fx.boon(chest, LEAF),
            BoonKind::Magnet => self.combat.fx.boon(chest, TEAL),
            BoonKind::Bomb => {
                self.blow_up(
                    (hero.at, hero.level),
                    (hero.level + CHEST, BOMB_RADIUS * 0.5),
                );
                self.combat.fx.nova(over(hero.at, hero.level), BOMB_RADIUS);
                self.hear(SoundEvent::BoulderBurst, 1.0);
            }
        }
        self.hear(SoundEvent::Boon, 0.9);
    }

    /// Shows `ailment` taking hold of who stands at `(at, level)`; fire only shows its bead.
    fn show_ailment(&mut self, ailment: Ailment, (at, level): (GridPoint, f64)) {
        let clay = match ailment {
            Ailment::Burn => return,
            Ailment::Venom => LEAF.1,
            Ailment::Daze => AMBER.0,
        };
        let head = over(at, level + CHEST * 2.0);
        self.combat.fx.hit(head, GridPoint::default(), clay, false);
    }

    /// Shows a hit on a raider at `(at, level)` made of `clay`, each blow in its own way.
    fn show_hit(&mut self, (at, level): (GridPoint, f64), clay: u32, by: Blow, hero: HeroAt) {
        let chest = over(at, level + CHEST);
        match by {
            Blow::Stone => self.combat.fx.hit(chest, way_to(hero.at, at), clay, true),
            Blow::Fireball => self.combat.fx.hit(chest, way_to(hero.at, at), clay, true),
            Blow::Dart | Blow::Nova => {
                self.combat.fx.hit(chest, GridPoint::default(), clay, false);
            }
            Blow::Thorns => self.combat.fx.hit(chest, way_to(hero.at, at), clay, false),
            Blow::Boulder
            | Blow::Resin
            | Blow::Wisp
            | Blow::Fire
            | Blow::Flame
            | Blow::Bolt
            | Blow::Blast
            | Blow::Bomb => {}
        }
        if by != Blow::Resin {
            self.hear(SoundEvent::RaiderHit, loudness(at, hero.at) * 0.7);
        }
    }

    /// The level of the ground of `cell`, or `other` where nothing is loaded.
    fn ground_of(&self, cell: WorldCoord, other: f64) -> f64 {
        self.manager
            .column_at(cell.x, cell.y)
            .map_or(other, |column| f64::from(column.elevation))
    }

    /// The pieces the structure `kind` is made of at `level` as it stands on `cell`, if the content has them.
    fn pieces_of(
        &self,
        (kind, level): (StructureKind, u8),
        cell: WorldCoord,
    ) -> Option<&iso::debris::EntityParts> {
        let base = &self.combat.catalog.level(kind, level)?.blueprint;
        let stand = self.combat.fight.stand_on(cell);
        let sprite = &self
            .blueprint(&stood_blueprint(kind, base, stand))?
            .asset
            .sprite;
        self.entity_parts.of_sprite(sprite)
    }

    /// Blows a fallen structure apart, takes it out of the world and says so.
    fn fall_structure(
        &mut self,
        cell: WorldCoord,
        (kind, tier): (StructureKind, u8),
        hero: HeroAt,
    ) {
        let level = self.ground_of(cell, hero.level);
        let _ = self.manager.remove_entity_at(cell.x, cell.y);
        if let Some(shadows) = self.shadows.as_mut() {
            shadows.erase(&self.manager, iso::harvest::shadow_area(cell));
        }
        let at = point_of(cell);
        if let Some(parts) = self.pieces_of((kind, tier), cell).cloned() {
            let seed = self.clock.tick ^ u64::from(cell.x.unsigned_abs());
            self.debris.spawn(&parts, cell, level as i32, seed, &[]);
        }
        self.blow_up((at, level), (level + CHEST, RUIN));
        self.combat.fx.dust(over(at, level), 1.4);
        self.hear(SoundEvent::TowerFall, loudness(at, hero.at).max(0.3));
        let text = if kind == StructureKind::Ship {
            self.leave_wreck(cell, level as i32);
            iso::i18n::tr("ship.wrecked")
        } else {
            let name = iso::i18n::tr(&format!("structure.{}.name", kind.key()));
            iso::i18n::tr_with("build.lost", &[("name", &name)])
        };
        let icon = ToastIcon::Item(BUILD_ICON.to_owned());
        self.toasts.push(Toast::new(icon, text).warning());
        self.unsaved_changes = true;
    }

    /// The player went down: it wakes beside its beacon, or where it fell without one.
    fn wake_at(&mut self, beacon: Option<WorldCoord>) {
        self.hear(SoundEvent::PlayerFall, 1.0);
        let icon = ToastIcon::Item(FALL_ICON.to_owned());
        let text = iso::i18n::tr("raid.fell");
        self.toasts.push(Toast::new(icon, text).warning());
        let Some(cell) = beacon else {
            return;
        };
        if self.manager.column_at(cell.x, cell.y).is_none() {
            self.manager.set_single_focus(to_chunk_coord(cell));
            for _ in 0..WAKE_READS {
                let found = self.manager.tick();
                let _ = crate::save::restore_discovered_from_archive(
                    &mut self.manager,
                    &self.archive,
                    &found,
                );
            }
        }
        if self.manager.column_at(cell.x, cell.y).is_some() {
            self.stand_near(point_of(cell));
        }
    }

    /// Puts the player on the free ground nearest to `at`, with the camera already there.
    fn stand_near(&mut self, at: GridPoint) {
        let ground = ChunkGround {
            manager: &self.manager,
        };
        let spawn = find_player_spawn(&ground, at);
        self.player = create_player(
            &ground,
            GridPoint {
                x: spawn.x,
                y: spawn.y,
            },
        );
        let placed = get_player_render_position(&self.player, 1.0);
        self.camera.x = placed.x;
        self.camera.y = placed.y;
        self.camera_focus = iso::camera::CameraFocus::new(&placed);
        self.drawn_at = (placed.x, placed.y);
    }

    /// The upgrade cards on offer, as the menu shows them.
    pub(crate) fn upgrade_cards(&self) -> Vec<Card> {
        let fight = &self.combat.fight;
        fight
            .offer()
            .into_iter()
            .map(|upgrade| card_of(upgrade, fight.hero.rank(upgrade)))
            .collect()
    }

    /// The upgrade menu's share of a frame: opens with a new level and takes the pick.
    pub(crate) fn update_level_menu(&mut self, frame_ms: f64) {
        self.combat.advance(frame_ms);
        let open = self.combat.choosing();
        self.combat.menu.advance(open, frame_ms);
        let scripted = self.combat.scripted_choice.take();
        if !open {
            return;
        }
        let count = self.combat.fight.offer().len();
        if count == 0 {
            self.combat.fight.hero.forget_pending();
            return;
        }
        let picked = if self.script.is_some() {
            scripted
        } else if self.combat.menu.ready() {
            let layout = MenuLayout::new(screen_width(), screen_height(), count);
            crate::game::shop::pointer_taps()
                .into_iter()
                .find_map(|(x, y)| layout.hit(x, y))
                .or_else(|| menu_key().and_then(|key| self.combat.menu.press(key, count)))
        } else {
            None
        };
        if let Some(index) = picked
            && self.combat.fight.choose(index).is_some()
        {
            self.combat.menu = LevelMenu::default();
            self.combat.took_press = true;
            self.guide.guide.lessons.learn(iso::guide::Lesson::Upgrades);
            self.audio.play(SoundEvent::Upgrade);
            self.unsaved_changes = true;
        }
    }

    /// The rows of the open shelf, or of all the shelves.
    pub(crate) fn build_rows(&self) -> Vec<BuildRow> {
        let purse = (&self.carried.inventory, self.builds_cheap());
        let sprite = |id: &str| {
            self.blueprint(id)
                .map(|blueprint| blueprint.asset.sprite.clone())
        };
        let under = iso::player::physics::get_player_column(self.hero_point());
        let carries = |tool: &str| self.carried.belt.count(tool) > 0;
        let row = |kind| build_row(kind, &self.combat.catalog, purse, sprite);
        let rows = match self.combat.shelf.open {
            None => self.hide_gadget_about(shelf_rows(
                &self.building,
                (
                    |group: &_| has_needs(&self.manager, group, under),
                    |index| self.combat.news.able_in(index),
                    |id: &str| self.guide_hides(id),
                ),
                sprite,
            )),
            Some(0) => STRUCTURE_KINDS
                .into_iter()
                .filter(|kind| kind.goes_anywhere())
                .map(row)
                .collect(),
            Some(index) => {
                let Some(group) = self.building.groups().get(index - 1) else {
                    return Vec::new();
                };
                let allowed = has_needs(&self.manager, group, under);
                let entries = group
                    .entries
                    .iter()
                    .filter(|entry| !self.guide_hides(&entry.id));
                entries
                    .map(|entry| entry_row((group, allowed), entry, purse, (sprite, carries)))
                    .collect()
            }
        };
        self.guide_focus(rows)
    }

    /// The shelf and the name of everything the player could build where they are.
    fn buildable(&self) -> HashSet<(usize, String)> {
        let (inventory, cheap) = (&self.carried.inventory, self.builds_cheap());
        let pays = |cost: &[Cost]| inventory.covers(&price_of(cost, cheap));
        let under = iso::player::physics::get_player_column(self.hero_point());
        let defences = STRUCTURE_KINDS.into_iter().filter(|kind| {
            let level = self.combat.catalog.level(*kind, 1);
            kind.goes_anywhere() && level.is_some_and(|level| pays(&level.cost))
        });
        let groups = self.building.groups().iter().enumerate();
        let listed = groups.flat_map(|(index, group)| {
            let owned = move |entry: &iso::building::BuildEntry| {
                matches!(&entry.raises, iso::building::Raised::Tool(tool)
                    if self.carried.belt.count(tool) > 0)
            };
            let paid = group.entries.iter().filter(move |entry| {
                pays(&entry.cost) && !owned(entry) && !self.guide_hides(&entry.id)
            });
            let mut paid = paid.peekable();
            let allowed = paid.peek().is_some() && has_needs(&self.manager, group, under);
            paid.filter(move |_| allowed)
                .map(move |entry| (index + 1, entry.id.clone()))
        });
        defences
            .map(|kind| (0, kind.key().to_owned()))
            .chain(listed)
            .collect()
    }

    /// Keeps what the player is told they can build up to date; the open list tells it itself.
    pub(crate) fn update_news(&mut self, frame_ms: f64) {
        if self.combat.news.advance(frame_ms) {
            let able = self.buildable();
            self.combat.news.look(able);
        }
        let listed =
            self.clay_hud.inventory_open && self.clay_hud.pack_tab == crate::ui::PackTab::Build;
        if listed {
            self.combat.news.seen();
        }
        let news = &self.combat.news;
        self.clay_hud.news = (news.fresh(), news.shaking());
    }

    /// Answers a press on the build list; tells whether the player is done with it.
    pub(crate) fn press_builds(&mut self, press: BuildPress) -> bool {
        let rows = self.build_rows();
        let BuildPress::Row(index) = press else {
            self.combat.shelf.turn(press, rows.len());
            self.audio.play(SoundEvent::InventoryOpen);
            return false;
        };
        let page = self.combat.shelf.page_of(&rows);
        page.get(index).is_some_and(|row| self.take_build_row(row))
    }

    /// Opens a shelf or starts placing what `row` offers; tells if the player is done with the list.
    fn take_build_row(&mut self, row: &BuildRow) -> bool {
        if let RowTake::Open(index) = row.take {
            self.combat.shelf = Shelf {
                open: Some(index),
                page: 0,
            };
            self.audio.play(SoundEvent::InventoryOpen);
            return false;
        }
        if !row.ready {
            let short = row.prices.iter().any(|price| !price.covered);
            let text = if short || row.about.is_empty() {
                iso::i18n::tr("build.short")
            } else {
                row.about.clone()
            };
            return self.refuse_with(text);
        }
        match row.take.clone() {
            RowTake::Place(plan) => self.start_placing(plan),
            RowTake::Craft(tool) => {
                let made = self.craft_gadget(&tool);
                self.combat.shelf = Shelf::default();
                return made;
            }
            RowTake::Open(_) => {}
        }
        self.combat.shelf = Shelf::default();
        true
    }

    /// Pays for the tool `id` and puts it on the belt, once; tells whether it was made.
    fn craft_gadget(&mut self, id: &str) -> bool {
        let cost = self
            .building
            .groups()
            .iter()
            .flat_map(|group| &group.entries)
            .find(|entry| matches!(&entry.raises, iso::building::Raised::Tool(tool) if tool == id))
            .map(|entry| price_of(&entry.cost, self.builds_cheap()));
        let Some(cost) = cost else {
            return false;
        };
        if self.carried.belt.count(id) > 0 || !self.carried.inventory.covers(&cost) {
            return false;
        }
        let _ = self.carried.inventory.pay(&cost);
        self.carried.belt.gain(id, &self.items);
        self.unsaved_changes = true;
        self.audio.play(SoundEvent::Upgrade);
        let name = iso::i18n::tr(&format!("item.{id}"));
        let text = iso::i18n::tr_with("build.made", &[("name", &name)]);
        self.toasts
            .push(Toast::new(ToastIcon::Item(id.to_owned()), text));
        true
    }

    /// Whether the player carries what `plan` costs.
    pub(super) fn can_pay(&self, plan: &Plan) -> bool {
        self.carried.inventory.covers(&self.plan_cost(plan))
    }

    /// How many of `plan` the player can still pay for.
    pub(super) fn plans_left(&self, plan: &Plan) -> u32 {
        times_affordable(&self.carried.inventory, &self.plan_cost(plan))
    }

    /// Takes what `plan` costs out of the inventory.
    pub(super) fn pay_plan(&mut self, plan: &Plan) {
        let cost = self.plan_cost(plan);
        let _ = self.carried.inventory.pay(&cost);
    }

    /// The sound and the gesture of something just built.
    pub(super) fn celebrate_build(&mut self) {
        self.audio.play(SoundEvent::TowerBuild);
        self.combat.toss.cast(heading_of(self.animation.facing()));
        self.unsaved_changes = true;
    }

    /// Says why nothing was built.
    pub(super) fn refuse_build(&mut self, key: &str) -> bool {
        if let Some(session) = self.maker.as_mut().filter(|_| key == "build.no_room") {
            session.refuse_place();
            return false;
        }
        self.refuse_with(iso::i18n::tr(key))
    }

    /// Says `text` instead of building.
    fn refuse_with(&mut self, text: String) -> bool {
        let icon = ToastIcon::Item(BUILD_ICON.to_owned());
        self.toasts.push(Toast::new(icon, text).warning());
        false
    }

    /// Takes what level `level` of `kind` costs out of the inventory.
    pub(super) fn pay_level(&mut self, kind: StructureKind, level: u8) -> bool {
        let cheap = self.builds_cheap();
        self.combat
            .catalog
            .level(kind, level)
            .is_some_and(|level| self.carried.inventory.pay(&price_of(&level.cost, cheap)))
    }

    /// Puts a structure of `kind` at `level` on `cell`, free of charge; tells whether it fits there.
    pub(crate) fn put_structure(
        &mut self,
        kind: StructureKind,
        cell: WorldCoord,
        level: u8,
    ) -> bool {
        let Some(entity) = self.fitted(kind, level, cell) else {
            return false;
        };
        let ground = entity.elevation();
        if !self.manager.put_entity(entity) {
            return false;
        }
        let (fight, catalog) = (&mut self.combat.fight, &self.combat.catalog);
        fight.build(catalog, kind, cell, ground);
        for _ in 1..level {
            fight.raise(catalog, cell);
        }
        if level == 1 {
            self.assemble_structure((kind, level), (cell, ground), BUILD_TICKS);
        }
        self.settle_structure(cell, ground);
        true
    }

    /// Pays for the next level of the structure on `cell` and swaps its entity.
    pub(super) fn raise_structure(&mut self, kind: StructureKind, cell: WorldCoord) -> bool {
        let Some((level, ground)) = self
            .combat
            .fight
            .structure_at(cell)
            .map(|one| (one.level + 1, one.ground))
        else {
            return false;
        };
        let Some(blueprint) = self
            .combat
            .catalog
            .level(kind, level)
            .and_then(|stats| self.blueprint(&stats.blueprint))
            .cloned()
        else {
            return false;
        };
        if !self.pay_level(kind, level) {
            return false;
        }
        let _ = self.manager.remove_entity_at(cell.x, cell.y);
        let _ = self
            .manager
            .put_entity(Entity::new(cell.x, cell.y, &blueprint, ground));
        self.combat.fight.raise(&self.combat.catalog, cell);
        self.assemble_structure((kind, level), (cell, ground), RAISE_TICKS);
        self.settle_structure(cell, ground);
        true
    }

    /// Has the pieces of a structure fly together on `cell` for `ticks`.
    pub(super) fn assemble_structure(
        &mut self,
        (kind, level): (StructureKind, u8),
        (cell, ground): (WorldCoord, i32),
        ticks: u32,
    ) {
        if let Some(parts) = self.pieces_of((kind, level), cell).cloned() {
            self.assemble_parts(&parts, (cell, ground), ticks);
        }
    }

    /// Has `parts` fly together on `cell` for `ticks`.
    pub(super) fn assemble_parts(
        &mut self,
        parts: &iso::debris::EntityParts,
        (cell, ground): (WorldCoord, i32),
        ticks: u32,
    ) {
        let length = f64::from(ticks) * TICK_MS;
        let seed = self.clock.tick ^ u64::from(cell.y.unsigned_abs());
        self.debris.assemble(parts, cell, ground, (length, seed));
    }

    /// Bakes the shadow of what was just built on `cell` and throws up the dust of it.
    pub(super) fn settle_structure(&mut self, cell: WorldCoord, ground: i32) {
        if let Some(shadows) = self.shadows.as_mut() {
            shadows.erase(&self.manager, iso::harvest::shadow_area(cell));
        }
        let foot = over(point_of(cell), f64::from(ground));
        self.combat.fx.dust(foot, 0.9);
    }

    /// Paints the menus of the fight: the build list over the backpack's panel and the upgrade cards.
    pub(crate) fn draw_combat(&self, skin: &crate::ui::ClaySkin, pack: &crate::ui::PackLayout) {
        if self.clay_hud.inventory_open && self.clay_hud.pack_tab == crate::ui::PackTab::Build {
            let rows = self.build_rows();
            let shelf = self.combat.shelf;
            let page = shelf.page_of(&rows);
            let foot = BuildFoot {
                back: shelf.open.is_some(),
                page: shelf.page,
                pages: Shelf::pages(rows.len()),
            };
            crate::ui::draw_builds(skin, &self.atlas, (&page, foot), pack);
        }
        self.draw_levels(skin);
        if self.combat.choosing() {
            let cards = self.upgrade_cards();
            let layout = MenuLayout::new(screen_width(), screen_height(), cards.len());
            let level = self.combat.fight.hero.level.to_string();
            let title = iso::i18n::tr_with("combat.level_up", &[("level", &level)]);
            let cursor = (!self.touch.visible()).then_some(self.combat.menu.cursor);
            let hint = self
                .explains_upgrades()
                .then(|| self.lesson_text(iso::guide::Lesson::Upgrades));
            let hint = hint.as_deref();
            crate::ui::draw_level_menu(
                skin,
                &self.atlas,
                (&title, &cards, cursor),
                (&layout, hint),
            );
        }
    }

    /// Paints the outline and the buttons of what is being placed, while they show.
    pub(crate) fn draw_place_buttons(&self, skin: &crate::ui::ClaySkin) {
        if let (Some(placing), Some(layout)) = (self.combat.placing.as_ref(), self.place_layout()) {
            let turns = self.plan_turns(&placing.held.plan);
            let left = self.plans_left(&placing.held.plan);
            crate::ui::draw_placing(skin, placing, (left, turns), &layout);
        }
    }

    /// Paints the bars of the fight, under every menu.
    pub(crate) fn draw_combat_bars(&self, skin: &crate::ui::ClaySkin) {
        if self.menu_open() || self.toasts.clears_hud() {
            return;
        }
        self.draw_place_buttons(skin);
        crate::ui::draw_bars(skin, &self.combat.bars);
        crate::ui::draw_numbers(skin, &self.combat.floating);
        self.draw_owned(skin);
        if self.combat.xp_shown() {
            crate::ui::draw_xp(skin, self.combat.fight.hero.xp_share() as f32);
        }
    }
}

#[cfg(test)]
#[path = "session.test.rs"]
mod tests;
