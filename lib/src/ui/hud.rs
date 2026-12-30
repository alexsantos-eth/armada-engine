use std::collections::HashMap;

use iso::services::SoundEvent;
use macroquad::prelude::{Touch, TouchPhase};

use super::clock::DialView;
use super::frame::{UiFrame, UiGain};
use super::layout::HudLayout;
use super::minimap::MinimapView;
use super::motion;
use super::pack::{PackHit, PackLayout, PackTab};

/// What the warning bubble says.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum BubbleContent {
    Warning(String),
}

/// The warning bubble on screen and how long it has been up.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Bubble {
    pub(crate) content: BubbleContent,
    pub(crate) age_ms: f64,
}

/// A gain on its way to slot `slot`, thrown from `from` (screen pixels).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Flight {
    pub(crate) item: String,
    pub(crate) amount: u32,
    pub(crate) from: (f32, f32),
    pub(crate) slot: usize,
    pub(crate) age_ms: f64,
}

impl Flight {
    /// The screen point the flight animates to: the backpack icon when the inventory is the folded mobile one.
    pub(crate) fn destination(&self, layout: &HudLayout) -> Option<(f32, f32)> {
        if let Some(rect) = layout.backpack {
            return Some((rect.x + rect.w / 2.0, rect.y + rect.h / 2.0));
        }
        layout
            .slots
            .get(self.slot)
            .map(|rect| (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0))
    }
}

/// Everything the native HUD animates.
#[derive(Debug, Default)]
pub(crate) struct ClayHud {
    pub(crate) bubble: Option<Bubble>,
    pub(crate) flights: Vec<Flight>,
    bumps: HashMap<usize, f64>,
    in_air: HashMap<usize, u32>,
    note: Option<String>,
    /// Time since the HUD started, for looping animations.
    pub(crate) clock_ms: f64,
    /// Whether the action button is held this frame.
    pub(crate) held: bool,
    /// Whether the backpack has unfolded the mobile inventory.
    pub(crate) inventory_open: bool,
    /// The list the mobile inventory is showing.
    pub(crate) pack_tab: PackTab,
    /// The slot of the backpack whose item the info card tells about.
    pub(crate) picked: Option<usize>,
    /// Whether a menu other than the pack is open: the rest of the HUD steps aside for it.
    pub(crate) menu_up: bool,
    /// Whether the minimap is on screen. It is not a menu (the game goes on under it) but never shows next to one.
    pub(crate) minimap_open: bool,
    /// The terrain the minimap shows.
    pub(crate) minimap: MinimapView,
    /// Whether the player has yet to build the compass: its button and the minimap stay away.
    pub(crate) lacks_compass: bool,
    /// Whether the player has yet to build the clock: its button and the dial stay away.
    pub(crate) lacks_clock: bool,
    /// Whether the day dial is on screen. Like the minimap it is no menu, and never shows next to one.
    pub(crate) clock_open: bool,
    /// The sky the day dial shows.
    pub(crate) dial: DialView,
    /// How many things can be built the player has not seen, and how long the backpack has shaken for them.
    pub(crate) news: (usize, Option<f64>),
    /// How long the backpack has shaken because a pick-up did not fit.
    full_ms: Option<f64>,
}

impl ClayHud {
    /// Shakes the backpack for a pick-up that did not fit; tells whether it began (not while it still shakes).
    pub(crate) fn shake_full(&mut self) -> bool {
        let idle = self.full_shaking().is_none();
        if idle {
            self.full_ms = Some(0.0);
        }
        idle
    }

    /// How long the backpack has been shaking for a full inventory, while it does.
    pub(crate) fn full_shaking(&self) -> Option<f64> {
        self.full_ms
    }

    /// Opens or closes the inventory panel from its key and returns the sound.
    pub(crate) fn toggle_inventory(&mut self) -> SoundEvent {
        self.inventory_open = !self.inventory_open;
        self.picked = None;
        if self.inventory_open {
            self.pack_tab = PackTab::Items;
            SoundEvent::InventoryOpen
        } else {
            SoundEvent::InventoryClose
        }
    }

    /// Opens the panel on what can be built and returns the sound.
    pub(crate) fn open_builds(&mut self) -> SoundEvent {
        self.inventory_open = true;
        self.pack_tab = PackTab::Build;
        SoundEvent::InventoryOpen
    }

    /// Shows or hides the minimap from its key or the compass and returns the sound.
    pub(crate) fn toggle_minimap(&mut self) -> SoundEvent {
        self.minimap_open = !self.minimap_open;
        if self.minimap_open {
            SoundEvent::InventoryOpen
        } else {
            SoundEvent::InventoryClose
        }
    }

    /// Toggles the minimap when a press of this frame landed on the compass.
    pub(crate) fn update_minimap(
        &mut self,
        layout: &HudLayout,
        touches: &[Touch],
    ) -> Option<SoundEvent> {
        touches
            .iter()
            .any(|touch| {
                touch.phase == TouchPhase::Started
                    && layout.compass_hit(touch.position.x, touch.position.y)
            })
            .then(|| self.toggle_minimap())
            .filter(|_| !self.lacks_compass)
    }

