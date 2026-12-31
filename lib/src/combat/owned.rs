use iso::combat::{Cost, StructureKind, affords, price_of, times_affordable};
use iso::economy::within_reach;
use iso::entities::Entity;
use iso::entities::crash_site::CRASHED_SHIP;
use iso::grid::WorldCoord;
use iso::harvest::HarvestTarget;
use iso::items::HarvestYield;
use iso::projection::GridPoint;
use iso::services::{AudioService, SoundEvent};
use macroquad::math::{Rect, vec2};
use macroquad::prelude::{screen_height, screen_width};

use super::build::BUILD_ICON;
use super::levels::{LevelsLayout, level_cards};
use super::menu::{LevelMenu, MenuKey};
use super::session::menu_key;
use crate::controls::{self, Action};
use crate::game::Game;
use crate::game::frame::FrameView;
use crate::game::scene::player_feet;
use crate::ui::{Toast, ToastIcon};

/// Columns from which the player does something with what they built; the ship is reached like a shop.
const REACH: f64 = 1.6;
/// Milliseconds beside the same thing before its buttons come up, so walking along a fence shows none.
const SETTLES_MS: f64 = 220.0;
/// Milliseconds the first press on the button that destroys the ship waits for the second one.
const SURE_MS: f64 = 3500.0;
/// The side of the buttons, the gap between them and the one over what they belong to.
const SIDE: f32 = 56.0;
const BETWEEN: f32 = 14.0;
const OVER: f32 = 24.0;
/// The room kept to the sides and the foot of the screen, and to its top, where the clock and the backpack are.
const EDGE: f32 = 14.0;
const EDGE_TOP: f32 = 96.0;

/// Something the player built, or their ship, close enough to do something with it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Owned {
    pub(crate) id: String,
    pub(crate) cell: WorldCoord,
    pub(crate) ground: i32,
    pub(crate) blueprint: String,
    /// The columns it covers along x and along y.
    pub(crate) size: (i32, i32),
    /// What it is in the fight and its level, 0 for the wreck of the ship.
    pub(crate) stands: Option<(StructureKind, u8)>,
}

impl Owned {
    /// The middle of the ground it covers.
    fn middle(&self) -> GridPoint {
        GridPoint {
            x: f64::from(self.cell.x) + f64::from(self.size.0 - 1) / 2.0,
            y: f64::from(self.cell.y) + f64::from(self.size.1 - 1) / 2.0,
        }
    }

    /// Whether it is the player's ship, mended or not.
    fn is_ship(&self) -> bool {
        matches!(self.stands, Some((StructureKind::Ship, _)))
    }
}

/// What a press on the buttons over it, or in the dialog of its levels, asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OwnedPress {
    /// Opens the dialog of its levels.
    Open,
    /// Raises it to the next one.
    Raise,
    /// Destroys it.
    Raze,
    /// Closes the dialog.
    Close,
}

/// Where the buttons over it are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OwnedLayout {
    /// The one that shows its levels, if it has more than one.
    pub(crate) raise: Option<Rect>,
    pub(crate) raze: Rect,
    /// Whether the one that destroys it shows and answers: not while the guide runs.
    pub(crate) razes: bool,
}

impl OwnedLayout {
    /// The buttons over `head` on a `width` × `height` screen, kept inside it.
    pub(crate) fn over(head: (f32, f32), levels: bool, (width, height): (f32, f32)) -> Self {
        let wide = if levels { 2.0 * SIDE + BETWEEN } else { SIDE };
        let left = (head.0 - wide / 2.0).clamp(EDGE, (width - EDGE - wide).max(EDGE));
        let lowest = (height - EDGE - SIDE).max(EDGE_TOP);
        let top = (head.1 - OVER - SIDE).clamp(EDGE_TOP, lowest);
        let square = |x: f32| Rect::new(x, top, SIDE, SIDE);
        Self {
            raise: levels.then(|| square(left)),
            raze: square(left + wide - SIDE),
            razes: true,
        }
    }

