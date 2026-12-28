use iso::combat::{
    CombatEvent, HeroAt, SHAKEN_TICKS, STRUCTURE_KINDS, ShotKind, Structure, StructureKind, pay,
};
use iso::entities::{Entity, EntityBlueprint, placement_by_hand};
use iso::grid::{WorldCoord, to_chunk_coord};
use iso::harvest::{felled_chips, strike_chips_of};
use iso::lighting::{BakePhase, phase_at};
use iso::player::physics::{create_player, find_player_spawn, get_player_render_position};
use iso::projection::GridPoint;
use iso::services::{AudioService, SoundEvent};
use macroquad::prelude::{KeyCode, is_key_pressed, screen_height, screen_width};

use super::build::{BUILD_ICON, BuildRow, RAISE_REACH, build_row, cells_ahead};
use super::front::Chip;
use super::menu::{Card, LevelMenu, MenuKey, MenuLayout, card_of};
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
/// Blocks above the feet a hit lands on a raider.
const CHEST: f64 = 0.3;
/// The most bursts of chips a frame throws.
const CHIPS_MAX: usize = 6;
/// The world ticks read to bring in the ground around a far beacon.
const WAKE_READS: usize = 20;
/// The share of its width a shaken structure swings.
const SWING: f64 = 0.035;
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

/// How far sideways a shaken structure is drawn, as a share of a tile's width.
pub(crate) fn swing_of(shaken: u32, alpha: f64) -> f64 {
    let left = (f64::from(shaken) - alpha).max(0.0) / f64::from(SHAKEN_TICKS);
    SWING * left * (left * 3.0 * std::f64::consts::TAU).sin()
}

/// The middle of the ground of `cell`.
fn point_of(cell: WorldCoord) -> GridPoint {
    GridPoint {
        x: f64::from(cell.x),
        y: f64::from(cell.y),
    }
}

/// The way on the ground a figure drawn in `facing` looks, the opposite of `get_player_facing`.
fn heading_of(facing: usize) -> GridPoint {
    let angle = facing as f64 * std::f64::consts::TAU / iso::player::PLAYER_FACINGS.len() as f64;
    let (across, up) = (angle.cos(), angle.sin());
    GridPoint {
        x: (up + across) / 2.0,
        y: (up - across) / 2.0,
    }
}

/// The key a real keyboard pressed on the upgrade menu this frame, if any.
fn menu_key() -> Option<MenuKey> {
    [
        (KeyCode::Up, MenuKey::Up),
        (KeyCode::W, MenuKey::Up),
        (KeyCode::Down, MenuKey::Down),
        (KeyCode::S, MenuKey::Down),
        (KeyCode::Enter, MenuKey::Confirm),
        (KeyCode::Space, MenuKey::Confirm),
        (KeyCode::Key1, MenuKey::Card(0)),
        (KeyCode::Key2, MenuKey::Card(1)),
        (KeyCode::Key3, MenuKey::Card(2)),
    ]
    .into_iter()
    .find(|(key, _)| is_key_pressed(*key))
    .map(|(_, key)| key)
}

impl Game {
    /// Where the player's feet are, in columns.
    fn hero_point(&self) -> GridPoint {
        GridPoint {
            x: self.player.x,
            y: self.player.y,
        }
    }

