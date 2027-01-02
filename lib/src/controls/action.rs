use iso_engine::input::{Button, Slots};
use macroquad::prelude::KeyCode;

/// Which buttons ask for which action.
pub(crate) type Bindings = iso_engine::input::Bindings<Action>;

/// Something the player can ask for, whatever device they ask it with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Run,
    Jump,
    Gather,
    Jetpack,
    Pack,
    Builds,
    Map,
    Clock,
    Turn,
    Raze,
    Confirm,
    Save,
    /// Closes what is open or gives up what is being done.
    Back,
    /// The card or row of a menu, counted from 0.
    Pick(u8),
    /// The tool of the editor, counted from 0.
    Tool(u8),
    NextModel,
    PreviousModel,
    NextTop,
    PreviousTop,
    NextTint,
    PreviousTint,
    Terrain,
    Overlay,
    PerfLog,
}

/// The actions the player can map, in the order the settings list them.
pub(crate) const LISTED: [Action; 16] = [
    Action::MoveUp,
    Action::MoveDown,
    Action::MoveLeft,
    Action::MoveRight,
    Action::Run,
    Action::Jump,
    Action::Gather,
    Action::Confirm,
    Action::Pack,
    Action::Builds,
    Action::Map,
    Action::Clock,
    Action::Turn,
    Action::Raze,
    Action::Jetpack,
    Action::Save,
];

/// The number keys, in the order of the cards, rows and tools they pick.
const DIGITS: [KeyCode; 9] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
    KeyCode::Key9,
];

impl Action {
    /// What it is called in the settings.
    pub(crate) fn name(self) -> String {
        iso_engine::input::Action::id(self)
            .map(|id| iso::i18n::tr(&format!("controls.action.{id}")))
            .unwrap_or_default()
    }
}

impl iso_engine::input::Action for Action {
    const LISTED: &'static [Self] = &LISTED;

    fn id(self) -> Option<&'static str> {
        Some(match self {
            Self::MoveUp => "move_up",
            Self::MoveDown => "move_down",
            Self::MoveLeft => "move_left",
            Self::MoveRight => "move_right",
            Self::Run => "run",
            Self::Jump => "jump",
            Self::Gather => "gather",
            Self::Jetpack => "jetpack",
            Self::Pack => "pack",
            Self::Builds => "builds",
            Self::Map => "map",
            Self::Clock => "clock",
            Self::Turn => "turn",
            Self::Raze => "raze",
            Self::Confirm => "confirm",
            Self::Save => "save",
            _ => return None,
        })
    }

    fn defaults(self) -> Slots {
        let keys = match self {
            Self::MoveUp => [Some(KeyCode::W), Some(KeyCode::Up)],
            Self::MoveDown => [Some(KeyCode::S), Some(KeyCode::Down)],
            Self::MoveLeft => [Some(KeyCode::A), Some(KeyCode::Left)],
            Self::MoveRight => [Some(KeyCode::D), Some(KeyCode::Right)],
            Self::Run => [Some(KeyCode::LeftShift), Some(KeyCode::RightShift)],
            Self::Jump => [Some(KeyCode::Space), None],
            Self::Gather => [Some(KeyCode::E), None],
            Self::Jetpack => [Some(KeyCode::J), None],
            Self::Pack => [Some(KeyCode::I), None],
            Self::Builds => [Some(KeyCode::B), None],
            Self::Map => [Some(KeyCode::M), None],
            Self::Clock => [Some(KeyCode::C), None],
            Self::Turn => [Some(KeyCode::R), None],
            Self::Raze => [Some(KeyCode::X), None],
            Self::Confirm => [Some(KeyCode::Enter), None],
            Self::Save => [Some(KeyCode::F5), None],
            Self::Back => [Some(KeyCode::Escape), None],
            Self::Pick(at) | Self::Tool(at) => [DIGITS.get(usize::from(at)).copied(), None],
            Self::NextModel => [Some(KeyCode::RightBracket), None],
            Self::PreviousModel => [Some(KeyCode::LeftBracket), None],
            Self::NextTop => [Some(KeyCode::Period), None],
            Self::PreviousTop => [Some(KeyCode::Comma), None],
            Self::NextTint => [Some(KeyCode::Equal), None],
            Self::PreviousTint => [Some(KeyCode::Minus), None],
            Self::Terrain => [Some(KeyCode::T), None],
            Self::Overlay => [Some(KeyCode::H), None],
            Self::PerfLog => [Some(KeyCode::P), None],
        };
        keys.map(|key| key.map(Button::Key))
    }
}

#[cfg(test)]
#[path = "action.test.rs"]
mod tests;