    /// Shows or hides the day dial from its key or the clock button and returns the sound.
    pub(crate) fn toggle_clock(&mut self) -> SoundEvent {
        self.clock_open = !self.clock_open;
        if self.clock_open {
            SoundEvent::InventoryOpen
        } else {
            SoundEvent::InventoryClose
        }
    }

    /// Toggles the day dial when a press of this frame landed on the clock button.
    pub(crate) fn update_clock(
        &mut self,
        layout: &HudLayout,
        touches: &[Touch],
    ) -> Option<SoundEvent> {
        touches
            .iter()
            .any(|touch| {
                touch.phase == TouchPhase::Started
                    && layout.clock_hit(touch.position.x, touch.position.y)
            })
            .then(|| self.toggle_clock())
            .filter(|_| !self.lacks_clock)
    }

    /// Keeps one menu on screen: the shop, the upgrades and the editor's menu close the inventory panel.
    pub(crate) fn keep_one_menu(&mut self, shop_open: bool, editor_open: bool) {
        if shop_open || editor_open {
            self.inventory_open = false;
        }
        if shop_open || editor_open || self.inventory_open {
            self.minimap_open = false;
            self.clock_open = false;
        }
    }

    /// Closes the panel if it is open (Escape) and returns the sound.
    pub(crate) fn close_inventory(&mut self) -> Option<SoundEvent> {
        self.picked = None;
        std::mem::take(&mut self.inventory_open).then_some(SoundEvent::InventoryClose)
    }

    /// Drives the mobile inventory with the new presses of this frame and returns the sound.
    pub(crate) fn update_inventory(
        &mut self,
        layout: &HudLayout,
        pack: &PackLayout,
        touches: &[Touch],
    ) -> Option<SoundEvent> {
        for touch in touches
            .iter()
            .filter(|touch| touch.phase == TouchPhase::Started)
        {
            let (x, y) = (touch.position.x, touch.position.y);
            if !self.inventory_open {
                if layout.backpack_hit(x, y) {
                    self.inventory_open = true;
                    self.pack_tab = PackTab::Items;
                    return Some(SoundEvent::InventoryOpen);
                }
                continue;
            }
            match pack.hit(x, y) {
                PackHit::Tab(tab) => {
                    self.pack_tab = tab;
                    self.picked = None;
                }
                PackHit::Close | PackHit::Outside => {
                    self.inventory_open = false;
                    self.picked = None;
                    return Some(SoundEvent::InventoryClose);
                }
                PackHit::Panel => {
                    if self.pack_tab == PackTab::Items
                        && let Some(slot) = pack.slot_at(x, y)
                    {
                        self.picked = (self.picked != Some(slot)).then_some(slot);
                    }
                }
            }
        }
        None
    }

    /// Takes this frame's HUD state and pick-ups on a screen of `size`: each gain starts a flight to the slot.
    pub(crate) fn apply(&mut self, frame: &UiFrame, gains: &[UiGain], size: (f32, f32)) {
        for gain in gains {
            let from = (gain.x * size.0, gain.y * size.1);
            *self.in_air.entry(gain.slot).or_default() += gain.amount;
            self.flights.push(Flight {
                item: gain.item.clone(),
                amount: gain.amount,
                from,
                slot: gain.slot,
                age_ms: 0.0,
            });
        }
        if frame.note != self.note {
            if let Some(text) = &frame.note {
                self.bubble = Some(Bubble {
                    content: BubbleContent::Warning(text.clone()),
                    age_ms: 0.0,
                });
            }
            self.note.clone_from(&frame.note);
        }
    }

    /// Ages everything by `elapsed_ms`: landed flights hand their count to the slot and bump it, and a bubble.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) {
        self.clock_ms += elapsed_ms;
        self.full_ms = self
            .full_ms
            .map(|age| age + elapsed_ms)
            .filter(|age| *age < crate::combat::SHAKE_MS);
        if let Some(bubble) = self.bubble.as_mut() {
            bubble.age_ms += elapsed_ms;
            if motion::bubble_done(bubble.age_ms) {
                self.bubble = None;
            }
        }
        for age in self.bumps.values_mut() {
            *age += elapsed_ms;
        }
        self.bumps.retain(|_, age| *age < motion::BUMP_MS);
        self.flights.retain_mut(|flight| {
            flight.age_ms += elapsed_ms;
            let done = flight.age_ms >= motion::FLY_MS;
            if done {
                if let Some(left) = self.in_air.get_mut(&flight.slot) {
                    *left = left.saturating_sub(flight.amount);
                    if *left == 0 {
                        self.in_air.remove(&flight.slot);
                    }
                }
                self.bumps.insert(flight.slot, 0.0);
            }
            !done
        });
    }

    /// The count a slot shows: what it holds minus what is still flying to it.
    pub(crate) fn shown_count(&self, slot: usize, count: u32) -> u32 {
        count.saturating_sub(self.in_air.get(&slot).copied().unwrap_or(0))
    }

    /// How long slot `slot` has been bumping, if it is.
    pub(crate) fn bump_age(&self, slot: usize) -> Option<f64> {
        self.bumps.get(&slot).copied()
    }
}

#[cfg(test)]
#[path = "hud.test.rs"]
mod tests;