    /// What a press at `(x, y)` asks for, if it lands on a button.
    pub(crate) fn press_at(&self, x: f32, y: f32) -> Option<OwnedPress> {
        let on = |rect: Rect| rect.contains(vec2(x, y));
        if self.raise.is_some_and(on) {
            Some(OwnedPress::Open)
        } else {
            (self.razes && on(self.raze)).then_some(OwnedPress::Raze)
        }
    }

    /// The rectangles a touch neither walks nor jumps from.
    pub(crate) fn blocks(&self) -> impl Iterator<Item = Rect> + use<> {
        let raze = self.razes.then_some(self.raze);
        self.raise.into_iter().chain(raze)
    }
}

/// What the player does with what they built.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct OwnedHands {
    /// The nearest of it in reach this frame.
    pub(crate) beside: Option<Owned>,
    /// Milliseconds it has been the same one.
    pub(crate) beside_ms: f64,
    /// Where its buttons are, while they show.
    pub(crate) buttons: Option<OwnedLayout>,
    /// The dialog of its levels, while it is open.
    pub(crate) menu: Option<LevelMenu>,
    /// Milliseconds left to press again and destroy the ship.
    sure_ms: f64,
    /// Whether the player has seen what can be done with the ship, or destroyed it.
    pub(crate) ship_seen: bool,
    /// Whether the player has opened the levels of something they built.
    pub(crate) levels_seen: bool,
}

impl OwnedHands {
    /// Ages it by a frame.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) {
        self.beside_ms += elapsed_ms;
        self.sure_ms = (self.sure_ms - elapsed_ms).max(0.0);
        if let Some(menu) = self.menu.as_mut() {
            menu.advance(true, elapsed_ms);
        }
    }

    /// Takes what is in reach now; another one, or the same raised, starts over.
    pub(crate) fn come_to(&mut self, beside: Option<Owned>) {
        let id = |one: &Option<Owned>| one.as_ref().map(|one| (one.id.clone(), one.stands));
        if id(&self.beside) != id(&beside) {
            self.beside_ms = 0.0;
            self.sure_ms = 0.0;
            self.menu = None;
            self.buttons = None;
        }
        self.beside = beside;
    }

    /// Whether its buttons show over the entity called `id`.
    pub(crate) fn covers(&self, id: &str) -> bool {
        self.buttons.is_some() && self.beside.as_ref().is_some_and(|one| one.id == id)
    }

    /// How long its buttons have been up, once the player has settled beside it.
    pub(crate) fn shown_ms(&self) -> Option<f64> {
        let up = self.beside_ms - SETTLES_MS;
        (self.beside.is_some() && up >= 0.0).then_some(up)
    }
}

/// What a keyboard asks for beside something the player built.
fn owned_key(levels: bool, razes: bool) -> Option<OwnedPress> {
    if levels && controls::pressed(Action::Turn) {
        Some(OwnedPress::Open)
    } else {
        (razes && controls::pressed(Action::Raze)).then_some(OwnedPress::Raze)
    }
}

impl Game {
    /// What `entity` is in the fight and its level, 0 for the wreck of the ship.
    fn standing_of(&self, entity: &Entity) -> Option<(StructureKind, u8)> {
        if entity.type_() == CRASHED_SHIP {
            return Some((StructureKind::Ship, 0));
        }
        let cell = WorldCoord {
            x: entity.x(),
            y: entity.y(),
        };
        let one = self.combat.fight.structure_at(cell)?;
        Some((one.kind, one.level))
    }

    /// The nearest thing in reach the player built, or their ship.
    fn find_owned(&self) -> Option<Owned> {
        let feet = self.feet();
        self.entities_around(1)
            .filter_map(|entity| {
                let far = within_reach(feet, entity)?;
                let stands = self.standing_of(entity);
                let ship = matches!(stands, Some((StructureKind::Ship, _)));
                let ours = stands.is_some() || entity.is_built();
                let raisable = far <= REACH && self.kind_has_levels(stands);
                (ours && (ship || far <= REACH)).then_some(((!raisable, far), entity, stands))
            })
            .min_by(|a, b| a.0.0.cmp(&b.0.0).then(a.0.1.total_cmp(&b.0.1)))
            .map(|(_, entity, stands)| Owned {
                id: entity.id().to_owned(),
                cell: WorldCoord {
                    x: entity.x(),
                    y: entity.y(),
                },
                ground: entity.elevation(),
                blueprint: entity.type_().to_owned(),
                size: entity.size(),
                stands,
            })
    }

