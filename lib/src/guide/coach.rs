use iso::guide::{Guide, LESSONS, Lesson, Lessons};
use iso::harvest::HarvestStatus;
use iso::projection::GridPoint;
use iso::services::{AudioService, NormalizedInput, SoundEvent};
use macroquad::prelude::{screen_height, screen_width};

use super::glove::{Gesture, GloveShow, Stage, glove_show};
use super::keys::{KeysShow, action_of, has_keys, keys_show};
use crate::controls;
use crate::game::Game;
use crate::ui::{HudLayout, PackLayout, PackTab};

/// Milliseconds between learning a lesson and being taught the next one.
const BREATH_MS: f64 = 700.0;

/// The room the keys leave under them for the note.
const NOTE_ROOM: f32 = 96.0;

/// Milliseconds a gesture has to be kept up to be learnt.
const fn practice(lesson: Lesson) -> f64 {
    match lesson {
        Lesson::Walk => 700.0,
        Lesson::Run => 500.0,
        Lesson::Look => 300.0,
        _ => 0.0,
    }
}

/// Who teaches the controls: the lesson on screen and what the player has practised.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Coach {
    /// The lesson being taught now.
    pub(crate) lesson: Option<Lesson>,
    /// Real milliseconds it has been taught.
    pub(crate) age_ms: f64,
    /// Real milliseconds left before another one.
    breath_ms: f64,
    /// Real milliseconds each lesson has been practised.
    done_ms: [f64; LESSONS.len()],
}

impl Coach {
    /// Adds a frame of practice of what `does` tells is being done; the lessons learnt with it.
    fn practise(&mut self, frame_ms: f64, does: impl Fn(Lesson) -> bool) -> Vec<Lesson> {
        LESSONS
            .into_iter()
            .filter(|lesson| {
                let done = &mut self.done_ms[*lesson as usize];
                let doing = does(*lesson);
                if doing {
                    *done += frame_ms;
                }
                doing && *done >= practice(*lesson)
            })
            .collect()
    }

    /// Goes on for a frame with `next`, the lesson that can be taught now.
    fn teach(&mut self, next: Option<Lesson>, frame_ms: f64) {
        self.breath_ms = (self.breath_ms - frame_ms).max(0.0);
        let next = next.filter(|_| self.breath_ms <= 0.0);
        if self.lesson == next {
            self.age_ms += frame_ms;
        } else {
            self.lesson = next;
            self.age_ms = 0.0;
        }
    }
}

impl Game {
    /// Whether a lesson has any place on screen now: in the world and with nothing going on.
    pub(super) fn coaching(&self) -> bool {
        self.streams
            && self.clay_skin.is_some()
            && self.maker.is_none()
            && self.intro.is_none()
            && self.mode_choice.is_none()
            && !self.combat.fight.raids.raging()
    }

    /// Whether the player does what `lesson` teaches this frame; `looks`, whether they moved the camera.
    fn does(&self, lesson: Lesson, input: &NormalizedInput, looks: bool) -> bool {
        let free = !self.menu_open();
        let walks = free && input.walk != GridPoint { x: 0.0, y: 0.0 };
        let gathers = free && input.gather_held;
        match lesson {
            Lesson::Walk => walks,
            Lesson::Run => walks && input.run,
            Lesson::Jump => free && input.jump_pressed,
            Lesson::AirJump => {
                free && input.jump_pressed && self.player.vertical_speed.is_some() && !self.jetpack
            }
            Lesson::Harvest => {
                gathers
                    && matches!(
                        self.harvest_status,
                        HarvestStatus::Working { .. } | HarvestStatus::Done { .. }
                    )
            }
            Lesson::Trade => self.shop.is_some(),
            Lesson::Look => free && looks,
            Lesson::Place => {
                let placing = self.combat.placing.as_ref();
                placing.is_some_and(|placing| placing.held.leaving.is_some())
            }
            Lesson::Owned => self.combat.owned.menu.is_some(),
            Lesson::Map => self.clay_hud.minimap_open,
            Lesson::Clock => self.clay_hud.clock_open,
            Lesson::Pack => self.clay_hud.inventory_open,
            Lesson::Builds => {
                self.clay_hud.inventory_open && self.clay_hud.pack_tab == PackTab::Build
            }
            Lesson::Upgrades => false,
        }
    }

    /// Whether what `lesson` teaches can be done where the player is now.
    fn teachable(&self, lesson: Lesson) -> bool {
        let touch = self.touch.visible();
        if !touch && !has_keys(lesson, controls::label) {
            return false;
        }
        if self.menu_open() {
            return lesson == Lesson::Builds && self.clay_hud.inventory_open;
        }
        if self.placing_shown() {
            let placing = self.combat.placing.as_ref();
            return lesson == Lesson::Place && placing.is_some_and(|placing| placing.held.fits);
        }
        match lesson {
            Lesson::Place | Lesson::Upgrades => false,
            Lesson::Owned => self
                .combat
                .owned
                .buttons
                .is_some_and(|buttons| buttons.raise.is_some()),
            Lesson::Trade => self.merchant.is_some(),
            Lesson::Harvest => {
                self.merchant.is_none()
                    && matches!(
                        self.harvest_status,
                        HarvestStatus::Ready { .. }
                            | HarvestStatus::Approaching { .. }
                            | HarvestStatus::Working { .. }
                    )
            }
            Lesson::Map => !self.clay_hud.lacks_compass,
            Lesson::Clock => !self.clay_hud.lacks_clock,
            _ => true,
        }
    }

