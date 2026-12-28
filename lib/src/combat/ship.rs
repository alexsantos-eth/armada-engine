use iso::combat::{Cost, RAISE_TICKS, StructureKind, affords, price_of};
use iso::economy::within_reach;
use iso::entities::Entity;
use iso::entities::crash_site::CRASHED_SHIP;
use iso::grid::WorldCoord;
use iso::harvest::HarvestTarget;
use iso::items::HarvestYield;
use iso::services::{AudioService, SoundEvent};
use macroquad::math::{Rect, vec2};
use macroquad::prelude::{KeyCode, is_key_pressed, screen_height, screen_width};

use super::build::{Price, prices};
use super::fx::over;
use super::menu::{Card, CardIcon, LevelMenu, MenuLayout};
use super::session::{menu_key, point_of};
use crate::game::Game;
use crate::harvest::hud_frame::Opens;

/// How tall a card of the ship's menu grows: it has a line of items under its text.
const CARD_HEIGHT: f32 = 132.0;
/// The side of the button that closes the menu.
const CLOSE_SIZE: f32 = 42.0;
/// The cards, in the order they are shown: scrap it, mend it.
const SCRAP: usize = 0;
const CARDS: usize = 2;
/// Columns wide the scrapped ship blows up over.
const SCRAP_BURST: f64 = 1.5;
/// The picture of taking the ship apart, and of the ship at each level it can reach.
const SCRAP_ICON: &str = "thruster";
const SHIP_FACES: [&str; 3] = [
    "/assets/building/block_ship_1.png",
    "/assets/building/block_ship_2.png",
    "/assets/building/block_ship_3.png",
];

/// The player's ship, close enough to do something with it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShipBeside {
    pub(crate) id: String,
    pub(crate) cell: WorldCoord,
    pub(crate) ground: i32,
    pub(crate) blueprint: String,
    /// The levels it has been mended, 0 for the wreck.
    pub(crate) level: u8,
}

/// The state of the ship's menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ShipMenu {
    pub(crate) keys: LevelMenu,
    /// Whether the card that takes it apart was pressed once and asks to be sure.
    pub(crate) sure: bool,
}

impl ShipMenu {
    /// The menu just opened, with the keyboard on the card that breaks nothing.
    fn opened() -> Self {
        Self {
            keys: LevelMenu {
                cursor: SCRAP + 1,
                age_ms: 0.0,
            },
            sure: false,
        }
    }
}

/// What a press on the ship's menu asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShipPress {
    Open,
    Scrap,
    Mend,
    Close,
}

/// The rectangles of the ship's menu.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShipLayout {
    pub(crate) menu: MenuLayout,
    pub(crate) close: Rect,
}

impl ShipLayout {
    /// The menu in the middle of a `width` × `height` screen.
    pub(crate) fn new(width: f32, height: f32) -> Self {
        let menu = MenuLayout::of_cards((width, height), CARDS, CARD_HEIGHT);
        let close = Rect::new(
            menu.title.right() - CLOSE_SIZE,
            menu.title.y,
            CLOSE_SIZE,
            CLOSE_SIZE,
        );
        Self { menu, close }
    }

    /// What a press at `(x, y)` asks for; outside the panel it closes.
    pub(crate) fn press_at(&self, x: f32, y: f32) -> Option<ShipPress> {
        let at = vec2(x, y);
        if self.close.contains(at) || !self.menu.panel.contains(at) {
            return Some(ShipPress::Close);
        }
        self.menu.hit(x, y).map(press_of)
    }
}

/// What the card of number `index` asks for.
const fn press_of(index: usize) -> ShipPress {
    if index == SCRAP {
        ShipPress::Scrap
    } else {
        ShipPress::Mend
    }
}

/// Adds `more` to `yields`, the same items together.
fn gathered(mut yields: Vec<HarvestYield>, more: &[HarvestYield]) -> Vec<HarvestYield> {
    for one in more {
        match yields.iter_mut().find(|held| held.item == one.item) {
            Some(held) => held.amount += one.amount,
            None => yields.push(one.clone()),
        }
    }
    yields
}

/// The card that takes the ship apart for `yields`.
fn scrap_card(yields: &[HarvestYield], sure: bool) -> Card {
    let name = if sure { "ship.sure" } else { "ship.scrap" };
    Card {
        icon: CardIcon::Item(SCRAP_ICON),
        name: iso::i18n::tr(name),
        about: iso::i18n::tr("ship.scrap_about"),
        rank: String::new(),
        prices: yields
            .iter()
            .map(|one| Price {
                item: one.item.clone(),
                amount: one.amount,
                covered: true,
            })
            .collect(),
        ready: true,
    }
}

