use iso::building::{PLACING, fits_by_hand, in_the_way};
use iso::combat::{StructureKind, stood_blueprint};
use iso::entities::{Entity, EntityBlueprint, get_shape_footprint};
use iso::grid::WorldCoord;
use iso::inventory::Tools;
use iso::items::ToolPerk;
use iso::player::physics::{PLAYER_MAX_CLIMB, can_stand_on};
use iso::projection::{GridPoint, ProjectionConfig, project_block};
use iso::scene_order::DrawKey;
use iso::services::{AudioService, SoundEvent};
use iso_engine::building::{Placing as Held, PlacingPlayer, PlacingStep};
use iso_engine::game::GhostStyle;
use macroquad::prelude::{Color, Rect, screen_height, screen_width};

use super::plan::Plan;
use super::session::point_of;
use crate::assets::sprites::SpriteDraw;
use crate::controls::{self, Action};
use crate::game::Game;
use crate::game::frame::FrameView;
use crate::game::ground::ChunkGround;

/// The sides of the button that builds and of the one that gives up, and the gaps around and between them.
const PLACE_SIZE: f32 = 84.0;
const CANCEL_SIZE: f32 = 56.0;
const EDGE: f32 = 28.0;
const BETWEEN: f32 = 16.0;
/// How what is being placed is shown.
const GHOST: GhostStyle = GhostStyle::DEFAULT;
/// The tint of what already stands where the ghost does not fit.
pub(crate) const BLOCKER_TINT: Color = Color::new(1.0, 0.4, 0.34, 1.0);

/// What the player is choosing a place for: it goes where they stand, and up once they walk off it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Placing {
    /// The plan in hand, where it goes and the player getting off it.
    pub(crate) held: Held<Plan>,
    /// The ids of what stands on its cells, while it does not fit.
    pub(crate) blockers: Vec<String>,
    /// Where the outline of each of its cells shows this frame.
    pub(crate) marks: Vec<Rect>,
}

/// What a press on the buttons of a structure being placed asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlacePress {
    Build,
    Cancel,
    /// Changes its look.
    Turn,
}

/// Where the buttons are, in the corner the action button of a desktop takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PlaceLayout {
    pub(crate) place: Rect,
    pub(crate) cancel: Rect,
    /// The one that changes its look, over the one that builds.
    pub(crate) turn: Rect,
}

impl PlaceLayout {
    /// The buttons on a screen of `width` by `height`.
    pub(crate) fn new(width: f32, height: f32) -> Self {
        let bottom = height - EDGE;
        let place = Rect::new(
            width - EDGE - PLACE_SIZE,
            bottom - PLACE_SIZE,
            PLACE_SIZE,
            PLACE_SIZE,
        );
        Self {
            place,
            cancel: Rect::new(
                place.x - BETWEEN - CANCEL_SIZE,
                bottom - CANCEL_SIZE,
                CANCEL_SIZE,
                CANCEL_SIZE,
            ),
            turn: Rect::new(
                place.right() - CANCEL_SIZE,
                place.y - BETWEEN - CANCEL_SIZE,
                CANCEL_SIZE,
                CANCEL_SIZE,
            ),
        }
    }

    /// What a press at `(x, y)` asks for, if it lands on a button.
    pub(crate) fn press_at(&self, x: f32, y: f32) -> Option<PlacePress> {
        let on = |rect: Rect| rect.contains(macroquad::prelude::vec2(x, y));
        if on(self.place) {
            Some(PlacePress::Build)
        } else if on(self.turn) {
            Some(PlacePress::Turn)
        } else {
            on(self.cancel).then_some(PlacePress::Cancel)
        }
    }

    /// The rectangles a touch neither walks nor jumps from.
    pub(crate) fn blocks(&self) -> [Rect; 3] {
        [self.place, self.cancel, self.turn]
    }
}

