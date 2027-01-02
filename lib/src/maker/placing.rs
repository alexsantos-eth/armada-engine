use iso::maker::{EditedWorld, MakerStep, turned_id};

use crate::combat::{Placing, Plan, place_key};
use crate::game::Game;

/// Whether what the editor holds replaces what is being placed; the build list's own choice stays.
fn takes_over(held: Option<&Plan>, placing: Option<&Plan>) -> bool {
    held != placing && matches!(placing, None | Some(Plan::Free(_)))
}

impl Game {
    /// Keeps what is being placed the same as the entity the editor holds.
    fn follow_editor(&mut self) {
        let held = self
            .maker
            .as_ref()
            .and_then(|session| session.held_blueprint(self.manager.catalog()))
            .map(Plan::Free);
        let placing = self
            .combat
            .placing
            .as_ref()
            .map(|placing| &placing.held.plan);
        if !takes_over(held.as_ref(), placing) {
            return;
        }
        match held {
            Some(plan) => self.start_placing(plan),
            None => self.combat.placing = None,
        }
    }

    /// Has the ghost follow the editor's tool and answers its buttons, if they `showed` when the frame began.
    pub(crate) fn update_editor_placing(&mut self, showed: bool) {
        self.follow_editor();
        let Some(layout) = self.place_layout().filter(|_| showed) else {
            return;
        };
        let on_menu = |x, y| {
            self.maker
                .as_ref()
                .is_some_and(|session| session.covers(x, y))
        };
        let press = crate::game::shop::pointer_taps()
            .into_iter()
            .filter(|(x, y)| !on_menu(*x, *y))
            .find_map(|(x, y)| layout.press_at(x, y))
            .or_else(place_key);
        if let Some(press) = press {
            self.press_placing(press);
        }
    }

    /// Goes on to the next look of `plan`; the editor's entity turns to its other axis.
    pub(crate) fn turn_plan(&mut self, plan: &mut Plan) {
        let Plan::Free(id) = plan else {
            return plan.turn(&self.building);
        };
        let mut world = EditedWorld {
            manager: &mut self.manager,
            dressing: self.terrain_look.dressing_mut(),
        };
        if let Some(session) = self.maker.as_mut()
            && session.turn(&mut world)
            && let Some(turned) = session.held_blueprint(world.manager.catalog())
        {
            *id = turned;
        }
    }

    /// Whether `plan` has another look to change to.
    pub(crate) fn plan_turns(&self, plan: &Plan) -> bool {
        match plan {
            Plan::Free(id) => turned_id(id).is_some_and(|turned| self.blueprint(&turned).is_some()),
            _ => plan.looks(&self.building) > 1,
        }
    }

    /// The chunk of what the editor is about to put up as it is now, to take it back.
    pub(crate) fn editor_step(&mut self, placing: &Placing) -> Option<MakerStep> {
        if self.maker.is_none() || !matches!(placing.held.plan, Plan::Free(_)) {
            return None;
        }
        let world = EditedWorld {
            manager: &mut self.manager,
            dressing: self.terrain_look.dressing_mut(),
        };
        let mut step = MakerStep::new(&world);
        step.keep(&world, placing.held.cell);
        Some(step)
    }
}

#[cfg(test)]
#[path = "placing.test.rs"]
mod tests;
