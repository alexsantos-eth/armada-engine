use iso::economy::{EconomyCatalog, Market, Merchant, MerchantKind, pick_merchant};
use iso::grid::to_chunk_coord;
use iso::inventory::Carried;
use iso::items::ItemCatalog;
use iso::services::{AudioService, NormalizedInput, SoundEvent};
use iso::testbed::SceneTrade;
use iso::time::clock_time;
use macroquad::prelude::*;

use crate::controls::{self, Action};
use crate::game::Game;
use crate::shop::rows::Traded;
use crate::shop::{Hit, RowAction, Shop, ShopEvent, ShopKey, ShopLayout, ShopRow, ShopStock, Tab};
use crate::ui::{ClaySkin, ShopFrame, Toast, ToastIcon};

/// What the shop is asked to do in a frame, whoever asked.
enum Command {
    Open,
    Key(ShopKey),
    Click(f32, f32),
}

/// The new presses of the pointer this frame: touches that began, or else a mouse click.
pub(crate) fn pointer_taps() -> Vec<(f32, f32)> {
    let touched: Vec<(f32, f32)> = touches()
        .iter()
        .filter(|touch| touch.phase == TouchPhase::Started)
        .map(|touch| (touch.position.x, touch.position.y))
        .collect();
    if !touched.is_empty() {
        return touched;
    }
    if is_mouse_button_pressed(MouseButton::Left) {
        return vec![mouse_position()];
    }
    Vec::new()
}

/// Whether the mouse button or a finger is down.
fn pointer_is_down() -> bool {
    is_mouse_button_down(MouseButton::Left)
        || touches().iter().any(|touch| {
            matches!(
                touch.phase,
                TouchPhase::Started | TouchPhase::Moved | TouchPhase::Stationary
            )
        })
}

/// Whether the mouse button or a finger is down on `rect`.
pub(crate) fn pointer_on(rect: macroquad::prelude::Rect) -> bool {
    let (x, y) = mouse_position();
    (is_mouse_button_down(MouseButton::Left) && rect.contains(macroquad::prelude::vec2(x, y)))
        || touches().iter().any(|touch| {
            !matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled)
                && rect.contains(touch.position)
        })
}

/// What the controls pressed this frame, as shop commands while the shop is up (`open`).
fn keyboard(open: bool) -> Vec<Command> {
    let mut commands = Vec::new();
    if !open {
        return commands;
    }
    for (action, key) in [
        (Action::Back, ShopKey::Close),
        (Action::MoveUp, ShopKey::Up),
        (Action::MoveDown, ShopKey::Down),
        (Action::MoveLeft, ShopKey::Tab(Tab::Sell)),
        (Action::MoveRight, ShopKey::Tab(Tab::Buy)),
        (Action::Confirm, ShopKey::Confirm),
        (Action::Jump, ShopKey::Confirm),
    ] {
        if controls::pressed(action) {
            commands.push(Command::Key(key));
        }
    }
    commands
}

/// What a scripted step asks of the shop.
const fn scripted(step: SceneTrade) -> Command {
    match step {
        SceneTrade::Open => Command::Open,
        SceneTrade::Sell => Command::Key(ShopKey::Tab(Tab::Sell)),
        SceneTrade::Buy => Command::Key(ShopKey::Tab(Tab::Buy)),
        SceneTrade::Up => Command::Key(ShopKey::Up),
        SceneTrade::Down => Command::Key(ShopKey::Down),
        SceneTrade::Confirm => Command::Key(ShopKey::Confirm),
        SceneTrade::Close => Command::Key(ShopKey::Close),
    }
}

/// What a press of the pointer does to the open shop.
#[derive(Debug, PartialEq, Eq)]
enum Click {
    Switch(Tab),
    Pick(usize),
    Trade(usize),
    Close,
    Nothing,
}