/// What a keyboard asks for while something is being placed.
pub(crate) fn place_key() -> Option<PlacePress> {
    if controls::pressed(Action::Gather) || controls::pressed(Action::Confirm) {
        Some(PlacePress::Build)
    } else if controls::pressed(Action::Turn) {
        Some(PlacePress::Turn)
    } else {
        controls::pressed(Action::Back).then_some(PlacePress::Cancel)
    }
}

/// The rectangle the outline of `cell` fills, `ground` blocks up.
fn mark_of(cell: WorldCoord, ground: i32, projection: ProjectionConfig) -> Rect {
    let middle = GridPoint {
        x: f64::from(cell.x) + 0.5,
        y: f64::from(cell.y) + 0.5,
    };
    let at = project_block(middle, f64::from(ground), projection);
    let (wide, high) = (projection.tile_width as f32, projection.tile_height as f32);
    Rect::new(
        at.screen_x as f32 - wide / 2.0,
        at.screen_y as f32 - high / 2.0,
        wide,
        high,
    )
}

impl Game {
    /// The blueprint called `id`.
    pub(crate) fn blueprint(&self, id: &str) -> Option<&EntityBlueprint> {
        self.manager
            .catalog()
            .entities
            .iter()
            .find(|blueprint| blueprint.id == id)
    }

    /// Whether a tool the player carries takes something off the price of building.
    pub(crate) fn builds_cheap(&self) -> bool {
        self.carried
            .belt
            .has_perk(ToolPerk::Thrift, None, &self.items)
    }

    /// The structure of `kind` at `level` as it would stand on `cell`, if it fits there.
    pub(crate) fn fitted(
        &self,
        kind: StructureKind,
        level: u8,
        cell: WorldCoord,
    ) -> Option<Entity> {
        let base = &self.combat.catalog.level(kind, level)?.blueprint;
        let stand = self.combat.fight.stand_on(cell);
        let blueprint = self.blueprint(&stood_blueprint(kind, base, stand))?;
        let ground = fits_by_hand(&self.manager, cell, blueprint)?;
        Some(Entity::new(cell.x, cell.y, blueprint, ground))
    }

    /// Starts choosing a place for `plan`.
    pub(crate) fn start_placing(&mut self, plan: Plan) {
        let held = self.take_in_hand(plan);
        self.combat.placing = Some(Placing {
            blockers: self.blockers_of(&held),
            held,
            marks: Vec::new(),
        });
    }

    /// `plan` under the player.
    fn take_in_hand(&self, plan: Plan) -> Held<Plan> {
        let shape = (
            self.plan_size(&plan),
            plan.surface(&self.building).is_some(),
        );
        Held::new(&PLACING, plan, shape, self.hero_point(), |plan, cell| {
            self.plan_goes(plan, cell)
        })
    }

    /// Whether `plan` can go up on `cell`.
    fn plan_goes(&self, plan: &Plan, cell: WorldCoord) -> bool {
        self.plan_fits(plan, cell) && self.plan_allowed(plan, cell)
    }

    /// The ids of what stands where `held` goes, while it does not fit.
    fn blockers_of(&self, held: &Held<Plan>) -> Vec<String> {
        match self.plan_blueprint(&held.plan, held.cell) {
            Some(blueprint) if !held.fits => in_the_way(&self.manager, held.cell, blueprint),
            _ => Vec::new(),
        }
    }

    /// The blocks up to the cell `to`, if the player can walk there.
    fn climb_to(&self, to: WorldCoord) -> Option<i32> {
        let ground = ChunkGround {
            manager: &self.manager,
        };
        let stands = self.player.elevation;
        let climb = f64::from(self.manager.column_at(to.x, to.y)?.elevation) - stands;
        (climb.abs() <= PLAYER_MAX_CLIMB && can_stand_on(&ground, to.x, to.y, stands))
            .then_some(climb.round() as i32)
    }

