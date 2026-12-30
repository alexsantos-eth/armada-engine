use iso::guide::Lesson;
use macroquad::math::Rect;

use crate::controls::Action;

/// The keys that walk, as they are laid out: the one over the other three first.
const WALKS: [Action; 4] = [
    Action::MoveUp,
    Action::MoveLeft,
    Action::MoveDown,
    Action::MoveRight,
];
/// The side of a key with one letter, the gap between two and the one to the button a key is beside.
const SIDE: f32 = 46.0;
const GAP: f32 = 6.0;
const BESIDE: f32 = 12.0;
/// What a letter of a word adds to its key, what goes around the word and the widest a key gets.
const LETTER: f32 = 9.0;
const AROUND: f32 = 28.0;
const WIDEST: f32 = 104.0;
/// The side of the mouse and how far it slides to each side, in pixels.
const MOUSE: f32 = 84.0;
const SLIDE: f32 = 34.0;
/// Milliseconds a tap of a key takes over and over, and when the key is down in it.
const TAP_MS: f64 = 1300.0;
const TAP: (f64, f64) = (420.0, 700.0);
/// Milliseconds between the two taps of a double one.
const AGAIN_MS: f64 = 430.0;
/// Milliseconds a held key takes over and over, and when it is down in it.
const HOLD_MS: f64 = 2200.0;
const HOLD: (f64, f64) = (380.0, 1800.0);
/// Milliseconds each of the keys that walk stays down, one after another.
const STEP_MS: f64 = 550.0;
/// Milliseconds the mouse drags the view, and the whole look with the turn of its wheel.
const DRAG_MS: f64 = 2200.0;
const LOOK_MS: f64 = 3600.0;
/// Milliseconds the keys take to come up.
const FADE_MS: f64 = 260.0;

/// One key of the keyboard as the guide shows it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Cap {
    pub(crate) rect: Rect,
    /// What is printed on it.
    pub(crate) label: String,
    pub(crate) pressed: bool,
}

/// What the mouse the guide shows is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MouseFace {
    Rest,
    Right,
    Wheel,
}

/// Everything the guide shows of the keyboard and the mouse at one moment.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct KeysShow {
    pub(crate) caps: Vec<Cap>,
    pub(crate) mouse: Option<(Rect, MouseFace)>,
    pub(crate) alpha: f32,
}

/// Where the keys go on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    /// The middle of the screen and the line they stand on.
    pub(crate) foot: (f32, f32),
    /// The button of the screen that does the same, if there is one, and the width of the screen.
    pub(crate) beside: Option<Rect>,
    pub(crate) width: f32,
}

/// The action `lesson` teaches with a key; `None` for the ones that take several or the mouse.
pub(crate) const fn action_of(lesson: Lesson) -> Option<Action> {
    Some(match lesson {
        Lesson::Walk | Lesson::Look => return None,
        Lesson::Run => Action::Run,
        Lesson::Jump | Lesson::AirJump => Action::Jump,
        Lesson::Harvest | Lesson::Trade | Lesson::Place => Action::Gather,
        Lesson::Owned => Action::Turn,
        Lesson::Map => Action::Map,
        Lesson::Clock => Action::Clock,
        Lesson::Pack => Action::Pack,
        Lesson::Builds => Action::Builds,
    })
}

/// Whether the player has any key to do what `lesson` teaches; `label` tells what is printed on each.
pub(crate) fn has_keys(lesson: Lesson, label: impl Fn(Action) -> String) -> bool {
    match (lesson, action_of(lesson)) {
        (_, Some(action)) => !label(action).is_empty(),
        (Lesson::Walk, None) => WALKS.into_iter().all(|walk| !label(walk).is_empty()),
        _ => true,
    }
}

/// How wide the key with `label` on it is.
fn wide(label: &str) -> f32 {
    match label.chars().count() {
        0 | 1 => SIDE,
        letters => (AROUND + LETTER * letters as f32).clamp(SIDE, WIDEST),
    }
}

/// Whether `t` is inside `span`.
fn within(t: f64, span: (f64, f64)) -> bool {
    (span.0..span.1).contains(&t)
}

/// Whether the key of `lesson` is shown down `t` milliseconds into it.
fn plays(lesson: Lesson, t: f64) -> bool {
    match lesson {
        Lesson::AirJump => {
            let t = t % (TAP_MS + AGAIN_MS);
            within(t, (TAP.0, TAP.0 + AGAIN_MS / 2.0)) || within(t - AGAIN_MS, TAP)
        }
        Lesson::Run | Lesson::Harvest => within(t % HOLD_MS, HOLD),
        _ => within(t % TAP_MS, TAP),
    }
}

