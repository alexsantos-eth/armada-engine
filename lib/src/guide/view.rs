use iso::combat::{StructureKind, affords};
use iso::economy::{MerchantKind, next_goal};
use iso::entities::Entity;
use iso::entities::crash_site::CRASHED_SHIP;
use iso::guide::{Guide, GuideFacts, GuideStep, Lessons, saved_guide};
use iso::items::ToolKind;
use iso::projection::{GridPoint, ProjectionConfig, project_block};
use iso::services::{AudioService, SoundEvent};
use macroquad::math::{Rect, vec2};
use macroquad::prelude::{screen_height, screen_width};

use crate::game::Game;
use crate::shop::{MarketMark, SHIP_PIECE, mark_side, merchant_piece};
use crate::ui::{GuideChip, Toast, ToastIcon};

/// Chunks around the player where what a step points to is looked for.
const LOOKS: i32 = 3;
/// Real milliseconds between two looks for it.
const LOOK_MS: f64 = 700.0;
/// Pixels from the edges of the screen a mark stops at when what it points to is out of it.
const EDGE: f32 = 40.0;
/// The same from the top, under the buttons of the corners.
const EDGE_TOP: f32 = 96.0;
/// Blocks over the ground a mark floats at.
const MARK_LIFT: f64 = 1.6;

/// What a step of the guide leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Goal {
    Ship,
    Merchant(MerchantKind),
}

/// The guide of the first steps: where the player is in it and what only the screen needs.
#[derive(Clone, Debug)]
pub(crate) struct GuideView {
    pub(crate) guide: Guide,
    /// Real milliseconds its step has been on screen.
    age_ms: f64,
    /// Real milliseconds until it looks again for what the step leads to, and where that is.
    look_ms: f64,
    found: Option<(GridPoint, i32)>,
    /// Who shows the player where to touch.
    pub(crate) coach: super::coach::Coach,
}

impl GuideView {
    /// The view of `guide`, just opened.
    pub(crate) fn new(guide: Guide) -> Self {
        Self {
            guide,
            age_ms: 0.0,
            look_ms: 0.0,
            found: None,
            coach: super::coach::Coach::default(),
        }
    }

    /// Starts the current step over on screen.
    const fn turn(&mut self) {
        self.age_ms = 0.0;
        self.look_ms = 0.0;
        self.found = None;
    }
}

/// The guide a game opens with: none for whoever already played without it or when `skips`.
pub(crate) fn opening(saved: Option<&serde_json::Value>, skips: bool) -> Guide {
    match saved {
        _ if skips => Guide {
            lessons: Lessons::ALL,
            ..Guide::over()
        },
        Some(systems) => saved_guide(systems).unwrap_or_else(Guide::over),
        None => Guide::landing(),
    }
}

/// What `step` leads to, if it is something that stands in the world.
pub(crate) const fn goal_of(step: GuideStep) -> Option<Goal> {
    match step {
        GuideStep::Ship => Some(Goal::Ship),
        GuideStep::Sell => Some(Goal::Merchant(MerchantKind::Market)),
        GuideStep::Tool => Some(Goal::Merchant(MerchantKind::Smithy)),
        GuideStep::Clock
        | GuideStep::Pickaxe
        | GuideStep::Stone
        | GuideStep::Compass
        | GuideStep::Gather
        | GuideStep::Build
        | GuideStep::Raid => None,
    }
}

/// The item whose picture goes with `step`.
const fn icon_of(step: GuideStep) -> &'static str {
    match step {
        GuideStep::Ship => "aileron",
        GuideStep::Sell => "mushroom",
        GuideStep::Tool => "flint_axe",
        GuideStep::Clock => "clock",
        GuideStep::Pickaxe => "stone_pickaxe",
        GuideStep::Stone => "stone",
        GuideStep::Compass => "compass",
        GuideStep::Gather => "wood",
        GuideStep::Build => crate::combat::BUILD_ICON,
        GuideStep::Raid => "bone",
    }
}

