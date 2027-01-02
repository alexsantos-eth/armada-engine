use macroquad::math::Rect;

use crate::touch::TOUCH;
use iso_engine::touch::StickView;

/// Milliseconds a tap takes over and over, and when the finger lands and lifts in it.
const TAP_MS: f64 = 1300.0;
const TAP_DOWN: (f64, f64) = (260.0, 440.0);
const TAP_UP: (f64, f64) = (560.0, 780.0);
/// Milliseconds between the two taps of a double one.
const AGAIN_MS: f64 = 430.0;
/// Milliseconds a drag, a rest of the finger and a look with two fingers take.
const DRAG_MS: f64 = 3000.0;
const HOLD_MS: f64 = 2200.0;
const LOOK_MS: f64 = 3400.0;
/// Milliseconds the ring where a finger lands takes to open, and between two while it rests.
const RING_MS: f64 = 480.0;
/// Milliseconds the hands take to come up.
const FADE_MS: f64 = 260.0;
/// How far of its rim the stick is pushed to walk.
const STROLL: f32 = 0.62;
/// The room under the shown stick, for the guide's note.
const NOTE_ROOM: f32 = 96.0;
/// A hand's side on a screen 600 pixels high, and how much of it sits beside its fingertip.
const HAND_SIDE: f32 = 128.0;
const HAND_BESIDE: f32 = 0.8;

/// What the glove does to show a gesture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Gesture {
    /// Drags the stick around, up to its rim when it runs.
    Drag { run: bool },
    /// Taps with a second finger while the first one walks, once or twice.
    Second { twice: bool },
    /// Rests on the glass.
    Hold,
    /// Spreads two fingers and drags them together.
    Look,
    /// Taps a button.
    Tap(Rect),
    /// Holds a button down.
    Keep(Rect),
}

/// The screen the glove moves on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stage {
    pub(crate) size: (f32, f32),
    /// Where the player's own finger holds the stick, if it does.
    pub(crate) finger: Option<(f32, f32)>,
}

/// One gloved hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hand {
    /// Where its fingertip touches, or would.
    pub(crate) at: (f32, f32),
    /// How far down the finger is: 0 in the air, 1 on the glass.
    pub(crate) press: f32,
    /// Whether it is a left hand.
    pub(crate) left: bool,
    /// Whether it comes from above, for what is at the foot of the screen.
    pub(crate) above: bool,
}

/// A ring opening where a finger landed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TouchRing {
    pub(crate) at: (f32, f32),
    /// How far open it is, from 0 to 1.
    pub(crate) open: f32,
}

/// Everything the glove shows at one moment.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GloveShow {
    pub(crate) hands: Vec<Hand>,
    pub(crate) rings: Vec<TouchRing>,
    pub(crate) stick: Option<StickView>,
    /// The side of a hand, in pixels.
    pub(crate) side: f32,
    pub(crate) alpha: f32,
}

/// `t` from `from` to `to` as an eased share from 0 to 1.
fn ease(t: f64, (from, to): (f64, f64)) -> f32 {
    let share = ((t - from) / (to - from)).clamp(0.0, 1.0) as f32;
    share * share * (3.0 - 2.0 * share)
}

/// How far down the finger is `t` milliseconds into a tap that lands and lifts then.
fn dip(t: f64, down: (f64, f64), up: (f64, f64)) -> f32 {
    ease(t, down) * (1.0 - ease(t, up))
}

/// The ring of a finger that landed `since` milliseconds ago, while it opens.
fn ring(at: (f32, f32), since: f64) -> Option<TouchRing> {
    (0.0..RING_MS).contains(&since).then(|| TouchRing {
        at,
        open: (since / RING_MS) as f32,
    })
}

/// The side of a hand on a screen `height` high.
fn hand_side(height: f32) -> f32 {
    HAND_SIDE * (height / 600.0).clamp(0.8, 1.15)
}

/// Where the stick is shown: low and to the right, with room for the hand and the note under it.
fn spot((width, height): (f32, f32)) -> (f32, f32) {
    let reach = TOUCH.layout.at(width, height).radius;
    let right = width - reach - hand_side(height) * HAND_BESIDE;
    (
        right.min(width * 0.66).max(reach),
        height - NOTE_ROOM - reach - hand_side(height) * 0.3,
    )
}

/// The stick at `center` pushed `far` of its reach towards `angle`.
fn stick_at(center: (f32, f32), far: f32, angle: f32, size: (f32, f32)) -> StickView {
    let layout = TOUCH.layout.at(size.0, size.1);
    let reach = layout.radius * far;
    StickView {
        center,
        knob: (
            center.0 + reach * angle.cos(),
            center.1 + reach * angle.sin(),
        ),
        radius: layout.radius,
        knob_radius: layout.knob_radius,
        active: true,
        run: far >= TOUCH.stick.run_at as f32,
        resting: false,
    }
}

/// A finger that lands on the stick, takes it round and lets it go.
fn drag(run: bool, t: f64, stage: Stage) -> GloveShow {
    let t = t % DRAG_MS;
    let press = dip(t, (200.0, 380.0), (2560.0, 2760.0));
    let far = if run { 1.0 } else { STROLL } * ease(t, (460.0, 860.0));
    let angle = -0.3 - 2.4 * ease(t, (900.0, 2300.0));
    let stick = stick_at(spot(stage.size), far, angle, stage.size);
    let held = (380.0..2600.0).contains(&t);
    GloveShow {
        hands: vec![Hand {
            at: stick.knob,
            press,
            left: false,
            above: false,
        }],
        rings: ring(stick.center, t - 340.0).into_iter().collect(),
        stick: held.then_some(stick),
        ..GloveShow::default()
    }
}

