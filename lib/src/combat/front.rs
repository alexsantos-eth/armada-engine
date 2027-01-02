use iso::combat::{Combat, CombatCatalog};
use iso::player::DustShape;
use iso::projection::GridPoint;
use iso::services::SoundEvent;

use super::bars::Bar;
use super::build::Shelf;
use super::feeling::Feeling;
use super::fx::Fx;
use super::helper_view::HelperViews;
use super::jolts::Jolts;
use super::menu::LevelMenu;
use super::news::BuildNews;
use super::numbers::{Floating, Numbers};
use super::owned::OwnedHands;
use super::placing::Placing;
use super::raider_view::RaiderViews;
use super::toss::Toss;
use super::turret::Turrets;

/// Real milliseconds the experience bar stays up after the last spark, out of a raid.
const XP_SHOWN_MS: f64 = 4000.0;

/// A burst of clay chips due where something was hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Chip {
    pub(crate) at: GridPoint,
    pub(crate) level: f64,
    pub(crate) shape: DustShape,
}

/// The fight as the client holds it: its rules, its state and what only the screen needs.
pub(crate) struct Front {
    /// What raiders and structures are (`data/combat.json`).
    pub(crate) catalog: CombatCatalog,
    pub(crate) fight: Combat,
    /// Whether raids come at all: not in the editor nor in a scripted scene that asks for none.
    pub(crate) live: bool,
    pub(crate) views: RaiderViews,
    /// The raiders just hit, white and shaking.
    pub(crate) jolts: Jolts,
    /// The damage in the air over them, and how it is laid out this frame.
    pub(crate) numbers: Numbers,
    pub(crate) floating: Vec<Floating>,
    pub(crate) helpers: HelperViews,
    /// What the fight throws into the air.
    pub(crate) fx: Fx,
    /// The throw the player is in the middle of.
    pub(crate) toss: Toss,
    /// Where the towers that aim are looking.
    pub(crate) turrets: Turrets,
    /// The structure the player is choosing a place for.
    pub(crate) placing: Option<Placing>,
    /// The shelf of the build list that is open.
    pub(crate) shelf: Shelf,
    /// What the player can build and has not seen yet.
    pub(crate) news: BuildNews,
    /// Whether a scripted run holds the button that builds.
    pub(crate) scripted_hold: bool,
    /// What the player does with what they built and stand beside.
    pub(crate) owned: OwnedHands,
    /// The upgrade menu a new level opens.
    pub(crate) menu: LevelMenu,
    /// The health bars of this frame, gathered while the figures are laid out.
    pub(crate) bars: Vec<Bar>,
    /// How what ails the player feels through the camera.
    pub(crate) feeling: Feeling,
    /// The chips due, gathered from the last ticks.
    pub(crate) chips: Vec<Chip>,
    /// The upgrade a scripted run picks, if it asked for one.
    pub(crate) scripted_choice: Option<usize>,
    /// Whether the press of this frame already picked an upgrade, so nothing under the menu takes it too.
    pub(crate) took_press: bool,
    /// How long the experience bar still stays up.
    xp_ms: f64,
    /// The sounds already played for this frame's ticks, so a crowd hit at once sounds once.
    heard: Vec<SoundEvent>,
}

impl Front {
    /// The fight as it stands at boot.
    pub(crate) fn new(catalog: CombatCatalog, fight: Combat, live: bool) -> Self {
        Self {
            catalog,
            fight,
            live,
            views: RaiderViews::default(),
            jolts: Jolts::default(),
            numbers: Numbers::default(),
            floating: Vec::new(),
            helpers: HelperViews::default(),
            fx: Fx::default(),
            toss: Toss::default(),
            turrets: Turrets::default(),
            placing: None,
            shelf: Shelf::default(),
            news: BuildNews::default(),
            scripted_hold: false,
            owned: OwnedHands::default(),
            menu: LevelMenu::default(),
            bars: Vec::new(),
            feeling: Feeling::default(),
            chips: Vec::new(),
            scripted_choice: None,
            took_press: false,
            xp_ms: 0.0,
            heard: Vec::new(),
        }
    }

    /// Whether the player has an upgrade to pick: the fight waits for it.
    pub(crate) fn choosing(&self) -> bool {
        self.live && self.fight.hero.is_choosing()
    }

    /// Keeps the experience bar up for a while.
    pub(crate) fn show_xp(&mut self) {
        self.xp_ms = XP_SHOWN_MS;
    }

    /// Whether the experience bar is on screen: in a raid and for a moment after a spark.
    pub(crate) fn xp_shown(&self) -> bool {
        self.live && (self.fight.raids.raging() || self.xp_ms > 0.0)
    }

    /// Ages what is on screen by a frame.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) {
        self.xp_ms = (self.xp_ms - elapsed_ms).max(0.0);
        self.fx.advance(elapsed_ms);
        self.jolts.advance(elapsed_ms);
        self.numbers.advance(elapsed_ms);
        self.toss.advance(elapsed_ms);
        self.turrets.advance(self.fight.structures(), elapsed_ms);
        self.owned.advance(elapsed_ms);
        self.heard.clear();
        self.took_press = false;
    }

    /// Whether `event` has not sounded yet this frame.
    pub(crate) fn first_heard(&mut self, event: SoundEvent) -> bool {
        let new = !self.heard.contains(&event);
        if new {
            self.heard.push(event);
        }
        new
    }
}

#[cfg(test)]
#[path = "front.test.rs"]
mod tests;