/// The card that takes a ship at `level` to the next one for `prices`, or says there is none.
fn mend_card(level: u8, prices: Option<Vec<Price>>) -> Card {
    let last = SHIP_FACES.len() - 1;
    let icon = CardIcon::Sprite(SHIP_FACES[usize::from(level).min(last)]);
    let name = iso::i18n::tr("ship.mend");
    let Some(prices) = prices else {
        return Card {
            icon,
            name,
            about: iso::i18n::tr("ship.mend_top"),
            rank: iso::i18n::tr("ship.top"),
            prices: Vec::new(),
            ready: false,
        };
    };
    let next = level + 1;
    Card {
        icon,
        name,
        about: iso::i18n::tr(&format!("ship.mend_{next}")),
        rank: iso::i18n::tr_with("ship.level", &[("level", &next.to_string())]),
        ready: prices.iter().all(|price| price.covered),
        prices,
    }
}

impl Game {
    /// The levels an entity of `blueprint` has been mended if it is the player's ship, 0 for the wreck.
    pub(crate) fn ship_level(&self, blueprint: &str) -> Option<u8> {
        if blueprint == CRASHED_SHIP {
            return Some(0);
        }
        self.combat
            .catalog
            .of_blueprint(blueprint)
            .filter(|(kind, _)| *kind == StructureKind::Ship)
            .map(|(_, level)| level)
    }

    /// The ship the player is beside, if there is one.
    fn find_ship(&self) -> Option<ShipBeside> {
        let feet = self.feet();
        self.entities_around(1).find_map(|entity| {
            let level = self.ship_level(entity.type_())?;
            within_reach(feet, entity)?;
            Some(ShipBeside {
                id: entity.id().to_owned(),
                cell: WorldCoord {
                    x: entity.x(),
                    y: entity.y(),
                },
                ground: entity.elevation(),
                blueprint: entity.type_().to_owned(),
                level,
            })
        })
    }

    /// What the action button opens for a player beside a shop or the ship.
    pub(crate) fn opens_beside(&self) -> Option<Opens> {
        if self.menu_open() {
            None
        } else if self.merchant.is_some() {
            Some(Opens::Shop)
        } else {
            self.combat.ship.is_some().then_some(Opens::Ship)
        }
    }

    /// The ship's share of a frame: looks for it, opens its menu on a press and takes what is pressed there.
    pub(crate) fn update_ship(&mut self, asked: bool) {
        self.combat.ship = self.find_ship();
        if self.combat.ship.is_none() || self.maker.is_some() {
            self.combat.ship_menu = None;
            return;
        }
        if self.script.is_some() {
            return;
        }
        let Some(mut menu) = self.combat.ship_menu else {
            if asked && !self.menu_open() && self.combat.placing.is_none() {
                self.press_ship(ShipPress::Open);
            }
            return;
        };
        let layout = ShipLayout::new(screen_width(), screen_height());
        let press = if is_key_pressed(KeyCode::Escape) {
            Some(ShipPress::Close)
        } else if menu.keys.ready() {
            crate::game::shop::pointer_taps()
                .into_iter()
                .find_map(|(x, y)| layout.press_at(x, y))
                .or_else(|| {
                    let picked = menu_key().and_then(|key| menu.keys.press(key, CARDS));
                    picked.map(press_of)
                })
        } else {
            None
        };
        self.combat.ship_menu = Some(menu);
        if let Some(press) = press {
            self.combat.took_press = true;
            self.press_ship(press);
        }
    }

    /// Does what `press` asks at the menu of the ship beside the player.
    pub(crate) fn press_ship(&mut self, press: ShipPress) {
        let Some(ship) = self.combat.ship.clone() else {
            return;
        };
        match press {
            ShipPress::Open => {
                self.combat.ship_menu = Some(ShipMenu::opened());
                self.combat.ship_seen = true;
                self.audio.play(SoundEvent::InventoryOpen);
            }
            ShipPress::Close => {
                self.combat.ship_menu = None;
                self.audio.play(SoundEvent::InventoryClose);
            }
            ShipPress::Scrap => match self.combat.ship_menu.as_mut() {
                Some(menu) if !menu.sure => {
                    menu.sure = true;
                    self.audio.play(SoundEvent::InventoryOpen);
                }
                _ => self.scrap_ship(&ship),
            },
            ShipPress::Mend => self.mend_ship(&ship),
        }
    }

