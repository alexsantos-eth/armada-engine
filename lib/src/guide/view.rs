use iso::combat::{StructureKind, affords};
use iso::economy::{Goal as Saving, MerchantKind, next_goal, sale_worth};
use iso::entities::Entity;
use iso::entities::crash_site::CRASHED_SHIP;
use iso::guide::{Guide, GuideFacts, GuideStep, Lessons, saved_guide};
use iso::items::ToolKind;
use iso::projection::{GridPoint, ProjectionConfig, project_block};
use iso::services::{AudioService, SoundEvent};
use macroquad::math::{Rect, vec2};
use macroquad::prelude::{screen_height, screen_width};

use crate::combat::{BuildRow, LevelsLayout, Plan, RowTake};
use crate::game::Game;
use crate::shop::{MarketMark, SHIP_PIECE, ShopLayout, mark_side, merchant_piece};
use crate::ui::{GuideChip, HudLayout, PackLayout, PackTab, Toast, ToastIcon};

/// The shelf of the build list the gadgets are on.
const GADGETS: &str = "gadgets";
/// Chunks around the player where what a step points to is looked for.
const LOOKS: i32 = 3;
/// Real milliseconds between two looks for it.
const LOOK_MS: f64 = 700.0;
/// Pixels from the edges of the screen a mark stops at when what it points to is out of it.
const EDGE: f32 = 40.0;
/// The same from the top, under the buttons of the corners.
const EDGE_TOP: f32 = 96.0;
/// The room kept at the foot of the screen for the guide's note, so the mark never sits under it.
const EDGE_BOTTOM: f32 = 150.0;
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
    /// Real milliseconds the click the compass step asks for has been the same one, and which it is.
    pub(crate) click_ms: f64,
    /// Milliseconds the menu in view has been open.
    menu_ms: f64,
    click: Option<&'static str>,
    /// Whether the player has opened the clock's dial during its last step.
    clock_seen: bool,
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
            click_ms: 0.0,
            menu_ms: 0.0,
            click: None,
            clock_seen: false,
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

/// The tool family the shop rows of `step` are about, if the step buys one.
const fn tool_of(step: GuideStep) -> Option<ToolKind> {
    match step {
        GuideStep::Tool => Some(ToolKind::Axe),
        GuideStep::Pickaxe => Some(ToolKind::Pickaxe),
        _ => None,
    }
}

/// What the guide asks of the open shop: to trade a row, or to leave (done: at once, else after a wait).
enum ShopAsk {
    Trade(usize, &'static str),
    Leave(bool),
}

/// How long a menu stays in view before the guide points at the way out of it.
const LEAVE_MS: f64 = 1500.0;

/// Whether the click `key` is a way out of a menu.
fn is_leave(key: &str) -> bool {
    key.ends_with("close_shop") || key.ends_with("close_pack") || key.ends_with("close_levels")
}

/// What `step` leads to, if it is something that stands in the world.
pub(crate) const fn goal_of(step: GuideStep) -> Option<Goal> {
    match step {
        GuideStep::Ship => Some(Goal::Ship),
        GuideStep::Sell => Some(Goal::Merchant(MerchantKind::Market)),
        GuideStep::Tool => Some(Goal::Merchant(MerchantKind::Smithy)),
        GuideStep::Collect
        | GuideStep::Clock
        | GuideStep::OpenClock
        | GuideStep::Pickaxe
        | GuideStep::Stone
        | GuideStep::Wood
        | GuideStep::Fiber
        | GuideStep::ClockWood
        | GuideStep::ClockFiber
        | GuideStep::Compass
        | GuideStep::Gather
        | GuideStep::Build
        | GuideStep::Upgrade
        | GuideStep::Raid => None,
    }
}

/// The item a step gathers, if it gathers one.
const fn item_of(step: GuideStep) -> &'static str {
    match step {
        GuideStep::Wood | GuideStep::ClockWood => "wood",
        _ => "fiber",
    }
}

/// The gadget `step` is about, if it is about one.
const fn gadget_of(step: GuideStep) -> &'static str {
    match step {
        GuideStep::ClockWood | GuideStep::ClockFiber | GuideStep::Clock => "clock",
        _ => "compass",
    }
}

