use macroquad::prelude::KeyCode;

/// One thing the player can press; a gamepad's buttons go here as another variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Button {
    Key(KeyCode),
}

/// The keys an action can be mapped to: all but the ones the settings, the system or no keyboard needs.
const KEYS: [KeyCode; 90] = [
    KeyCode::Space,
    KeyCode::Apostrophe,
    KeyCode::Comma,
    KeyCode::Minus,
    KeyCode::Period,
    KeyCode::Slash,
    KeyCode::Key0,
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
    KeyCode::Key9,
    KeyCode::Semicolon,
    KeyCode::Equal,
    KeyCode::A,
    KeyCode::B,
    KeyCode::C,
    KeyCode::D,
    KeyCode::E,
    KeyCode::F,
    KeyCode::G,
    KeyCode::H,
    KeyCode::I,
    KeyCode::J,
    KeyCode::K,
    KeyCode::L,
    KeyCode::M,
    KeyCode::N,
    KeyCode::O,
    KeyCode::P,
    KeyCode::Q,
    KeyCode::R,
    KeyCode::S,
    KeyCode::T,
    KeyCode::U,
    KeyCode::V,
    KeyCode::W,
    KeyCode::X,
    KeyCode::Y,
    KeyCode::Z,
    KeyCode::LeftBracket,
    KeyCode::Backslash,
    KeyCode::RightBracket,
    KeyCode::GraveAccent,
    KeyCode::Enter,
    KeyCode::Tab,
    KeyCode::Insert,
    KeyCode::Delete,
    KeyCode::Right,
    KeyCode::Left,
    KeyCode::Down,
    KeyCode::Up,
    KeyCode::PageUp,
    KeyCode::PageDown,
    KeyCode::Home,
    KeyCode::End,
    KeyCode::F1,
    KeyCode::F2,
    KeyCode::F3,
    KeyCode::F4,
    KeyCode::F5,
    KeyCode::F6,
    KeyCode::F7,
    KeyCode::F8,
    KeyCode::F9,
    KeyCode::F10,
    KeyCode::Kp0,
    KeyCode::Kp1,
    KeyCode::Kp2,
    KeyCode::Kp3,
    KeyCode::Kp4,
    KeyCode::Kp5,
    KeyCode::Kp6,
    KeyCode::Kp7,
    KeyCode::Kp8,
    KeyCode::Kp9,
    KeyCode::KpDecimal,
    KeyCode::KpDivide,
    KeyCode::KpMultiply,
    KeyCode::KpSubtract,
    KeyCode::KpAdd,
    KeyCode::KpEnter,
    KeyCode::LeftShift,
    KeyCode::RightShift,
    KeyCode::LeftControl,
    KeyCode::RightControl,
];

impl Button {
    /// The button of `key`, if an action can be mapped to it.
    pub(crate) fn of_key(key: KeyCode) -> Option<Self> {
        KEYS.contains(&key).then_some(Self::Key(key))
    }

    /// The name it is saved under.
    pub(crate) fn id(self) -> String {
        let Self::Key(key) = self;
        format!("{key:?}")
    }

    /// The button saved as `id`, if there is one.
    pub(crate) fn from_id(id: &str) -> Option<Self> {
        KEYS.into_iter().map(Self::Key).find(|key| key.id() == id)
    }

    /// What is printed on it.
    pub(crate) fn label(self) -> String {
        let Self::Key(key) = self;
        let word = |name: &str| iso::i18n::tr(&format!("controls.key.{name}"));
        match key {
            KeyCode::Space => word("space"),
            KeyCode::Enter => word("enter"),
            KeyCode::Tab => word("tab"),
            KeyCode::Escape => word("escape"),
            KeyCode::Insert => word("insert"),
            KeyCode::Delete => word("delete"),
            KeyCode::Up => word("up"),
            KeyCode::Down => word("down"),
            KeyCode::Left => word("left"),
            KeyCode::Right => word("right"),
            KeyCode::PageUp => word("page_up"),
            KeyCode::PageDown => word("page_down"),
            KeyCode::Home => word("home"),
            KeyCode::End => word("end"),
            KeyCode::LeftShift => word("left_shift"),
            KeyCode::RightShift => word("right_shift"),
            KeyCode::LeftControl => word("left_control"),
            KeyCode::RightControl => word("right_control"),
            KeyCode::KpEnter => word("pad_enter"),
            KeyCode::Apostrophe => "'".to_owned(),
            KeyCode::Comma => ",".to_owned(),
            KeyCode::Minus => "-".to_owned(),
            KeyCode::Period => ".".to_owned(),
            KeyCode::Slash => "/".to_owned(),
            KeyCode::Semicolon => ";".to_owned(),
            KeyCode::Equal => "=".to_owned(),
            KeyCode::LeftBracket => "[".to_owned(),
            KeyCode::Backslash => "\\".to_owned(),
            KeyCode::RightBracket => "]".to_owned(),
            KeyCode::GraveAccent => "`".to_owned(),
            KeyCode::KpDecimal => "Num .".to_owned(),
            KeyCode::KpDivide => "Num /".to_owned(),
            KeyCode::KpMultiply => "Num *".to_owned(),
            KeyCode::KpSubtract => "Num -".to_owned(),
            KeyCode::KpAdd => "Num +".to_owned(),
            _ => {
                let id = self.id();
                match (id.strip_prefix("Key"), id.strip_prefix("Kp")) {
                    (Some(digit), _) => digit.to_owned(),
                    (_, Some(digit)) => format!("Num {digit}"),
                    _ => id,
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "button.test.rs"]
mod tests;