/// What pressing `hit` does when the cursor sits on row `cursor`.
const fn click_for(hit: Hit, cursor: usize) -> Click {
    match hit {
        Hit::Tab(tab) => Click::Switch(tab),
        Hit::Row(index) if index == cursor => Click::Trade(index),
        Hit::Row(index) => Click::Pick(index),
        Hit::Close | Hit::Outside => Click::Close,
        Hit::Panel => Click::Nothing,
    }
}

/// The tab a shop opens on: selling when a market is in reach and something carried sells there.
fn opening_tab(
    kind: MerchantKind,
    (carried, market, economy, items): (&Carried, &Market, &EconomyCatalog, &ItemCatalog),
) -> Tab {
    let selling = kind == MerchantKind::Market
        && items
            .item_ids()
            .into_iter()
            .any(|id| carried.inventory.count(id) > 0 && market.sell_price(economy, id).is_some());
    if selling { Tab::Sell } else { Tab::Buy }
}

/// What a trade of `row` says: its text and coins on success, the refusal as a warning.
fn trade_toast(row: &ShopRow, result: Result<Traded, String>) -> Toast {
    let icon = ToastIcon::Item(row.icon.clone());
    match result {
        Ok(done) => Toast::new(icon, done.text).with_coins(done.coins, done.earned),
        Err(refusal) => Toast::new(icon, refusal).warning(),
    }
}

/// What a greyed-out row says when picked: its note as a warning, nothing if it has none.
fn greyed_toast(row: &ShopRow) -> Option<Toast> {
    row.note
        .clone()
        .map(|note| Toast::new(ToastIcon::Item(row.icon.clone()), note).warning())
}

/// Whether the wallet's tag shows: with something in it and no panel over its place; a shop has its own count.
const fn shows_wallet(coins: u64, menu: bool) -> bool {
    coins > 0 && !menu
}

impl Game {
    /// Whether a menu (the shop, the upgrades, the inventory panel or the editor's) is open over the world.
    pub(crate) fn menu_open(&self) -> bool {
        self.shop.is_some()
            || self.clay_hud.inventory_open
            || self.editor_menu_open()
            || self.combat.choosing()
            || self.combat.owned.menu.is_some()
    }

    /// Whether the rest of the interface is hidden: behind a menu, or while any toast shows.
    pub(crate) fn hud_cleared(&self) -> bool {
        self.menu_open() || self.toasts.clears_hud()
    }

    /// Whether the editor's panel is open.
    pub(crate) fn editor_menu_open(&self) -> bool {
        self.maker
            .as_ref()
            .is_some_and(crate::maker::MakerSession::menu_open)
    }