/// A finger that taps while another one walks; only the tap when the player already walks.
fn second(twice: bool, t: f64, stage: Stage) -> GloveShow {
    let (width, height) = stage.size;
    let low = spot(stage.size).1;
    let left = stage.finger.is_none_or(|finger| finger.0 > width / 2.0);
    let across = if left { 0.3 } else { 0.62 };
    let at = (width * across, low - hand_side(height) * 0.55);
    let shift = |(from, to): (f64, f64)| (from + AGAIN_MS, to + AGAIN_MS);
    let t = t % if twice { TAP_MS + AGAIN_MS } else { TAP_MS };
    let quick = (TAP_DOWN, (460.0, 600.0));
    let press = if twice {
        dip(t, quick.0, quick.1).max(dip(t, shift(quick.0), shift(TAP_UP)))
    } else {
        dip(t, TAP_DOWN, TAP_UP)
    };
    let landed = TAP_DOWN.1 - 40.0;
    let mut rings: Vec<TouchRing> = ring(at, t - landed).into_iter().collect();
    if twice {
        rings.extend(ring(at, t - landed - AGAIN_MS));
    }
    let mut hands = vec![Hand {
        at,
        press,
        left,
        above: false,
    }];
    let stick = stage
        .finger
        .is_none()
        .then(|| stick_at(spot(stage.size), STROLL, -0.5, stage.size));
    if let Some(stick) = stick {
        hands.push(Hand {
            at: stick.knob,
            press: 1.0,
            left: false,
            above: false,
        });
    }
    GloveShow {
        hands,
        rings,
        stick,
        ..GloveShow::default()
    }
}

/// A finger that lands and stays where it is.
fn hold(t: f64, stage: Stage) -> GloveShow {
    let t = t % HOLD_MS;
    let stick = stick_at(spot(stage.size), 0.0, 0.0, stage.size);
    let down = (380.0..1840.0).contains(&t);
    let beat = (t - 340.0).rem_euclid(RING_MS);
    GloveShow {
        hands: vec![Hand {
            at: stick.center,
            press: dip(t, (200.0, 380.0), (1800.0, 2000.0)),
            left: false,
            above: false,
        }],
        rings: ring(stick.center, beat)
            .filter(|_| down)
            .into_iter()
            .collect(),
        stick: down.then_some(stick),
        ..GloveShow::default()
    }
}

/// Two fingers that spread apart, come back and drag together.
fn look(t: f64, stage: Stage) -> GloveShow {
    let t = t % LOOK_MS;
    let (width, height) = stage.size;
    let press = dip(t, (200.0, 380.0), (2960.0, 3160.0));
    let open = ease(t, (480.0, 1000.0)) * (1.0 - ease(t, (1160.0, 1640.0)));
    let slide = ease(t, (1800.0, 2300.0)) - ease(t, (2380.0, 2860.0));
    let reach = width.min(height);
    let half = reach * (0.09 + 0.12 * open);
    let middle = (width / 2.0 + reach * 0.13 * slide, spot(stage.size).1);
    let at = [
        (middle.0 - half, middle.1 + half * 0.4),
        (middle.0 + half, middle.1 - half * 0.4),
    ];
    GloveShow {
        hands: vec![
            Hand {
                at: at[0],
                press,
                left: true,
                above: false,
            },
            Hand {
                at: at[1],
                press,
                left: false,
                above: false,
            },
        ],
        rings: at
            .into_iter()
            .filter_map(|at| ring(at, t - 340.0))
            .collect(),
        ..GloveShow::default()
    }
}

/// A finger that taps `button`, or `keeps` it down, with its hand towards the middle of the screen.
fn tap(button: Rect, keeps: bool, t: f64, stage: Stage) -> GloveShow {
    let t = t % if keeps { HOLD_MS } else { TAP_MS };
    let middle = button.center();
    let at = (middle.x, middle.y + button.h * 0.12);
    let beside = hand_side(stage.size.1) * HAND_BESIDE;
    GloveShow {
        hands: vec![Hand {
            at,
            press: if keeps {
                dip(t, (200.0, 380.0), (1800.0, 2000.0))
            } else {
                dip(t, TAP_DOWN, TAP_UP)
            },
            left: at.0 + beside > stage.size.0,
            above: at.1 + beside > stage.size.1,
        }],
        rings: ring(at, t - TAP_DOWN.1 + 40.0).into_iter().collect(),
        ..GloveShow::default()
    }
}

/// What the glove shows of `gesture` after `age_ms`; nothing while the player's finger already does it.
pub(crate) fn glove_show(gesture: Gesture, age_ms: f64, stage: Stage) -> Option<GloveShow> {
    let busy = stage.finger.is_some();
    let show = match gesture {
        Gesture::Drag { .. } | Gesture::Hold | Gesture::Look if busy => return None,
        Gesture::Drag { run } => drag(run, age_ms, stage),
        Gesture::Second { twice } => second(twice, age_ms, stage),
        Gesture::Hold => hold(age_ms, stage),
        Gesture::Look => look(age_ms, stage),
        Gesture::Tap(button) => tap(button, false, age_ms, stage),
        Gesture::Keep(button) => tap(button, true, age_ms, stage),
    };
    Some(GloveShow {
        side: hand_side(stage.size.1),
        alpha: ease(age_ms, (0.0, FADE_MS)),
        ..show
    })
}

#[cfg(test)]
#[path = "glove.test.rs"]
mod tests;