    /// Whether a thing standing as `stands` has levels to show.
    fn kind_has_levels(&self, stands: Option<(StructureKind, u8)>) -> bool {
        stands.is_some_and(|(kind, _)| self.combat.catalog.structure(kind).levels.len() > 1)
    }

    /// Whether `one` has levels to show.
    fn has_levels(&self, one: &Owned) -> bool {
        self.kind_has_levels(one.stands)
    }

    /// Its share of a frame: looks for what is in reach and takes what is pressed in the dialog of its levels.
    pub(crate) fn update_owned(&mut self) {
        let beside = self.find_owned().filter(|_| self.maker.is_none());
        self.combat.owned.come_to(beside);
        if self.script.is_some() {
            return;
        }
        let Some((menu, (kind, _))) = self
            .combat
            .owned
            .menu
            .zip(self.combat.owned.beside.as_ref().and_then(|one| one.stands))
        else {
            return;
        };
        let count = self.combat.catalog.structure(kind).levels.len();
        let layout = LevelsLayout::new((screen_width(), screen_height()), count);
        let press = if controls::pressed(Action::Back) {
            Some(OwnedPress::Close)
        } else if !menu.ready() {
            None
        } else if menu_key() == Some(MenuKey::Confirm) {
            Some(OwnedPress::Raise)
        } else {
            crate::game::shop::pointer_taps()
                .into_iter()
                .find_map(|(x, y)| layout.press_at(x, y))
        };
        if let Some(press) = press {
            self.combat.took_press = true;
            self.press_owned(press);
        }
    }

    /// What the presses at `taps`, or the keyboard, ask of the buttons that show.
    pub(crate) fn owned_press(
        &self,
        mut taps: impl Iterator<Item = (f32, f32)>,
    ) -> Option<OwnedPress> {
        let buttons = self.combat.owned.buttons?;
        taps.find_map(|(x, y)| buttons.press_at(x, y))
            .or_else(|| owned_key(buttons.raise.is_some(), buttons.razes))
    }

    /// Whether the buttons over what the player built are on screen.
    fn owned_shown(&self) -> bool {
        self.combat.owned.shown_ms().is_some()
            && !self.menu_open()
            && self.combat.placing.is_none()
            && self.intro.is_none()
    }

    /// Puts the buttons over what the player is beside, as `view` shows it.
    pub(crate) fn collect_owned(&mut self, view: &FrameView) {
        self.combat.owned.buttons = None;
        let Some(one) = self.combat.owned.beside.as_ref() else {
            return;
        };
        if !self.owned_shown() {
            return;
        }
        let projection = view.projection;
        let foot = player_feet(one.middle(), f64::from(one.ground), projection);
        let top = self
            .blueprint(&one.blueprint)
            .and_then(|blueprint| {
                self.atlas
                    .standing(&blueprint.asset.sprite, foot, projection.tile_width)
            })
            .map_or(foot.y, |(_, layout)| layout.y);
        let screen = (screen_width(), screen_height());
        let head = (foot.x as f32, top as f32);
        let mut buttons = OwnedLayout::over(head, self.has_levels(one), screen);
        buttons.razes = !self.guide_locks_raze(one.is_ship());
        self.combat.owned.buttons = Some(buttons);
    }