    /// Whether the button that builds is held down.
    fn holds_place(&self) -> bool {
        let pressed = self
            .place_layout()
            .is_some_and(|layout| crate::game::shop::pointer_on(layout.place));
        self.combat.scripted_hold
            || pressed
            || controls::down(Action::Gather)
            || controls::down(Action::Confirm)
    }

    /// Keeps what is being placed under the player, or walks them off it once confirmed; `walk` is their stick.
    pub(crate) fn follow_placing(&mut self, walk: &mut GridPoint, elapsed_ms: f64) {
        let Some(mut placing) = self.combat.placing.take() else {
            return;
        };
        placing.held.size = self.plan_size(&placing.held.plan);
        let player = PlacingPlayer {
            at: self.hero_point(),
            steers: walk.x != 0.0 || walk.y != 0.0,
            holds: self.holds_place(),
        };
        let goes = |plan: &Plan, cell| self.plan_goes(plan, cell);
        match placing.held.follow(&PLACING, player, elapsed_ms, goes) {
            PlacingStep::Raises => return self.raise_placing(placing),
            PlacingStep::Walks(way) => *walk = way,
            PlacingStep::Waits => {}
            PlacingStep::Stuck => {
                let _ = self.refuse_build("build.no_room");
            }
        }
        placing.blockers = self.blockers_of(&placing.held);
        self.combat.placing = Some(placing);
    }

    /// Puts up what the player walked off and goes on with the next one, while they can pay for it.
    fn raise_placing(&mut self, mut placing: Placing) {
        let before = self.editor_step(&placing);
        let (plan, cell) = (placing.held.plan.clone(), placing.held.cell);
        let mut in_line = placing.held.laying;
        if self.can_pay(&plan) && self.put_plan(&plan, cell) {
            if let (Some(session), Some(step)) = (self.maker.as_mut(), before) {
                session.remember(step);
            }
            self.pay_plan(&plan);
            self.celebrate_build();
            in_line = plan.runs_on(&self.building);
        } else {
            let _ = self.refuse_build("build.no_room");
        }
        placing.held.raised(in_line);
        if self.plans_left(&plan) > 0 {
            placing.held.fits = self.plan_goes(&plan, cell);
            placing.blockers = self.blockers_of(&placing.held);
            self.combat.placing = Some(placing);
        }
    }

    /// Whether the buttons of a structure being placed are on screen.
    pub(crate) fn placing_shown(&self) -> bool {
        self.combat.placing.is_some() && !self.menu_open()
    }

    /// Where those buttons are now, while they show.
    pub(crate) fn place_layout(&self) -> Option<PlaceLayout> {
        self.placing_shown()
            .then(|| PlaceLayout::new(screen_width(), screen_height()))
    }

    /// Confirms what is being placed, gives it up or changes its look; confirmed, the player walks off it first.
    pub(crate) fn press_placing(&mut self, press: PlacePress) {
        let Some(mut placing) = self.combat.placing.take() else {
            return;
        };
        match press {
            PlacePress::Cancel => {
                self.audio.play(SoundEvent::InventoryClose);
                if let (Plan::Free(_), Some(session)) = (&placing.held.plan, self.maker.as_mut()) {
                    session.put_down();
                }
                return;
            }
            _ if placing.held.leaving.is_some() => {}
            PlacePress::Turn => {
                let (mut plan, laying) = (placing.held.plan, placing.held.laying);
                self.turn_plan(&mut plan);
                placing.held = self.take_in_hand(plan);
                placing.held.laying = laying;
                placing.blockers = self.blockers_of(&placing.held);
                self.audio.play(SoundEvent::ItemDrop);
            }
            PlacePress::Build => match self.confirm_placing(&mut placing.held) {
                Err(refusal) => {
                    let _ = self.refuse_build(&refusal);
                }
                Ok(true) => return self.raise_placing(placing),
                Ok(false) => self.audio.play(SoundEvent::ItemDrop),
            },
        }
        self.combat.placing = Some(placing);
    }