/// Where the mark of `target` goes: over it, or at the edge of `room` on the way there when it is outside.
pub(crate) fn edge_point(room: Rect, target: (f32, f32)) -> (f32, f32) {
    if room.contains(vec2(target.0, target.1)) {
        return target;
    }
    let middle = room.center();
    let way = (target.0 - middle.x, target.1 - middle.y);
    let share = |long: f32, half: f32| {
        if long.abs() < 1e-3 {
            f32::INFINITY
        } else {
            half / long.abs()
        }
    };
    let reach = share(way.0, room.w / 2.0).min(share(way.1, room.h / 2.0));
    (middle.x + way.0 * reach, middle.y + way.1 * reach)
}

impl Game {
    /// Whether the player carries the stone a compass takes.
    fn quarried(&self) -> bool {
        let stone = self.building.entry("compass").map_or(0, |(_, entry)| {
            entry
                .cost
                .iter()
                .filter(|cost| cost.item == "stone")
                .map(|cost| cost.amount)
                .sum()
        });
        self.carried.inventory.count("stone") >= stone
    }

    /// What the player has done of what the guide teaches.
    fn guide_facts(&self) -> GuideFacts {
        let goal = next_goal(&self.economy, &self.market, &self.carried);
        let fight = &self.combat.fight;
        let first = self.combat.catalog.level(StructureKind::DartTower, 1);
        GuideFacts {
            ship_seen: self.combat.owned.ship_seen,
            rich: goal.is_none_or(|goal| self.wallet.coins() >= u64::from(goal.coins)),
            tooled: self
                .carried
                .toolbelt
                .best(ToolKind::Axe, &self.items)
                .is_some(),
            clocked: self.carried.toolbelt.count("clock") > 0,
            picked: self
                .carried
                .toolbelt
                .best(ToolKind::Pickaxe, &self.items)
                .is_some(),
            quarried: self.quarried(),
            compassed: self.carried.toolbelt.count("compass") > 0,
            stocked: first.is_some_and(|level| affords(&self.carried.inventory, &level.cost)),
            built: !fight.structures().is_empty(),
            held: fight.raids.wave > 1,
        }
    }

    /// The guide's share of a frame: goes on with what the player did and looks for where they go next.
    pub(crate) fn update_guide(&mut self, frame_ms: f64) {
        let Some(step) = self.guide.guide.step else {
            return;
        };
        if self.menu_open() || self.intro.is_some() || self.mode_choice.is_some() {
            return;
        }
        let facts = self.guide_facts();
        if self.guide.guide.follow(facts) {
            self.guide.turn();
            self.audio.play(SoundEvent::Upgrade);
            self.unsaved_changes = true;
            if self.guide.guide.step.is_none() {
                let icon = ToastIcon::Item(icon_of(step).to_owned());
                let text = iso::i18n::tr("guide.done");
                self.toasts.push(Toast::new(icon, text));
                self.mode_choice = Some(crate::game::mode_choice::ModeChoice::paused());
            }
            return;
        }
        self.guide.age_ms += frame_ms;
        self.guide.look_ms -= frame_ms;
        if self.guide.look_ms <= 0.0 {
            self.guide.look_ms = LOOK_MS;
            self.guide.found = goal_of(step).and_then(|goal| self.find_goal(goal));
        }
    }

    /// Whether an entity of `blueprint` is what the guide leads to now.
    pub(crate) fn guides_to(&self, blueprint: &str) -> bool {
        self.guide
            .guide
            .step
            .and_then(goal_of)
            .is_some_and(|goal| self.is_goal(goal, blueprint))
    }

    /// Whether `goal` is what an entity of `blueprint` is.
    fn is_goal(&self, goal: Goal, blueprint: &str) -> bool {
        match goal {
            Goal::Ship => blueprint == CRASHED_SHIP,
            Goal::Merchant(kind) => self.economy.merchant_kind(blueprint) == Some(kind),
        }
    }