    /// What taking `ship` apart gives: its own parts and most of what was spent on it.
    fn scrap_of(&self, ship: &ShipBeside) -> Vec<HarvestYield> {
        let yields = |blueprint: &str| {
            let rule = self.items.harvest_rule(blueprint);
            rule.map_or(&[][..], |rule| &rule.yields)
        };
        let own = yields(CRASHED_SHIP).to_vec();
        if ship.level == 0 {
            own
        } else {
            gathered(own, yields(&ship.blueprint))
        }
    }

    /// Blows `ship` apart for good and leaves its parts on the ground.
    fn scrap_ship(&mut self, ship: &ShipBeside) {
        let yields = self.scrap_of(ship);
        let target = HarvestTarget {
            id: ship.id.clone(),
            blueprint: ship.blueprint.clone(),
            anchor: ship.cell,
            elevation: ship.ground,
            nearest: ship.cell,
            gap: 0.0,
            in_reach: true,
        };
        self.combat.ship_menu = None;
        if self.fell(&target, &yields).is_none() {
            return;
        }
        let at = over(point_of(ship.cell), f64::from(ship.ground) + 0.4);
        self.combat.fx.explode(at, SCRAP_BURST);
        self.combat.fx.dust(at, 1.8);
        self.audio.play(SoundEvent::TowerFall);
    }

    /// Takes `ship` to its next level, if the player can pay for it.
    fn mend_ship(&mut self, ship: &ShipBeside) {
        let Some(cost) = self.mend_cost(ship) else {
            let _ = self.refuse_build("build.top");
            return;
        };
        if !affords(&self.carried.inventory, &cost) {
            let _ = self.refuse_build("build.short");
            return;
        }
        let mended = if ship.level == 0 {
            self.pay_level(StructureKind::Ship, 1) && self.raise_wreck(ship)
        } else {
            self.raise_structure(StructureKind::Ship, ship.cell)
        };
        if mended {
            self.combat.ship_menu = None;
            self.celebrate_build();
        }
    }

    /// What the next level of `ship` costs the player now, if there is one.
    fn mend_cost(&self, ship: &ShipBeside) -> Option<Vec<Cost>> {
        let level = self
            .combat
            .catalog
            .level(StructureKind::Ship, ship.level + 1)?;
        Some(price_of(&level.cost, self.builds_cheap()))
    }

    /// Puts the mended ship where the wreck of `ship` lies.
    fn raise_wreck(&mut self, ship: &ShipBeside) -> bool {
        let first = self.combat.catalog.level(StructureKind::Ship, 1);
        let Some(blueprint) = first
            .and_then(|level| self.blueprint(&level.blueprint))
            .cloned()
        else {
            return false;
        };
        let (cell, ground) = (ship.cell, ship.ground);
        let _ = self.manager.remove_entity_at(cell.x, cell.y);
        let _ = self
            .manager
            .put_entity(Entity::new(cell.x, cell.y, &blueprint, ground));
        let (fight, catalog) = (&mut self.combat.fight, &self.combat.catalog);
        fight.build(catalog, StructureKind::Ship, cell, ground);
        self.assemble_structure((StructureKind::Ship, 1), (cell, ground), RAISE_TICKS);
        self.settle_structure(cell, ground);
        true
    }

    /// Leaves the wreck again where the mended ship came down.
    pub(super) fn leave_wreck(&mut self, cell: WorldCoord, ground: i32) {
        if let Some(blueprint) = self.blueprint(CRASHED_SHIP).cloned() {
            let wreck = Entity::new(cell.x, cell.y, &blueprint, ground);
            let _ = self.manager.put_entity(wreck);
        }
    }

    /// The two cards of the menu of `ship`.
    fn ship_cards(&self, ship: &ShipBeside, sure: bool) -> [Card; CARDS] {
        let next = self.mend_cost(ship);
        [
            scrap_card(&self.scrap_of(ship), sure),
            mend_card(
                ship.level,
                next.map(|cost| prices(cost, &self.carried.inventory)),
            ),
        ]
    }

    /// Paints the ship's menu while it is open.
    pub(super) fn draw_ship_menu(&self, skin: &crate::ui::ClaySkin) {
        let (Some(menu), Some(ship)) = (self.combat.ship_menu, self.combat.ship.as_ref()) else {
            return;
        };
        let cards = self.ship_cards(ship, menu.sure);
        let layout = ShipLayout::new(screen_width(), screen_height());
        let cursor = (!self.touch.visible()).then_some(menu.keys.cursor);
        let title = iso::i18n::tr("ship.title");
        crate::ui::draw_ship_menu(skin, &self.atlas, (&title, &cards, cursor), &layout);
    }
}

#[cfg(test)]
#[path = "ship.test.rs"]
mod tests;