    /// The coach's share of a frame: marks what the player did with `input` as learnt and picks what comes next.
    pub(crate) fn update_coach(&mut self, input: &NormalizedInput, looks: bool, frame_ms: f64) {
        if self.guide.guide.lessons == Lessons::ALL || !self.coaching() {
            self.guide.coach.teach(None, frame_ms);
            return;
        }
        let mut coach = std::mem::take(&mut self.guide.coach);
        for lesson in coach.practise(frame_ms, |lesson| self.does(lesson, input, looks)) {
            if !self.guide.guide.lessons.learn(lesson) {
                continue;
            }
            self.unsaved_changes = true;
            if coach.lesson == Some(lesson) {
                self.audio.play(SoundEvent::ItemCollect);
                coach.breath_ms = BREATH_MS;
            }
        }
        let next = self
            .guide
            .guide
            .lessons
            .next(|lesson| self.teachable(lesson));
        coach.teach(next, frame_ms);
        self.guide.coach = coach;
    }

    /// The lesson on screen now.
    pub(crate) fn lesson_shown(&self) -> Option<Lesson> {
        self.guide.coach.lesson.filter(|_| self.coaching())
    }

    /// Takes the lesson on screen as learnt, for who does not want it; tells whether there was one.
    pub(crate) fn skip_lesson(&mut self) -> bool {
        let Some(lesson) = self.lesson_shown() else {
            return false;
        };
        self.guide.guide.lessons.learn(lesson);
        self.guide.coach.breath_ms = BREATH_MS;
        self.unsaved_changes = true;
        true
    }

    /// Teaches only `lesson` from now on (scenes).
    pub(crate) fn teach(&mut self, lesson: Lesson) {
        self.guide = super::GuideView::new(Guide {
            lessons: Lessons::ALL.without(lesson),
            ..Guide::over()
        });
    }

    /// How the glove shows `lesson`, on the very button it is about; without touch, only what is clicked.
    fn gesture_of(&self, lesson: Lesson, size: (f32, f32)) -> Option<Gesture> {
        let slots = self.carried.inventory.capacity();
        let touch = self.touch.visible();
        let hud = || HudLayout::new(size.0, size.1, slots, touch);
        Some(match lesson {
            Lesson::Harvest if !touch => Gesture::Keep(hud().action?),
            Lesson::Trade if !touch => Gesture::Tap(hud().action?),
            Lesson::Walk | Lesson::Run | Lesson::Jump | Lesson::AirJump | Lesson::Look
                if !touch =>
            {
                return None;
            }
            Lesson::Walk => Gesture::Drag { run: false },
            Lesson::Run => Gesture::Drag { run: true },
            Lesson::Jump => Gesture::Second { twice: false },
            Lesson::AirJump => Gesture::Second { twice: true },
            Lesson::Harvest | Lesson::Trade => Gesture::Hold,
            Lesson::Look => Gesture::Look,
            Lesson::Place => Gesture::Tap(self.place_layout()?.place),
            Lesson::Owned => Gesture::Tap(self.combat.owned.buttons?.raise?),
            Lesson::Map => Gesture::Tap(hud().compass),
            Lesson::Clock => Gesture::Tap(hud().clock),
            Lesson::Builds if self.clay_hud.inventory_open => {
                let tools = self.carried.belt.carried().len();
                Gesture::Tap(PackLayout::new(size.0, size.1, slots, tools).build)
            }
            Lesson::Pack | Lesson::Builds => Gesture::Tap(hud().backpack?),
            Lesson::Upgrades => return None,
        })
    }

    /// The words of `lesson`: what to do with the fingers, or with the keys the player has mapped.
    pub(crate) fn lesson_text(&self, lesson: Lesson) -> String {
        if self.touch.visible() {
            return iso::i18n::tr(&format!("guide.touch.{}", lesson.key()));
        }
        let key = action_of(lesson).map(controls::label).unwrap_or_default();
        iso::i18n::tr_with(&format!("guide.keys.{}", lesson.key()), &[("key", &key)])
    }

    /// What the guide shows of the keyboard and the mouse this frame, without touch controls.
    pub(crate) fn keys(&self) -> Option<KeysShow> {
        let lesson = self.lesson_shown().filter(|_| !self.touch.visible())?;
        if self.toasts.clears_hud() || self.menu_open() {
            return None;
        }
        let size = (screen_width(), screen_height());
        let foot = (size.0 / 2.0, size.1 - self.lesson_lift() - NOTE_ROOM);
        let age_ms = self.guide.coach.age_ms;
        Some(keys_show(
            lesson,
            age_ms,
            foot,
            controls::label,
            controls::down,
        ))
    }

    /// Pixels the note of a lesson sits over the foot of the screen, to leave the buttons there free.
    pub(super) fn lesson_lift(&self) -> f32 {
        let (width, height) = (screen_width(), screen_height());
        let reach = (width + crate::ui::NOTE_WIDEST) / 2.0;
        self.place_layout()
            .filter(|buttons| self.touch.visible() || reach > buttons.cancel.x)
            .map_or(0.0, |buttons| height - buttons.turn.y)
    }

    /// What the glove shows this frame.
    pub(crate) fn glove(&self) -> Option<GloveShow> {
        if self.toasts.clears_hud() {
            return None;
        }
        let size = (screen_width(), screen_height());
        let stick = self.touch.view(size.0, size.1);
        let stage = Stage {
            size,
            finger: stick.active.then_some(stick.center),
        };
        if let Some((rect, key)) = self.gadget_click(size) {
            if !self.click_ready(key) {
                return None;
            }
            return glove_show(Gesture::Tap(rect), self.guide.click_ms, stage);
        }
        let lesson = self.lesson_shown()?;
        glove_show(
            self.gesture_of(lesson, size)?,
            self.guide.coach.age_ms,
            stage,
        )
    }
}

#[cfg(test)]
#[path = "coach.test.rs"]
mod tests;