    /// The player as the raid sees it.
    fn hero_at(&self) -> HeroAt {
        let phase = self
            .phase_override
            .unwrap_or_else(|| phase_at(self.clock.tick));
        HeroAt {
            at: self.hero_point(),
            level: self.player.elevation + self.player.height,
            night: matches!(phase, BakePhase::Dusk | BakePhase::Night),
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
        self.forget_missing_structures();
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
                            && entity.type_() == blueprint
                    })
                })
        });
    }

    /// Plays `event` as loud as `gain`, once a frame however many times it happened.
    fn hear(&mut self, event: SoundEvent, gain: f64) {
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

    /// Puts what happened in the fight on screen, in the ears and in the wallet.
    fn answer(&mut self, event: CombatEvent, hero: HeroAt) {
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
            CombatEvent::Rose { at, level, .. } => self.chip_off(at, level, EARTH, false),
            CombatEvent::Threw { kind, at } => {
                self.hear(shot_sound(kind), loudness(at, hero.at) * 0.7);
            }
            CombatEvent::Hurt { kind, at, level } => {
                self.chip_off(at, level + CHEST, raider_art(kind).clay, false);
                self.hear(SoundEvent::RaiderHit, loudness(at, hero.at) * 0.7);
            }
            CombatEvent::Fell {
                kind,
                at,
                level,
                coins,
            } => {
                self.chip_off(at, level + CHEST, raider_art(kind).clay, true);
                self.hear(SoundEvent::RaiderFall, loudness(at, hero.at));
                if coins > 0 {
                    self.wallet.earn(u64::from(coins));
                    self.unsaved_changes = true;
                }
            }
            CombatEvent::Burst { at, level, .. } => {
                self.chip_off(at, level, ROCK, true);
                self.chip_off(at, level, EARTH, true);
                self.hear(SoundEvent::BoulderBurst, loudness(at, hero.at));
            }
            CombatEvent::Flared { radius } => {
                self.combat.blasts.burst(hero.at, hero.level, radius);
                self.hear(SoundEvent::BoulderBurst, 0.35);
            }
            CombatEvent::HeroHurt { .. } => self.hear(SoundEvent::PlayerHurt, 1.0),
            CombatEvent::HeroFell { wake } => self.wake_at(wake),
            CombatEvent::StructureHurt { cell } => {
                self.hear(
                    SoundEvent::HarvestHit,
                    loudness(point_of(cell), hero.at) * 0.6,
                );
            }
            CombatEvent::StructureFell { cell, kind } => self.fall_structure(cell, kind, hero),
            CombatEvent::Sparks { .. } => {
                self.combat.show_xp();
                self.unsaved_changes = true;
                if self.combat.first_heard(SoundEvent::SparkCollect) {
                    let raised = self.combo.pick();
                    self.audio.play_pitched(SoundEvent::SparkCollect, raised);
                }
            }
            CombatEvent::LevelUp { .. } => self.hear(SoundEvent::LevelUp, 1.0),
        }
    }

    /// Takes a fallen structure out of the world and says so.
    fn fall_structure(&mut self, cell: WorldCoord, kind: StructureKind, hero: HeroAt) {
        let level = self
            .manager
            .column_at(cell.x, cell.y)
            .map_or(hero.level, |column| f64::from(column.elevation));
        let _ = self.manager.remove_entity_at(cell.x, cell.y);
        if let Some(shadows) = self.shadows.as_mut() {
            shadows.erase(&self.manager, iso::harvest::shadow_area(cell));
        }
        let at = point_of(cell);
        self.chip_off(at, level + 0.8, TIMBER, true);
        self.chip_off(at, level + CHEST, ROCK, true);
        self.hear(SoundEvent::TowerFall, loudness(at, hero.at).max(0.3));
        let name = iso::i18n::tr(&format!("structure.{}.name", kind.key()));
        let text = iso::i18n::tr_with("build.lost", &[("name", &name)]);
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
            self.audio.play(SoundEvent::Upgrade);
            self.unsaved_changes = true;
        }
    }

    /// The structure of `kind` the player stands beside, which it would raise.
    fn beside(&self, kind: StructureKind) -> Option<&Structure> {
        self.combat
            .fight
            .nearest_of(kind, self.hero_point(), RAISE_REACH)
    }

    /// The blueprint called `id`.
    pub(crate) fn blueprint(&self, id: &str) -> Option<&EntityBlueprint> {
        self.manager
            .catalog()
            .entities
            .iter()
            .find(|blueprint| blueprint.id == id)
    }

    /// The rows of the build list for where the player stands and what it carries.
    pub(crate) fn build_rows(&self) -> Vec<BuildRow> {
        STRUCTURE_KINDS
            .into_iter()
            .map(|kind| {
                build_row(
                    kind,
                    &self.combat.catalog,
                    self.beside(kind),
                    &self.carried.inventory,
                    |id| {
                        self.blueprint(id)
                            .map(|blueprint| blueprint.asset.sprite.clone())
                    },
                )
            })
            .collect()
    }

    /// Builds the structure of row `index`, or raises the one beside the player; tells whether it did.
    pub(crate) fn take_build_row(&mut self, index: usize) -> bool {
        let rows = self.build_rows();
        let Some(row) = rows.get(index) else {
            return false;
        };
        if row.prices.is_empty() {
            return self.refuse_build("build.top");
        }
        if !row.ready {
            return self.refuse_build("build.short");
        }
        let done = match row.raises {
            Some(cell) => self.raise_structure(row.kind, cell),
            None => self.build_near(row.kind),
        };
        if !done {
            return self.refuse_build("build.no_room");
        }
        self.audio.play(SoundEvent::TowerBuild);
        self.unsaved_changes = true;
        true
    }

    /// Says why nothing was built.
    fn refuse_build(&mut self, key: &str) -> bool {
        let icon = ToastIcon::Item(BUILD_ICON.to_owned());
        self.toasts
            .push(Toast::new(icon, iso::i18n::tr(key)).warning());
        false
    }

    /// Pays for a new structure of `kind` and puts it on the first free cell ahead of the player.
    fn build_near(&mut self, kind: StructureKind) -> bool {
        let at = self.hero_point();
        let heading = heading_of(self.animation.facing());
        cells_ahead(at, heading)
            .into_iter()
            .any(|cell| self.put_structure(kind, cell, 1))
            && self.pay_level(kind, 1)
    }

    /// Takes what level `level` of `kind` costs out of the inventory.
    fn pay_level(&mut self, kind: StructureKind, level: u8) -> bool {
        self.combat
            .catalog
            .level(kind, level)
            .is_some_and(|level| pay(&mut self.carried.inventory, &level.cost))
    }

    /// Puts a structure of `kind` at `level` on `cell`, free of charge; tells whether it fits there.
    pub(crate) fn put_structure(
        &mut self,
        kind: StructureKind,
        cell: WorldCoord,
        level: u8,
    ) -> bool {
        let chunk = to_chunk_coord(cell);
        let Some(stats) = self.combat.catalog.level(kind, level) else {
            return false;
        };
        let Some(blueprint) = self.blueprint(&stats.blueprint).cloned() else {
            return false;
        };
        let Some(columns) = self.manager.terrain_chunk(chunk) else {
            return false;
        };
        let standing = self.manager.entities_chunk(chunk).unwrap_or(&[]);
        let Some(placed) = placement_by_hand(cell, &blueprint, columns, standing) else {
            return false;
        };
        let ground = placed.elevation;
        let entity = Entity::new(cell.x, cell.y, &blueprint, ground);
        if !self.manager.put_entity(entity) {
            return false;
        }
        let (fight, catalog) = (&mut self.combat.fight, &self.combat.catalog);
        fight.build(catalog, kind, cell, ground);
        for _ in 1..level {
            fight.raise(catalog, cell);
        }
        self.settle_structure(cell, ground);
        true
    }

    /// Pays for the next level of the structure on `cell` and swaps its entity.
    fn raise_structure(&mut self, kind: StructureKind, cell: WorldCoord) -> bool {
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
        self.settle_structure(cell, ground);
        true
    }

    /// Bakes the shadow of what was just built on `cell` and throws up the dust of it.
    fn settle_structure(&mut self, cell: WorldCoord, ground: i32) {
        if let Some(shadows) = self.shadows.as_mut() {
            shadows.erase(&self.manager, iso::harvest::shadow_area(cell));
        }
        self.chip_off(point_of(cell), f64::from(ground), EARTH, true);
    }

    /// Paints the menus of the fight: the build list over the backpack's panel and the upgrade cards.
    pub(crate) fn draw_combat(&self, skin: &crate::ui::ClaySkin, pack: &crate::ui::PackLayout) {
        if self.clay_hud.inventory_open && self.clay_hud.pack_tab == crate::ui::PackTab::Build {
            crate::ui::draw_builds(skin, &self.atlas, &self.build_rows(), &pack.build_rows);
        }
        if self.combat.choosing() {
            let cards = self.upgrade_cards();
            let layout = MenuLayout::new(screen_width(), screen_height(), cards.len());
            let level = self.combat.fight.hero.level.to_string();
            let title = iso::i18n::tr_with("combat.level_up", &[("level", &level)]);
            let cursor = (!self.touch.visible()).then_some(self.combat.menu.cursor);
            crate::ui::draw_level_menu(skin, &self.atlas, (&title, &cards, cursor), &layout);
        }
    }

    /// Paints the bars of the fight, under every menu.
    pub(crate) fn draw_combat_bars(&self, skin: &crate::ui::ClaySkin) {
        if self.menu_open() {
            return;
        }
        crate::ui::draw_bars(skin, &self.combat.bars);
        if self.combat.xp_shown() {
            crate::ui::draw_xp(skin, self.combat.fight.hero.xp_share() as f32);
        }
    }
}

#[cfg(test)]
#[path = "session.test.rs"]
mod tests;
