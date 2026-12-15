//! The game's HUD, drawn with Macroquad from the UI kit: the pieces `scripts/export-ui.cjs` renders
//! from `web/ui/armada-ui.css` into `content/ui/`, sliced, posed and animated.

mod clock;
mod clock_draw;
mod draw;
mod frame;
mod hud;
mod layout;
mod loading;
mod menu_draw;
mod minimap;
mod minimap_draw;
mod motion;
mod pack;
mod pack_draw;
mod shop;
mod skin;
mod slice;
mod space;
mod space_draw;
mod toast;
mod toast_draw;

pub(crate) use draw::{draw_clay_hud, draw_clay_stick};
pub(crate) use frame::{ShopFrame, UiAction, UiFrame, UiGain, UiStack, UiTool};
pub(crate) use hud::ClayHud;
pub(crate) use layout::HudLayout;
pub(crate) use loading::{
    LoadingScreen, Mode, ModePicker, TAP, backdrop_path, draw_fade, draw_hold, draw_modes,
};
pub(crate) use menu_draw::draw_maker_menu;
pub(crate) use minimap::RADIUS as MINIMAP_RADIUS;
pub(crate) use pack::{PackLayout, PackTab};
pub(crate) use shop::{draw_market_marks, draw_shop, draw_wallet};
pub(crate) use skin::{ClaySkin, join_in_groups};
pub(crate) use space::{SpaceLayout, UiSpace};
pub(crate) use space_draw::{draw_space_hud, space_layout};
pub(crate) use toast::{Toast, ToastIcon, Toasts};
pub(crate) use toast_draw::draw_toasts;