    /// Has the player leave what is being placed; tells whether it goes up at once, or why it cannot go up.
    fn confirm_placing(&self, held: &mut Held<Plan>) -> Result<bool, String> {
        if !self.can_pay(&held.plan) {
            return Err("build.short".to_owned());
        }
        if !self.plan_allowed(&held.plan, held.cell) {
            let group = held.plan.listed(&self.building);
            let needs = group.and_then(|(group, _)| group.needs.clone());
            return Err(format!("build.needs.{}", needs.unwrap_or_default()));
        }
        held.fits = self.plan_fits(&held.plan, held.cell);
        let climb = |to| self.climb_to(to);
        match held.confirm(&PLACING, self.hero_point(), climb) {
            PlacingStep::Raises => Ok(true),
            PlacingStep::Stuck if held.fits && matches!(held.plan, Plan::Free(_)) => Ok(true),
            PlacingStep::Stuck => Err("build.no_room".to_owned()),
            PlacingStep::Waits | PlacingStep::Walks(_) => Ok(false),
        }
    }

    /// Whether the entity called `id` stands where what is being placed does not fit.
    pub(crate) fn blocks_placing(&self, id: &str) -> bool {
        let blockers = self
            .combat
            .placing
            .as_ref()
            .map(|placing| &placing.blockers);
        blockers.is_some_and(|ids| ids.iter().any(|one| one == id))
    }

    /// Queues the ghost of what is being placed unless it stands there already, and its outline.
    pub(crate) fn collect_ghost(&mut self, view: &FrameView) {
        let Some(placing) = self.combat.placing.as_ref() else {
            return;
        };
        let held = &placing.held;
        let (cell, fits, projection) = (held.cell, held.fits, view.projection);
        let look = self
            .plan_blueprint(&held.plan, cell)
            .map(|blueprint| (blueprint.asset.sprite.clone(), blueprint.shape.clone()));
        let Some(ground) = self
            .manager
            .column_at(cell.x, cell.y)
            .map(|column| column.elevation)
        else {
            return;
        };
        let cells = look
            .as_ref()
            .map_or_else(|| vec![cell], |(_, shape)| get_shape_footprint(cell, shape));
        let built = (held.laying && held.leaving.is_none())
            || self.combat.fight.structure_at(cell).is_some();
        if let Some((sprite, _)) = look.filter(|_| !built) {
            self.push_ghost(&sprite, (&cells, ground), fits, projection);
        }
        let marks = cells
            .into_iter()
            .map(|cell| mark_of(cell, ground, projection))
            .collect();
        if let Some(placing) = self.combat.placing.as_mut() {
            placing.marks = marks;
        }
    }

    /// Queues `sprite` standing on `cells`, see-through; red where it does not fit.
    fn push_ghost(
        &mut self,
        sprite: &str,
        (cells, ground): (&[WorldCoord], i32),
        fits: bool,
        projection: ProjectionConfig,
    ) {
        let (Some(anchor), Some(front)) = (cells.first(), cells.last()) else {
            return;
        };
        let middle = GridPoint {
            x: f64::from(anchor.x) + 0.5,
            y: f64::from(anchor.y) + 0.5,
        };
        let foot = project_block(middle, f64::from(ground), projection);
        let at = iso::projection::ScreenPoint {
            x: foot.screen_x,
            y: foot.screen_y,
        };
        let texture = self.atlas.asset(sprite).map(|asset| asset.texture);
        let standing = self.atlas.standing(sprite, at, projection.tile_width);
        let (Some(texture), Some((frame, layout))) = (texture, standing) else {
            return;
        };
        let key = self.figure_draw_key(point_of(*front), f64::from(ground), projection.tile_height);
        let key = DrawKey {
            depth: key.depth + GHOST.ahead * projection.tile_height,
            ..key
        };
        let tint = if fits { GHOST.tint } else { GHOST.taken_tint };
        self.draws
            .push(SpriteDraw::tinted(key, texture, frame, layout, tint));
    }
}

#[cfg(test)]
#[path = "placing.test.rs"]
mod tests;
