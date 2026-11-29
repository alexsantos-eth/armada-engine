//! The world editor's client side: the menus it paints and the session that reads the pointer.
//!
//! Every editing rule lives in `iso::maker`; this domain only turns a pointer, a key press and
//! a press on the menu into one of those rules, and paints what the session is holding.

pub(crate) mod menu;
mod session;

pub(crate) use menu::Settings;
pub(crate) use session::{Change, MakerFrame, MakerSession};
