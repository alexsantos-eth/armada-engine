use iso::combat::{CombatCatalog, StructureKind, StructureLevel, price_of};
use iso::inventory::Inventory;
use macroquad::math::{Rect, vec2};

use super::build::{Price, prices};
use super::owned::OwnedPress;

/// The widest a column of the dialog gets, the gap between two and the space round everything.
const COLUMN_MAX: f32 = 176.0;
const GAP: f32 = 8.0;
const PAD: f32 = 16.0;
/// The gap kept to the screen's edges.
const MARGIN: f32 = 14.0;
/// The heights of the title, of the button that raises it, and of the tallest and shortest column.
const TITLE: f32 = 42.0;
const BUTTON: f32 = 50.0;
const TALLEST: f32 = 316.0;
const SHORTEST: f32 = 180.0;
/// The widest the button that raises it gets, and the side of the one that closes the dialog.
const BUTTON_WIDE: f32 = 240.0;
const CLOSE: f32 = 40.0;
/// The most lines a level says about itself.
const TRAITS: usize = 4;

/// Where a level is for something the player built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LevelState {
    /// It has been through it, or is on it.
    Had,
    /// It is the one it can be raised to.
    Next,
    /// It comes later.
    Later,
}

/// One level as the dialog shows it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelCard {
    pub(crate) sprite: String,
    pub(crate) name: String,
    /// What it is good for, a line each.
    pub(crate) traits: Vec<String>,
    /// What going up to it costs.
    pub(crate) prices: Vec<Price>,
    pub(crate) state: LevelState,
}

/// `value` as short as it can be written.
fn short(value: f64) -> String {
    format!("{}", (value * 10.0).round() / 10.0)
}

/// What `stats` say of level `level` of `kind`, the most telling first.
fn traits_of(kind: StructureKind, level: u8, stats: &StructureLevel) -> Vec<String> {
    let line = |key: &str| iso::i18n::tr(&format!("levels.{key}"));
    let told = |key: &str, amount: String| {
        iso::i18n::tr_with(&format!("levels.{key}"), &[("amount", &amount)])
    };
    let health = told("health", short(stats.health));
    if kind == StructureKind::Ship {
        return vec![iso::i18n::tr(&format!("ship.mend_{level}")), health];
    }
    let mut traits = vec![health];
    let mut tell = |tells: bool, text: String| {
        if tells {
            traits.push(text);
        }
    };
    let camp = kind == StructureKind::Camp;
    let reaches = kind != StructureKind::Mine && (stats.damage > 0.0 || stats.slow > 0.0);
    tell(camp, told("helpers", level.to_string()));
    tell(stats.damage > 0.0, told("damage", short(stats.damage)));
    tell(stats.slow > 0.0, told("slow", short(stats.slow * 100.0)));
    tell(stats.thorns > 0.0, told("thorns", short(stats.thorns)));
    tell(stats.chain > 0, told("chain", stats.chain.to_string()));
    tell(stats.burn > 0.0, line("burn"));
    tell(stats.venom > 0.0, line("venom"));
    tell(stats.daze > 0, line("daze"));
    tell(stats.mend > 0.0, line("mend"));
    tell(stats.splash > 0.0, line("splash"));
    tell(reaches, told("range", short(stats.range)));
    traits.truncate(TRAITS);
    traits
}

/// Every level of `kind` for one that is at `level`, with what each costs who carries `inventory`.
pub(crate) fn level_cards(
    (kind, level): (StructureKind, u8),
    catalog: &CombatCatalog,
    (inventory, cheap): (&Inventory, bool),
    sprite_of: impl Fn(&str) -> Option<String>,
) -> Vec<LevelCard> {
    let levels = catalog.structure(kind).levels.iter();
    levels
        .zip(1..)
        .map(|(stats, number)| LevelCard {
            sprite: sprite_of(&stats.blueprint).unwrap_or_default(),
            name: iso::i18n::tr_with("levels.level", &[("level", &number.to_string())]),
            traits: traits_of(kind, number, stats),
            prices: prices(price_of(&stats.cost, cheap), inventory),
            state: match number {
                _ if number <= level => LevelState::Had,
                _ if number == level + 1 => LevelState::Next,
                _ => LevelState::Later,
            },
        })
        .collect()
}

/// The rectangles of the dialog.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LevelsLayout {
    pub(crate) panel: Rect,
    pub(crate) title: Rect,
    pub(crate) columns: Vec<Rect>,
    pub(crate) raise: Rect,
    pub(crate) close: Rect,
}

impl LevelsLayout {
    /// The dialog of `count` levels in the middle of a `width` × `height` screen.
    pub(crate) fn new((width, height): (f32, f32), count: usize) -> Self {
        let many = count.max(1) as f32;
        let gaps = GAP * (many - 1.0);
        let room = width - 2.0 * (MARGIN + PAD) - gaps;
        let column = (room / many).min(COLUMN_MAX);
        let inner = column * many + gaps;
        let around = 2.0 * PAD + TITLE + BUTTON + 2.0 * GAP;
        let tall = (height - 2.0 * MARGIN - around).clamp(SHORTEST, TALLEST);
        let (wide, high) = (inner + 2.0 * PAD, tall + around);
        let panel = Rect::new((width - wide) / 2.0, (height - high) / 2.0, wide, high);
        let title = Rect::new(panel.x + PAD, panel.y + PAD, inner, TITLE);
        let top = title.bottom() + GAP;
        let columns = (0..count)
            .map(|index| {
                let left = title.x + index as f32 * (column + GAP);
                Rect::new(left, top, column, tall)
            })
            .collect();
        let button = inner.min(BUTTON_WIDE);
        Self {
            panel,
            title,
            columns,
            raise: Rect::new(
                panel.x + (wide - button) / 2.0,
                top + tall + GAP,
                button,
                BUTTON,
            ),
            close: Rect::new(title.right() - CLOSE, title.y, CLOSE, CLOSE),
        }
    }

    /// What a press at `(x, y)` asks for; outside the panel it closes.
    pub(crate) fn press_at(&self, x: f32, y: f32) -> Option<OwnedPress> {
        let at = vec2(x, y);
        if self.close.contains(at) || !self.panel.contains(at) {
            return Some(OwnedPress::Close);
        }
        self.raise.contains(at).then_some(OwnedPress::Raise)
    }
}

#[cfg(test)]
#[path = "levels.test.rs"]
mod tests;
