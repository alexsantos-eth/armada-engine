//! The client side of the economy: the shop a merchant opens, its rows and where they sit.

pub(crate) mod layout;
pub(crate) mod mark;
pub(crate) mod rows;
pub(crate) mod session;

pub(crate) use layout::{Hit, ShopLayout};
pub(crate) use mark::{HAND_PIECE, MarketMark, mark_pose, mark_rect, mark_side, merchant_piece};
pub(crate) use rows::{RowAction, ShopRow, ShopStock, rows, trade};
pub(crate) use session::{Shop, ShopEvent, ShopKey, Tab};