    /// The middle and the ground of the nearest `goal` in the chunks around the player.
    fn find_goal(&self, goal: Goal) -> Option<(GridPoint, i32)> {
        let from = self.hero_point();
        let middle = |entity: &Entity| {
            let size = entity.size();
            GridPoint {
                x: f64::from(entity.x()) + f64::from(size.0 - 1) / 2.0,
                y: f64::from(entity.y()) + f64::from(size.1 - 1) / 2.0,
            }
        };
        self.entities_around(LOOKS)
            .filter(|entity| self.is_goal(goal, entity.type_()))
            .map(|entity| (middle(entity), entity.elevation()))
            .min_by(|(a, _), (b, _)| {
                let far = |at: &GridPoint| (at.x - from.x).hypot(at.y - from.y);
                far(a).total_cmp(&far(b))
            })
    }

    /// Queues the mark that tells the way to what the guide leads to while it is off the screen.
    pub(crate) fn collect_guide_mark(&mut self, projection: ProjectionConfig) {
        let Some((goal, (at, ground))) = self
            .guide_step_shown()
            .and_then(goal_of)
            .zip(self.guide.found)
        else {
            return;
        };
        let place = GridPoint {
            x: at.x + 0.5,
            y: at.y + 0.5,
        };
        let shown = project_block(place, f64::from(ground) + MARK_LIFT, projection);
        let target = (shown.screen_x as f32, shown.screen_y as f32);
        let (wide, high) = (screen_width(), screen_height());
        let room = Rect::new(EDGE, EDGE_TOP, wide - 2.0 * EDGE, high - EDGE_TOP - EDGE);
        let edge = edge_point(room, target);
        if edge == target {
            return;
        }
        self.market_marks.push(MarketMark {
            at: edge,
            side: mark_side(projection.tile_width as f32),
            piece: match goal {
                Goal::Ship => SHIP_PIECE,
                Goal::Merchant(kind) => merchant_piece(kind),
            },
            near: false,
            always: true,
        });
    }

    /// The step on screen now: none while something else asks for the player's attention.
    fn guide_step_shown(&self) -> Option<GuideStep> {
        let busy = self.menu_open()
            || self.lesson_shown().is_some()
            || self.placing_shown()
            || self.maker.is_some()
            || self.intro.is_some()
            || self.mode_choice.is_some()
            || self.combat.fight.raids.raging();
        self.guide.guide.step.filter(|_| !busy)
    }

    /// The note of the step on screen now.
    pub(crate) fn guide_chip(&self) -> Option<GuideChip> {
        if let Some(lesson) = self.lesson_shown().filter(|_| !self.menu_open()) {
            return Some(GuideChip {
                icon: "hand",
                text: self.lesson_text(lesson),
                age_ms: self.guide.coach.age_ms,
                lift: self.lesson_lift(),
            });
        }
        let step = self.guide_step_shown()?;
        let first = self.combat.catalog.level(StructureKind::DartTower, 1);
        let amount = |item: &str| {
            let cost = first.and_then(|level| level.cost.iter().find(|cost| cost.item == item));
            cost.map_or(0, |cost| cost.amount).to_string()
        };
        let text = iso::i18n::tr_with(
            &format!("guide.{}", step.key()),
            &[("wood", &amount("wood")), ("fiber", &amount("fiber"))],
        );
        Some(GuideChip {
            icon: icon_of(step),
            text,
            age_ms: self.guide.age_ms,
            lift: 0.0,
        })
    }

    /// Where the button that puts the guide away is, while its note shows.
    pub(crate) fn guide_close(&self) -> Option<Rect> {
        let screen = (screen_width(), screen_height());
        let chip = self.guide_chip()?;
        Some(crate::ui::chip_close(
            self.clay_skin.as_ref()?,
            &chip,
            screen,
        ))
    }

    /// Skips the lesson on screen, or puts the guide away for good when there is none.
    pub(crate) fn close_guide(&mut self) {
        self.audio.play(SoundEvent::InventoryClose);
        if self.skip_lesson() {
            return;
        }
        self.guide.guide = Guide {
            lessons: self.guide.guide.lessons,
            ..Guide::over()
        };
        self.unsaved_changes = true;
    }
}

#[cfg(test)]
#[path = "view.test.rs"]
mod tests;
