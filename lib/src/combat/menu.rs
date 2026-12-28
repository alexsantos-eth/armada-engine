use iso::combat::{UPGRADE_MAX, Upgrade};
use macroquad::math::{Rect, vec2};

use super::build::Price;

/// The panel's widest side and the gap kept to the screen's edges.
const PANEL_MAX_WIDTH: f32 = 460.0;
const SCREEN_MARGIN: f32 = 16.0;
/// Space around everything inside the panel, and the gap between two cards.
const PAD: f32 = 18.0;
const GAP: f32 = 10.0;
/// The title's height and a card's.
const TITLE_HEIGHT: f32 = 54.0;
const CARD_HEIGHT: f32 = 92.0;
/// Real milliseconds the menu waits before it takes a press, so a finger already coming down picks nothing.
pub(crate) const GUARD_MS: f64 = 380.0;

/// The picture of an upgrade: an item's icon or a sprite of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CardIcon {
    Item(&'static str),
    Sprite(&'static str),
}

/// One upgrade offered.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Card {
    pub(crate) icon: CardIcon,
    pub(crate) name: String,
    pub(crate) about: String,
    /// The rank it would reach, as the card says it.
    pub(crate) rank: String,
    /// The items it costs or gives.
    pub(crate) prices: Vec<Price>,
    /// Whether it can be taken.
    pub(crate) ready: bool,
}

/// The state of the upgrade menu.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LevelMenu {
    /// The card the keyboard is on.
    pub(crate) cursor: usize,
    /// Real milliseconds it has been open.
    pub(crate) age_ms: f64,
}

/// What a key does to the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuKey {
    Up,
    Down,
    Confirm,
    /// Picks the card of this number, from 0.
    Card(usize),
}

impl LevelMenu {
    /// Ages the menu while it is open; closed, it starts over.
    pub(crate) fn advance(&mut self, open: bool, elapsed_ms: f64) {
        if open {
            self.age_ms += elapsed_ms;
        } else {
            *self = Self::default();
        }
    }

    /// Whether it takes presses already.
    pub(crate) fn ready(&self) -> bool {
        self.age_ms >= GUARD_MS
    }

    /// Takes a key over `count` cards; tells the card it picks, if any.
    pub(crate) fn press(&mut self, key: MenuKey, count: usize) -> Option<usize> {
        if count == 0 {
            return None;
        }
        match key {
            MenuKey::Up => self.cursor = (self.cursor + count - 1) % count,
            MenuKey::Down => self.cursor = (self.cursor + 1) % count,
            MenuKey::Confirm => return Some(self.cursor.min(count - 1)),
            MenuKey::Card(index) => return (index < count).then_some(index),
        }
        None
    }
}

/// The picture of each upgrade.
pub(crate) const fn icon_of(upgrade: Upgrade) -> CardIcon {
    match upgrade {
        Upgrade::Sling => CardIcon::Item("stone"),
        Upgrade::Orbit => CardIcon::Item("ember"),
        Upgrade::Flame => CardIcon::Sprite("/assets/building/block_campfire.png"),
        Upgrade::Might => CardIcon::Item("flint_axe"),
        Upgrade::Haste => CardIcon::Item("leaf"),
        Upgrade::Vigor => CardIcon::Item("mushroom"),
        Upgrade::Bark => CardIcon::Item("wood"),
        Upgrade::Reach => CardIcon::Item("copper_hook"),
        Upgrade::Mason => CardIcon::Item(super::build::BUILD_ICON),
        Upgrade::Eye => CardIcon::Item("horn"),
        Upgrade::Thorns => CardIcon::Item("bone"),
        Upgrade::Storm => CardIcon::Item("amber"),
        Upgrade::Trail => CardIcon::Item("thruster"),
        Upgrade::Toxin => CardIcon::Item("moss_core"),
        Upgrade::Stun => CardIcon::Item("mason_hammer"),
    }
}

/// The card of `upgrade` for a player who has it at `rank`.
pub(crate) fn card_of(upgrade: Upgrade, rank: u8) -> Card {
    let key = upgrade.key();
    let rank = if rank == 0 {
        iso::i18n::tr("combat.new")
    } else {
        iso::i18n::tr_with(
            "combat.rank",
            &[
                ("rank", &(rank + 1).to_string()),
                ("max", &UPGRADE_MAX.to_string()),
            ],
        )
    };
    Card {
        icon: icon_of(upgrade),
        name: iso::i18n::tr(&format!("upgrade.{key}.name")),
        about: iso::i18n::tr(&format!("upgrade.{key}.about")),
        rank,
        prices: Vec::new(),
        ready: true,
    }
}

/// The menu's rectangles.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MenuLayout {
    pub(crate) panel: Rect,
    pub(crate) title: Rect,
    pub(crate) cards: Vec<Rect>,
}

impl MenuLayout {
    /// The layout of `count` cards in the middle of a `width` × `height` screen.
    pub(crate) fn new(width: f32, height: f32, count: usize) -> Self {
        Self::of_cards((width, height), count, CARD_HEIGHT)
    }

    /// The same with cards up to `tallest` high.
    pub(crate) fn of_cards((width, height): (f32, f32), count: usize, tallest: f32) -> Self {
        let wide = (width - 2.0 * SCREEN_MARGIN).clamp(240.0, PANEL_MAX_WIDTH);
        let rows = count.max(1) as f32;
        let room = height - 2.0 * SCREEN_MARGIN - 2.0 * PAD - TITLE_HEIGHT - rows * GAP;
        let card = (room / rows).clamp(52.0, tallest);
        let tall = 2.0 * PAD + TITLE_HEIGHT + rows * (card + GAP);
        let panel = Rect::new(
            (width - wide) / 2.0,
            ((height - tall) / 2.0).max(0.0),
            wide,
            tall,
        );
        let inner = wide - 2.0 * PAD;
        let left = panel.x + PAD;
        let title = Rect::new(left, panel.y + PAD, inner, TITLE_HEIGHT);
        let cards = (0..count)
            .map(|index| {
                let top = title.y + title.h + GAP + index as f32 * (card + GAP);
                Rect::new(left, top, inner, card)
            })
            .collect();
        Self {
            panel,
            title,
            cards,
        }
    }

    /// The card under the point `(x, y)`, if there is one.
    pub(crate) fn hit(&self, x: f32, y: f32) -> Option<usize> {
        self.cards.iter().position(|card| card.contains(vec2(x, y)))
    }
}

#[cfg(test)]
#[path = "menu.test.rs"]
mod tests;