    /// Does what `press` asks with what the player is beside.
    pub(crate) fn press_owned(&mut self, press: OwnedPress) {
        let Some(one) = self.combat.owned.beside.clone() else {
            return;
        };
        match press {
            OwnedPress::Open => {
                if self.has_levels(&one) {
                    self.combat.owned.menu = Some(LevelMenu::default());
                    self.combat.owned.ship_seen |= one.is_ship();
                    self.combat.owned.levels_seen |= !one.is_ship();
                    self.audio.play(SoundEvent::InventoryOpen);
                }
            }
            OwnedPress::Close => {
                self.combat.owned.menu = None;
                self.audio.play(SoundEvent::InventoryClose);
            }
            OwnedPress::Raise => self.raise_owned(&one),
            OwnedPress::Raze if self.guide_locks_raze(one.is_ship()) => {}
            OwnedPress::Raze if one.is_ship() && self.combat.owned.sure_ms <= 0.0 => {
                self.combat.owned.sure_ms = SURE_MS;
                self.audio.play(SoundEvent::InventoryOpen);
                let icon = ToastIcon::Item(BUILD_ICON.to_owned());
                let toast = Toast::new(icon, iso::i18n::tr("ship.sure"));
                self.toasts.push(toast.warning());
            }
            OwnedPress::Raze => self.raze_owned(&one),
        }
    }

    /// Takes `one` apart into its pieces, as a harvest does, and leaves on the ground what it gives back.
    fn raze_owned(&mut self, one: &Owned) {
        let yields = if one.is_ship() {
            self.scrap_of(one)
        } else {
            let rule = self.items.harvest_rule(&one.blueprint);
            rule.map_or_else(Vec::<HarvestYield>::new, |rule| rule.yields.clone())
        };
        let target = HarvestTarget {
            id: one.id.clone(),
            blueprint: one.blueprint.clone(),
            anchor: one.cell,
            elevation: one.ground,
            nearest: one.cell,
            gap: 0.0,
            in_reach: true,
        };
        if self.fell(&target, &yields).is_none() {
            return;
        }
        self.combat.owned.ship_seen |= one.is_ship();
        self.audio.play(SoundEvent::HarvestFell);
    }

    /// Takes `one` to its next level, if there is one and the player can pay for it.
    fn raise_owned(&mut self, one: &Owned) {
        let Some(((kind, level), cost)) = one.stands.zip(self.raise_cost(one)) else {
            let _ = self.refuse_build("build.top");
            return;
        };
        if !affords(&self.carried.inventory, &cost) {
            let _ = self.refuse_build("build.short");
            return;
        }
        let raised = if level == 0 {
            self.pay_level(kind, 1) && self.raise_wreck(one)
        } else {
            self.raise_structure(kind, one.cell)
        };
        if raised {
            self.combat.owned.menu = None;
            self.celebrate_build();
        }
    }

    /// What the next level of `one` costs the player now, if there is one.
    fn raise_cost(&self, one: &Owned) -> Option<Vec<Cost>> {
        let (kind, level) = one.stands?;
        let next = self.combat.catalog.level(kind, level + 1)?;
        Some(price_of(&next.cost, self.builds_cheap()))
    }

    /// Paints the buttons over what the player is beside.
    pub(super) fn draw_owned(&self, skin: &crate::ui::ClaySkin) {
        let hands = &self.combat.owned;
        let (Some(buttons), Some(one), Some(shown)) =
            (hands.buttons, hands.beside.as_ref(), hands.shown_ms())
        else {
            return;
        };
        let cost = self.raise_cost(one);
        let ready = cost.map_or(0, |cost| times_affordable(&self.carried.inventory, &cost));
        crate::ui::draw_owned(skin, &buttons, (ready.min(1), shown));
    }

    /// Paints the dialog of the levels of what the player is beside, while it is open.
    pub(super) fn draw_levels(&self, skin: &crate::ui::ClaySkin) {
        let hands = &self.combat.owned;
        let (Some(_), Some((kind, level))) =
            (hands.menu, hands.beside.as_ref().and_then(|one| one.stands))
        else {
            return;
        };
        let purse = (&self.carried.inventory, self.builds_cheap());
        let cards = level_cards((kind, level), &self.combat.catalog, purse, |id| {
            self.blueprint(id)
                .map(|blueprint| blueprint.asset.sprite.clone())
        });
        let layout = LevelsLayout::new((screen_width(), screen_height()), cards.len());
        let title = iso::i18n::tr(&format!("structure.{}.name", kind.key()));
        crate::ui::draw_levels(skin, &self.atlas, (&title, &cards), &layout);
    }
}

#[cfg(test)]
#[path = "owned.test.rs"]
mod tests;