/// The keys that walk, three in a row and one over them, around `middle` and standing on `foot`.
fn walk_rects(labels: &[String; 4], middle: f32, foot: f32) -> [Rect; 4] {
    let side = labels.iter().map(|label| wide(label)).fold(SIDE, f32::max);
    let low = foot - SIDE;
    let at = |column: f32, top: f32| {
        let left = middle - side / 2.0 + column * (side + GAP);
        Rect::new(left, top, side, SIDE)
    };
    [
        at(0.0, low - GAP - SIDE),
        at(-1.0, low),
        at(0.0, low),
        at(1.0, low),
    ]
}

/// The keys that walk, with the one that runs to their left when `runs`.
fn walk_caps(
    runs: bool,
    t: f64,
    foot: (f32, f32),
    label: &impl Fn(Action) -> String,
) -> Vec<(Action, Cap)> {
    let labels = WALKS.map(label);
    let run = label(Action::Run);
    let shift = if runs { (wide(&run) + GAP) / 2.0 } else { 0.0 };
    let rects = walk_rects(&labels, foot.0 + shift, foot.1);
    let turn = (t / STEP_MS) as usize % WALKS.len();
    let mut caps: Vec<(Action, Cap)> = WALKS
        .into_iter()
        .zip(labels)
        .zip(rects)
        .enumerate()
        .map(|(n, ((action, label), rect))| {
            let pressed = if runs {
                action == Action::MoveRight && plays(Lesson::Run, t)
            } else {
                n == turn && t % STEP_MS < STEP_MS * 0.75
            };
            let cap = Cap {
                rect,
                label,
                pressed,
            };
            (action, cap)
        })
        .collect();
    if runs {
        let long = wide(&run);
        let rect = Rect::new(rects[1].x - GAP - long, rects[1].y, long, SIDE);
        let pressed = plays(Lesson::Run, t);
        let cap = Cap {
            rect,
            label: run,
            pressed,
        };
        caps.push((Action::Run, cap));
    }
    caps
}

/// The key of `action` at `place`: over the note, or beside the button that does the same.
fn cap_rect(label: &str, place: Place) -> Rect {
    let long = wide(label);
    let Some(button) = place.beside else {
        return Rect::new(place.foot.0 - long / 2.0, place.foot.1 - SIDE, long, SIDE);
    };
    let middle = button.center();
    let left = if middle.x > place.width / 2.0 {
        button.x - BESIDE - long
    } else {
        button.right() + BESIDE
    };
    Rect::new(left, middle.y - SIDE / 2.0, long, SIDE)
}

/// The mouse `t` milliseconds into a look: it drags with its right button and then turns its wheel.
fn mouse(t: f64, foot: (f32, f32)) -> (Rect, MouseFace) {
    let t = t % LOOK_MS;
    let share = (t / DRAG_MS).min(1.0);
    let slide = (share * std::f64::consts::TAU).sin() as f32 * SLIDE;
    let face = if t < DRAG_MS {
        MouseFace::Right
    } else if (t - DRAG_MS) % 400.0 < 260.0 {
        MouseFace::Wheel
    } else {
        MouseFace::Rest
    };
    let rect = Rect::new(foot.0 - MOUSE / 2.0 + slide, foot.1 - MOUSE, MOUSE, MOUSE);
    (rect, face)
}

/// What is shown of `lesson` after `age_ms`: the keys play until the player holds one, and then follow them.
pub(crate) fn keys_show(
    lesson: Lesson,
    age_ms: f64,
    place: Place,
    label: impl Fn(Action) -> String,
    down: impl Fn(Action) -> bool,
) -> KeysShow {
    let mut caps = match (lesson, action_of(lesson)) {
        (Lesson::Look, _) => Vec::new(),
        (Lesson::Walk, _) => walk_caps(false, age_ms, place.foot, &label),
        (Lesson::Run, _) => walk_caps(true, age_ms, place.foot, &label),
        (_, None) => Vec::new(),
        (_, Some(action)) => {
            let label = label(action);
            let cap = Cap {
                rect: cap_rect(&label, place),
                label,
                pressed: plays(lesson, age_ms),
            };
            vec![(action, cap)]
        }
    };
    if caps.iter().any(|(action, _)| down(*action)) {
        for (action, cap) in &mut caps {
            cap.pressed = down(*action);
        }
    }
    KeysShow {
        caps: caps.into_iter().map(|(_, cap)| cap).collect(),
        mouse: (lesson == Lesson::Look).then(|| mouse(age_ms, place.foot)),
        alpha: (age_ms / FADE_MS).clamp(0.0, 1.0) as f32,
    }
}

#[cfg(test)]
#[path = "keys.test.rs"]
mod tests;