/// The item whose picture goes with `step`.
const fn icon_of(step: GuideStep) -> &'static str {
    match step {
        GuideStep::Ship => "aileron",
        GuideStep::Collect | GuideStep::Sell => "mushroom",
        GuideStep::Tool => "flint_axe",
        GuideStep::Clock | GuideStep::OpenClock => "clock",
        GuideStep::Pickaxe => "stone_pickaxe",
        GuideStep::Stone => "stone",
        GuideStep::Wood => "wood",
        GuideStep::Fiber => "fiber",
        GuideStep::ClockWood => "wood",
        GuideStep::ClockFiber => "fiber",
        GuideStep::Compass => "compass",
        GuideStep::Gather => "wood",
        GuideStep::Build | GuideStep::Upgrade => crate::combat::BUILD_ICON,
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
    /// How many of `item` the gadget `gadget` costs.
    fn gadget_cost(&self, gadget: &str, item: &str) -> u32 {
        self.building.entry(gadget).map_or(0, |(_, entry)| {
            entry
                .cost
                .iter()
                .filter(|cost| cost.item == item)
                .map(|cost| cost.amount)
                .sum()
        })
    }

    /// Whether the player carries what the gadget `gadget` takes of `item`.
    fn carries_for(&self, gadget: &str, item: &str) -> bool {
        self.carried.inventory.count(item) >= self.gadget_cost(gadget, item)
    }

    /// What the player saves for: the cheapest axe while they have none, then the next tool in line.
    pub(crate) fn guide_goal(&self) -> Option<Saving> {
        let axeless = self
            .carried
            .toolbelt
            .best(ToolKind::Axe, &self.items)
            .is_none();
        let axe = self
            .economy
            .goods()
            .iter()
            .filter(|good| {
                self.items
                    .tool(&good.tool)
                    .is_some_and(|tool| tool.kind == ToolKind::Axe)
            })
            .filter_map(|good| {
                let coins = self.market.good_price(&self.economy, &good.tool)?;
                Some(Saving {
                    tool: good.tool.clone(),
                    coins,
                })
            })
            .min_by(|a, b| a.coins.cmp(&b.coins).then_with(|| a.tool.cmp(&b.tool)));
        axe.filter(|_| axeless)
            .or_else(|| next_goal(&self.economy, &self.market, &self.carried))
    }

    /// What the player has done of what the guide teaches.
    fn guide_facts(&self) -> GuideFacts {
        let goal = self.guide_goal();
        let fight = &self.combat.fight;
        let first = self.combat.catalog.level(StructureKind::DartTower, 1);
        GuideFacts {
            ship_seen: self.combat.owned.ship_seen,
            gathered: goal.as_ref().is_none_or(|goal| {
                let worth = sale_worth(&self.economy, &self.market, &self.carried.inventory);
                self.wallet.coins() + worth >= u64::from(goal.coins)
            }),
            rich: goal.is_none_or(|goal| self.wallet.coins() >= u64::from(goal.coins)),
            tooled: self
                .carried
                .toolbelt
                .best(ToolKind::Axe, &self.items)
                .is_some(),
            clocked: self.carried.toolbelt.count("clock") > 0,
            clock_closed: self.guide.clock_seen && !self.clay_hud.clock_open,
            upgraded: self.combat.owned.levels_seen && self.combat.owned.menu.is_none(),
            picked: self
                .carried
                .toolbelt
                .best(ToolKind::Pickaxe, &self.items)
                .is_some(),
            quarried: self.carries_for("compass", "stone"),
            lumbered: self.carries_for("compass", "wood"),
            grassed: self.carries_for("compass", "fiber"),
            clock_lumbered: self.carries_for("clock", "wood"),
            clock_grassed: self.carries_for("clock", "fiber"),
            compassed: self.carried.toolbelt.count("compass") > 0,
            stocked: first.is_some_and(|level| affords(&self.carried.inventory, &level.cost)),
            built: !fight.structures().is_empty(),
            held: fight.raids.wave > 1,
        }
    }

    /// The guide's share of a frame: goes on with what the player did and looks for where they go next.
    pub(crate) fn update_guide(&mut self, frame_ms: f64) {
        let size = (screen_width(), screen_height());
        let seeing = self.guide.guide.step == Some(GuideStep::OpenClock);
        self.guide.clock_seen |= seeing && self.clay_hud.clock_open;
        let menu =
            self.shop.is_some() || self.clay_hud.inventory_open || self.combat.owned.menu.is_some();
        self.guide.menu_ms = if menu {
            self.guide.menu_ms + frame_ms
        } else {
            0.0
        };
        let click = self.gadget_click(size).map(|(_, key)| key);
        if click == self.guide.click {
            self.guide.click_ms += frame_ms;
        } else {
            self.guide.click = click;
            self.guide.click_ms = 0.0;
        }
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
            if self.guide.guide.step == Some(GuideStep::Raid) {
                self.combat.fight.raids.summon();
            }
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
        let room = Rect::new(
            EDGE,
            EDGE_TOP,
            wide - 2.0 * EDGE,
            high - EDGE_TOP - EDGE_BOTTOM,
        );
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

    /// The click the step of a gadget asks for now, with the words that go with it; none when it is not asked.
    pub(super) fn gadget_click(&self, size: (f32, f32)) -> Option<(Rect, &'static str)> {
        let step = self.guide.guide.step?;
        if let Some(shop) = self.shop.as_ref() {
            if !self.coaching() || self.toasts.clears_hud() {
                return None;
            }
            let rows = self.shop_rows();
            let layout = ShopLayout::new(size.0, size.1, rows.len(), shop.cursor);
            return Some(match self.shop_ask(step, shop, &rows) {
                ShopAsk::Trade(at, key) => {
                    let place = layout.rows.get(at.checked_sub(layout.first)?)?;
                    (*place, key)
                }
                ShopAsk::Leave(true) => (layout.close, "guide.gadget_click.close_shop_done"),
                ShopAsk::Leave(false) => (layout.close, "guide.gadget_click.close_shop"),
            });
        }
        if step == GuideStep::Upgrade || self.combat.owned.menu.is_some() {
            return self.upgrade_click(size);
        }
        if !self.guide_calm() {
            return None;
        }
        let slots = self.carried.inventory.capacity();
        let hud = HudLayout::new(size.0, size.1, slots, self.touch.visible());
        if step == GuideStep::OpenClock {
            let open = !self.clay_hud.clock_open && !self.menu_open();
            return open.then_some((hud.clock, "guide.gadget_click.clock"));
        }
        if !step.by_clicks() {
            if !self.clay_hud.inventory_open {
                return None;
            }
            let tools = self.carried.toolbelt.tools().len();
            let pack = PackLayout::new(size.0, size.1, slots, tools);
            return Some((pack.close, "guide.gadget_click.close_pack"));
        }
        if !self.clay_hud.inventory_open {
            return Some((hud.backpack?, "guide.gadget_click.pack"));
        }
        let tools = self.carried.toolbelt.tools().len();
        let pack = PackLayout::new(size.0, size.1, slots, tools);
        if self.clay_hud.pack_tab != PackTab::Build {
            return Some((pack.build, "guide.gadget_click.build"));
        }
        let (shelf, make, shelf_key, make_key) = match step {
            GuideStep::Build => (
                0,
                RowTake::Place(Plan::Defence(StructureKind::DartTower)),
                "guide.gadget_click.shelf_defences",
                "guide.gadget_click.make_tower",
            ),
            _ => {
                let gadget = gadget_of(step);
                let at = self
                    .building
                    .groups()
                    .iter()
                    .position(|g| g.id == GADGETS)?
                    + 1;
                let make_key = if gadget == "clock" {
                    "guide.gadget_click.make_clock"
                } else {
                    "guide.gadget_click.make_compass"
                };
                (
                    at,
                    RowTake::Craft(gadget.to_owned()),
                    "guide.gadget_click.shelf",
                    make_key,
                )
            }
        };
        let rows = self.build_rows();
        let page = self.combat.shelf.page_of(&rows);
        let (want, key) = match self.combat.shelf.open {
            None => (RowTake::Open(shelf), shelf_key),
            Some(open) if open == shelf => (make, make_key),
            Some(_) => return Some((pack.build_back, "guide.gadget_click.back")),
        };
        match page.iter().position(|row| row.take == want) {
            Some(at) => Some((*pack.build_rows.get(at)?, key)),
            None => Some((pack.build_more, "guide.gadget_click.more")),
        }
    }

    /// The click for what they built: its raise button, then closing its levels (at any step).
    fn upgrade_click(&self, size: (f32, f32)) -> Option<(Rect, &'static str)> {
        if !self.coaching() || self.toasts.clears_hud() {
            return None;
        }
        let owned = &self.combat.owned;
        if owned.menu.is_some() {
            let (kind, _) = owned.beside.as_ref()?.stands?;
            let count = self.combat.catalog.structure(kind).levels.len();
            let layout = LevelsLayout::new(size, count);
            return Some((layout.close, "guide.gadget_click.close_levels"));
        }
        let raise = owned.buttons?.raise?;
        Some((raise, "guide.gadget_click.raise"))
    }

    /// Whether the guide keeps the destroy button of what the player built hidden.
    pub(crate) fn guide_locks_raze(&self) -> bool {
        self.guide.guide.step.is_some()
    }

    /// What `step` asks of `shop` now: to buy or sell what it can, before leaving.
    fn shop_ask(
        &self,
        step: GuideStep,
        shop: &crate::shop::Shop,
        rows: &[crate::shop::ShopRow],
    ) -> ShopAsk {
        let facts = self.guide_facts();
        let buy = |kind| {
            rows.iter().position(|row| {
                let crate::shop::RowAction::Buy { tool } = &row.action else {
                    return false;
                };
                row.enabled && self.items.tool(tool).is_some_and(|tool| tool.kind == kind)
            })
        };
        match (step, shop.kind) {
            (GuideStep::Sell, MerchantKind::Market) => {
                let selling = shop.tab == crate::shop::Tab::Sell && !rows.is_empty();
                if facts.rich || !selling {
                    ShopAsk::Leave(true)
                } else {
                    ShopAsk::Trade(shop.cursor, "guide.gadget_click.sell_row")
                }
            }
            (GuideStep::Tool, MerchantKind::Smithy) => match buy(ToolKind::Axe) {
                _ if facts.tooled => ShopAsk::Leave(true),
                Some(at) => ShopAsk::Trade(at, "guide.gadget_click.buy_axe"),
                None => ShopAsk::Leave(false),
            },
            (GuideStep::Pickaxe, MerchantKind::Smithy) => match buy(ToolKind::Pickaxe) {
                _ if facts.picked => ShopAsk::Leave(true),
                Some(at) => ShopAsk::Trade(at, "guide.gadget_click.buy_pickaxe"),
                None => ShopAsk::Leave(false),
            },
            _ => ShopAsk::Leave(false),
        }
    }

    /// Whether the guide keeps the open shop from closing: there is still what the step asks to trade.
    pub(crate) fn guide_locks_shop(&self) -> bool {
        let (Some(step), Some(shop)) = (self.guide.guide.step, self.shop.as_ref()) else {
            return false;
        };
        matches!(
            self.shop_ask(step, shop, &self.shop_rows()),
            ShopAsk::Trade(..)
        )
    }

    /// The tab of the open shop the guide keeps out of sight: the one that is not what the step asks.
    pub(crate) fn guide_hidden_tab(&self) -> Option<crate::shop::Tab> {
        use crate::shop::Tab;
        let step = self.guide.guide.step?;
        match (step, self.shop.as_ref()?.kind) {
            (GuideStep::Sell, MerchantKind::Market) => Some(Tab::Buy),
            (GuideStep::Tool | GuideStep::Pickaxe, MerchantKind::Smithy) => Some(Tab::Upgrade),
            _ => None,
        }
    }

    /// Whether the guide leaves `row` of the shop in view: while it buys a tool, only that tool's.
    pub(crate) fn guide_shows_row(&self, row: &crate::shop::ShopRow) -> bool {
        let Some(kind) = self.guide.guide.step.and_then(tool_of) else {
            return true;
        };
        match &row.action {
            crate::shop::RowAction::Buy { tool } => {
                self.items.tool(tool).is_some_and(|tool| tool.kind == kind)
            }
            _ => true,
        }
    }

    /// Keeps of the build list only what the step builds: its shelf, and in it only what it asks for.
    pub(crate) fn guide_focus(&self, rows: Vec<BuildRow>) -> Vec<BuildRow> {
        let Some(step) = self.guide.guide.step.filter(|step| step.by_clicks()) else {
            return rows;
        };
        let gadgets = self
            .building
            .groups()
            .iter()
            .position(|group| group.id == GADGETS)
            .map(|at| RowTake::Open(at + 1));
        let wanted: Vec<RowTake> = match step {
            GuideStep::Build => vec![
                RowTake::Open(0),
                RowTake::Place(Plan::Defence(StructureKind::DartTower)),
            ],
            _ => gadgets
                .into_iter()
                .chain([RowTake::Craft(gadget_of(step).to_owned())])
                .collect(),
        };
        rows.into_iter()
            .filter(|row| wanted.contains(&row.take))
            .collect()
    }

    /// Whether the guide lets the player see and open a merchant of `kind` now: only the one its step leads to.
    pub(crate) fn guide_allows(&self, kind: MerchantKind) -> bool {
        match self.guide.guide.step {
            Some(GuideStep::Collect) => false,
            Some(GuideStep::Sell) => kind == MerchantKind::Market,
            Some(GuideStep::Tool) => kind == MerchantKind::Smithy,
            _ => true,
        }
    }

    /// Whether the upgrade menu explains what upgrades are: until the player has picked their first.
    pub(crate) fn explains_upgrades(&self) -> bool {
        !self.guide.guide.lessons.knows(iso::guide::Lesson::Upgrades)
    }

    /// Whether the build list leaves out the entry `entry`: the guide has not come to the clock yet.
    pub(crate) fn guide_hides(&self, entry: &str) -> bool {
        let step = self.guide.guide.step;
        entry == "clock" && step.is_some_and(|step| step < GuideStep::ClockWood)
    }

    /// Rewrites what the gadgets shelf says of itself while the guide leaves the clock out of it.
    pub(crate) fn hide_gadget_about(&self, mut rows: Vec<BuildRow>) -> Vec<BuildRow> {
        let at = self.building.groups().iter().position(|g| g.id == GADGETS);
        if let Some(at) = at.filter(|_| self.guide_hides("clock")) {
            for row in rows
                .iter_mut()
                .filter(|row| row.take == RowTake::Open(at + 1))
            {
                row.about = iso::i18n::tr("building.group.gadgets.about_first");
            }
        }
        rows
    }

    /// Whether the guide asks for a click now, so its note shows even over the backpack.
    pub(crate) fn guide_clicks(&self) -> bool {
        self.click_key().is_some()
    }

    /// The note of the click asked now: a way out of a menu shows once the menu has been open `LEAVE_MS`.
    fn click_key(&self) -> Option<&'static str> {
        self.guide.click.filter(|key| self.click_ready(key))
    }

    /// Whether the click `key` is shown yet.
    pub(crate) fn click_ready(&self, key: &str) -> bool {
        !is_leave(key) || self.guide.menu_ms >= LEAVE_MS
    }

    /// Whether nothing else asks for the player's attention, so the guide may point at the screen.
    fn guide_calm(&self) -> bool {
        let busy = self.lesson_shown().is_some()
            || self.placing_shown()
            || self.shop.is_some()
            || self.combat.choosing()
            || self.combat.owned.menu.is_some();
        !busy && self.coaching()
    }

    /// The note of the step on screen now.
    pub(crate) fn guide_chip(&self) -> Option<GuideChip> {
        if let Some(key) = self.click_key().filter(|_| !self.toasts.clears_hud()) {
            return Some(GuideChip {
                icon: self.guide.guide.step.map_or("compass", icon_of),
                text: iso::i18n::tr(key),
                age_ms: self.guide.age_ms,
                lift: 0.0,
            });
        }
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
            &[
                ("wood", &amount("wood")),
                ("fiber", &amount("fiber")),
                (
                    "amount",
                    &self.gadget_cost(gadget_of(step), item_of(step)).to_string(),
                ),
            ],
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