    fn shop_stock(&self) -> ShopStock<'_> {
        ShopStock {
            kind: self
                .shop
                .as_ref()
                .map_or(MerchantKind::Market, |shop| shop.kind),
            focus: self.shop.as_ref().map_or(&[], |shop| shop.focus.as_slice()),
            shelf: self.shop.as_ref().map_or(&[], |shop| shop.shelf.as_slice()),
            carried: &self.carried,
            wallet: &self.wallet,
            market: &self.market,
            economy: &self.economy,
            items: &self.items,
        }
    }

    /// The rows of the tab the open shop is on; empty when it is closed.
    pub(crate) fn shop_rows(&self) -> Vec<ShopRow> {
        let rows = self
            .shop
            .as_ref()
            .map(|shop| crate::shop::rows(shop.tab, &self.shop_stock()))
            .unwrap_or_default();
        rows.into_iter()
            .filter(|row| self.guide_shows_row(row))
            .collect()
    }

    /// The merchant the player is next to, from the chunks around them.
    fn merchant_in_reach(&self) -> Option<Merchant> {
        pick_merchant(self.feet(), self.entities_around(1), &self.economy)
    }

    /// The player's feet, from which they reach things.
    pub(crate) fn feet(&self) -> iso::harvest::Feet {
        iso::harvest::Feet {
            at: self.hero_point(),
            elevation: self.player.elevation,
        }
    }

    /// The entities of the chunks up to `far` chunks away from the player's.
    pub(crate) fn entities_around(&self, far: i32) -> impl Iterator<Item = &iso::entities::Entity> {
        let centre = to_chunk_coord(iso::player::physics::get_player_column(self.hero_point()));
        (-far..=far)
            .flat_map(move |dx| {
                (-far..=far).map(move |dy| iso::grid::ChunkCoord {
                    cx: centre.cx + dx,
                    cy: centre.cy + dy,
                })
            })
            .filter_map(|coord| self.manager.entities_chunk(coord))
            .flatten()
    }

    /// The shop's share of a frame, before the player's input is used: restocks the shelf on a new day, looks.
    pub(crate) fn update_shop(&mut self, input: &mut NormalizedInput) {
        if !self.streams {
            self.shop = None;
            self.merchant = None;
            self.combat.owned.come_to(None);
            return;
        }
        let day = clock_time(self.clock.tick).day;
        if self.market.day() != day {
            self.market = Market::open(&self.economy, self.world_seed, day);
        }
        self.merchant = self
            .merchant_in_reach()
            .filter(|merchant| self.guide_allows(merchant.kind));
        let gather_pressed = input.gather_held && !self.gather_was_held;
        self.gather_was_held = input.gather_held;
        self.update_owned();
        let mut commands: Vec<Command> = std::mem::take(&mut self.scripted_trade)
            .into_iter()
            .map(scripted)
            .collect();
        if self.shop_pressed.is_some() && !pointer_is_down() {
            self.shop_pressed = None;
        }
        if self.script.is_none() {
            commands.extend(keyboard(self.shop.is_some()));
            for (x, y) in pointer_taps() {
                if self.shop.is_some() {
                    commands.push(Command::Click(x, y));
                }
            }
            if gather_pressed && !self.menu_open() && self.merchant.is_some() {
                commands.push(Command::Open);
            }
        }
        for command in commands {
            self.shop_command(command);
        }
        if self.merchant.is_none() {
            self.leave_shop();
        }
        if self.shop.is_some() {
            *input = NormalizedInput {
                gather_held: false,
                ..NormalizedInput::default()
            };
        }
        let len = self.shop_rows().len();
        if let Some(shop) = self.shop.as_mut() {
            shop.clamp(len);
        }
    }

    fn close_shop(&mut self) {
        if !self.guide_locks_shop() {
            self.leave_shop();
        }
    }

    /// Closes the shop whatever the guide asks.
    fn leave_shop(&mut self) {
        if self.shop.take().is_some() {
            self.audio.play(SoundEvent::InventoryClose);
        }
    }

    fn shop_command(&mut self, command: Command) {
        match command {
            Command::Open => {
                let kind = self.merchant.as_ref().map(|merchant| merchant.kind);
                if let (None, Some(kind)) = (&self.shop, kind) {
                    let tab = opening_tab(
                        kind,
                        (&self.carried, &self.market, &self.economy, &self.items),
                    );
                    let focus = self.merchant.as_ref().map_or_else(Vec::new, |merchant| {
                        self.economy.workshop_focus(&merchant.blueprint).to_vec()
                    });
                    let shelf = self
                        .merchant
                        .as_ref()
                        .filter(|merchant| merchant.kind == MerchantKind::Market)
                        .map_or_else(Vec::new, |merchant| {
                            self.economy.shelf(&merchant.blueprint).to_vec()
                        });
                    self.shop = Some(Shop {
                        focus,
                        shelf,
                        ..Shop::open(kind, tab)
                    });
                    self.audio.play(SoundEvent::InventoryOpen);
                }
            }
            Command::Key(key) => self.press_shop(key),
            Command::Click(x, y) => self.click_shop(x, y),
        }
    }

    fn press_shop(&mut self, key: ShopKey) {
        if matches!(key, ShopKey::Tab(tab) if self.guide_hidden_tab() == Some(tab)) {
            return;
        }
        let len = self.shop_rows().len();
        let Some(shop) = self.shop.as_mut() else {
            return;
        };
        match shop.press(key, len) {
            ShopEvent::None => {}
            ShopEvent::Close => self.close_shop(),
            ShopEvent::Confirm(index) => self.confirm_shop(index),
        }
    }

    /// A press of the pointer while the shop is up: tabs switch, the close button closes.
    fn click_shop(&mut self, x: f32, y: f32) {
        let hidden = self.guide_hidden_tab();
        let rows = self.shop_rows();
        let Some(shop) = self.shop.as_mut() else {
            return;
        };
        let layout = ShopLayout::new(screen_width(), screen_height(), rows.len(), shop.cursor);
        match click_for(layout.hit(x, y, rows.len()), shop.cursor) {
            Click::Switch(tab) if hidden == Some(tab) => {}
            Click::Switch(tab) => {
                shop.press(ShopKey::Tab(tab), rows.len());
                self.shop_pressed = Some(shop.resolve(tab));
            }
            Click::Trade(index) => self.confirm_shop(index),
            Click::Pick(index) => shop.cursor = index,
            Click::Close => self.close_shop(),
            Click::Nothing => {}
        }
    }

    /// Trades the row at `index` of the current tab and says what came of it.
    fn confirm_shop(&mut self, index: usize) {
        let rows = self.shop_rows();
        let Some(row) = rows.get(index) else {
            return;
        };
        let toast = if row.enabled {
            let result = crate::shop::trade(
                row,
                &mut self.carried,
                &mut self.wallet,
                &self.market,
                &self.economy,
                &self.items,
            );
            if result.is_ok() {
                self.audio
                    .play(if matches!(row.action, RowAction::Sell { .. }) {
                        SoundEvent::ShopSell
                    } else {
                        SoundEvent::ShopBuy
                    });
                self.unsaved_changes = true;
            }
            Some(trade_toast(row, result))
        } else {
            greyed_toast(row)
        };
        if let Some(toast) = toast {
            self.toasts.push(toast);
        }
        if matches!(row.action, RowAction::Sell { .. }) {
            let len = self.shop_rows().len();
            if let Some(shop) = self.shop.as_mut() {
                shop.clamp(len);
            }
        }
    }

    /// What the open shop shows, for the HUD.
    pub(crate) fn shop_frame(&self) -> Option<ShopFrame> {
        let shop = self.shop.as_ref()?;
        Some(ShopFrame {
            kind: shop.kind,
            currency: self.economy.currency().to_owned(),
            coins: self.wallet.coins(),
            tab: shop.tab,
            cursor: shop.cursor,
            rows: self.shop_rows(),
            pressed: self.shop_pressed,
            hidden: self.guide_hidden_tab(),
        })
    }

    /// The next upgrade as the goal tag shows it, once the player has earned a coin.
    pub(crate) fn goal_view(&self) -> Option<crate::ui::GoalView> {
        let coins = self.wallet.coins();
        if coins == 0 {
            return None;
        }
        let goal = iso::economy::next_goal(&self.economy, &self.market, &self.carried)?;
        let tool = self.items.tool(&goal.tool)?;
        Some(crate::ui::GoalView {
            icon: tool.id.clone(),
            share: goal.share(coins),
        })
    }

    /// Paints the economy over the HUD: the wallet, unless a panel covers its place, and the shop.
    pub(crate) fn draw_economy(&self, skin: &ClaySkin) {
        let open = self.shop_frame();
        if shows_wallet(self.wallet.coins(), self.hud_cleared()) {
            let goal = self.goal_view();
            crate::ui::draw_wallet(
                skin,
                self.wallet.coins(),
                goal.as_ref(),
                !self.clay_hud.lacks_clock,
            );
        }
        if let Some(frame) = open {
            let layout = ShopLayout::new(
                screen_width(),
                screen_height(),
                frame.rows.len(),
                frame.cursor,
            );
            crate::ui::draw_shop(skin, &frame, &layout);
        }
    }
}

#[cfg(test)]
#[path = "shop.test.rs"]
mod tests;
