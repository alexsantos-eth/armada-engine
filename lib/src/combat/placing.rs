use iso::building::{anchor_under, fits_by_hand, in_the_way, is_off, way_out};
use iso::combat::{StructureKind, stood_blueprint};
use iso::entities::{Entity, EntityBlueprint, get_shape_footprint};
use iso::grid::WorldCoord;
use iso::inventory::Tools;
use iso::items::ToolPerk;
use iso::player::physics::{PLAYER_MAX_CLIMB, can_stand_on};
use iso::projection::{GridPoint, ProjectionConfig, project_block};
use iso::scene_order::DrawKey;
use iso::services::{AudioService, SoundEvent};
use macroquad::prelude::{Color, Rect, screen_height, screen_width};

use super::plan::Plan;
use super::session::{point_of, way_to};
use crate::assets::sprites::SpriteDraw;
use crate::controls::{self, Action};
use crate::game::Game;
use crate::game::frame::FrameView;
use crate::game::ground::ChunkGround;

/// Milliseconds the player has to walk off a structure before it is given up.
const LEAVES_MS: f64 = 2500.0;
/// The sides of the button that builds and of the one that gives up, and the gaps around and between them.
const PLACE_SIZE: f32 = 84.0;
const CANCEL_SIZE: f32 = 56.0;
const EDGE: f32 = 28.0;
const BETWEEN: f32 = 16.0;
/// Tiles towards the viewer the ghost sorts ahead, so the grass in front does not hide it.
const GHOST_AHEAD: f64 = 0.45;
/// The tint of the ghost of a structure where it fits and where it does not.
const GHOST_TINT: Color = Color::new(1.0, 1.0, 1.0, 0.55);
const TAKEN_TINT: Color = Color::new(1.0, 0.45, 0.38, 0.5);
/// The tint of what already stands where the ghost does not fit.
pub(crate) const BLOCKER_TINT: Color = Color::new(1.0, 0.4, 0.34, 1.0);

/// What the player is choosing a place for: it goes where they stand, and up once they walk off it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Placing {
    pub(crate) plan: Plan,
    /// Its anchor, with the player in the middle of its cells.
    pub(crate) cell: WorldCoord,
    /// Whether it fits there and what its shelf needs stands nearby.
    pub(crate) fits: bool,
    /// The ids of what stands on its cells, while it does not fit.
    pub(crate) blockers: Vec<String>,
    /// The way off its cells, once confirmed.
    pub(crate) leaving: Option<Leaving>,
    /// Whether more go down as the player walks, while the button is held.
    pub(crate) laying: bool,
    /// Where the outline of each of its cells shows this frame.
    pub(crate) marks: Vec<Rect>,
}

/// How the player gets off the cells of what they confirmed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Leaving {
    /// The cell they walk to on their own; `None` while they lay a line and walk it themselves.
    pub(crate) to: Option<WorldCoord>,
    /// Milliseconds left to get there.
    pub(crate) left_ms: f64,
}

/// What walking off the cells of a structure comes to this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Exit {
    /// They are off: it goes up.
    Clear,
    /// They still walk, this way if they do not steer.
    Walks(Option<GridPoint>),
    /// They cannot get out.
    Stuck,
}

impl Leaving {
    /// What it comes to for a player at `at` over `cell`, who steers or not, `elapsed_ms` later.
    pub(crate) fn advance(
        &mut self,
        (at, steers): (GridPoint, bool),
        (cell, size): (WorldCoord, (i32, i32)),
        elapsed_ms: f64,
    ) -> Exit {
        if is_off(at, cell, size) {
            return Exit::Clear;
        }
        let Some(to) = self.to.filter(|_| !steers) else {
            return Exit::Walks(None);
        };
        self.left_ms -= elapsed_ms;
        if self.left_ms <= 0.0 {
            return Exit::Stuck;
        }
        Exit::Walks(Some(way_to(at, point_of(to))))
    }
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
        let cell = anchor_under(self.hero_point(), self.plan_size(&plan), None);
        let mut placing = Placing {
            plan,
            cell,
            fits: false,
            blockers: Vec::new(),
            leaving: None,
            laying: false,
            marks: Vec::new(),
        };
        self.check_placing(&mut placing);
        self.combat.placing = Some(placing);
    }

    /// Sees whether what is being placed can go up where it is.
    fn check_placing(&self, placing: &mut Placing) {
        placing.fits = self.plan_fits(&placing.plan, placing.cell)
            && self.plan_allowed(&placing.plan, placing.cell);
        placing.blockers = match self.plan_blueprint(&placing.plan, placing.cell) {
            Some(blueprint) if !placing.fits => in_the_way(&self.manager, placing.cell, blueprint),
            _ => Vec::new(),
        };
    }

    /// The nearest cell beside what is being placed the player can walk out to.
    fn exit_of(&self, placing: &Placing) -> Option<WorldCoord> {
        let ground = ChunkGround {
            manager: &self.manager,
        };
        let stands = self.player.elevation;
        let climb = |to: WorldCoord| {
            let top = self.manager.column_at(to.x, to.y)?.elevation;
            let climb = f64::from(top) - stands;
            (climb.abs() <= PLAYER_MAX_CLIMB && can_stand_on(&ground, to.x, to.y, stands))
                .then_some(climb.round() as i32)
        };
        let size = self.plan_size(&placing.plan);
        way_out(self.hero_point(), placing.cell, size, climb)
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
        let (at, size) = (self.hero_point(), self.plan_size(&placing.plan));
        let lays = placing.laying && self.holds_place();
        placing.leaving = placing.leaving.filter(|one| lays || one.to.is_some());
        if let Some(leaving) = placing.leaving.as_mut() {
            let steers = walk.x != 0.0 || walk.y != 0.0;
            match leaving.advance((at, steers), (placing.cell, size), elapsed_ms) {
                Exit::Clear => return self.raise_placing(placing),
                Exit::Walks(way) => *walk = way.unwrap_or(*walk),
                Exit::Stuck => {
                    placing.leaving = None;
                    let _ = self.refuse_build("build.no_room");
                }
            }
            self.combat.placing = Some(placing);
            return;
        }
        placing.laying = lays;
        placing.cell = anchor_under(at, size, (!lays).then_some(placing.cell));
        self.check_placing(&mut placing);
        if lays && placing.fits {
            if placing.plan.surface(&self.building).is_some() {
                return self.raise_placing(placing);
            }
            placing.leaving = Some(Leaving {
                to: None,
                left_ms: LEAVES_MS,
            });
        }
        self.combat.placing = Some(placing);
    }

    /// Puts up what the player walked off and goes on with the next one, while they can pay for it.
    fn raise_placing(&mut self, mut placing: Placing) {
        placing.leaving = None;
        let before = self.editor_step(&placing);
        if self.can_pay(&placing.plan) && self.put_plan(&placing.plan, placing.cell) {
            if let (Some(session), Some(step)) = (self.maker.as_mut(), before) {
                session.remember(step);
            }
            self.pay_plan(&placing.plan);
            self.celebrate_build();
            placing.laying = placing.plan.runs_on(&self.building);
        } else {
            let _ = self.refuse_build("build.no_room");
        }
        if self.plans_left(&placing.plan) > 0 {
            self.check_placing(&mut placing);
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
                if let (Plan::Free(_), Some(session)) = (&placing.plan, self.maker.as_mut()) {
                    session.put_down();
                }
                return;
            }
            _ if placing.leaving.is_some() => {}
            PlacePress::Turn => {
                self.turn_plan(&mut placing.plan);
                let size = self.plan_size(&placing.plan);
                placing.cell = anchor_under(self.hero_point(), size, None);
                self.check_placing(&mut placing);
                self.audio.play(SoundEvent::ItemDrop);
            }
            PlacePress::Build => match self.confirm_placing(&placing) {
                Err(refusal) => {
                    let _ = self.refuse_build(&refusal);
                }
                Ok(None) => return self.raise_placing(placing),
                Ok(leaving) => {
                    self.audio.play(SoundEvent::ItemDrop);
                    placing.leaving = leaving;
                }
            },
        }
        self.combat.placing = Some(placing);
    }

    /// How the player leaves what is being placed, nothing for the ground they may stay on, or why it cannot go up.
    fn confirm_placing(&self, placing: &Placing) -> Result<Option<Leaving>, String> {
        if !self.can_pay(&placing.plan) {
            return Err("build.short".to_owned());
        }
        if !self.plan_allowed(&placing.plan, placing.cell) {
            let group = placing.plan.listed(&self.building);
            let needs = group.and_then(|(group, _)| group.needs.clone());
            return Err(format!("build.needs.{}", needs.unwrap_or_default()));
        }
        if !self.plan_fits(&placing.plan, placing.cell) {
            return Err("build.no_room".to_owned());
        }
        if placing.plan.surface(&self.building).is_some() {
            return Ok(None);
        }
        let to = match self.exit_of(placing) {
            None if matches!(placing.plan, Plan::Free(_)) => return Ok(None),
            exit => exit.ok_or("build.no_room")?,
        };
        Ok(Some(Leaving {
            to: Some(to),
            left_ms: LEAVES_MS,
        }))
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
        let (cell, fits, projection) = (placing.cell, placing.fits, view.projection);
        let look = self
            .plan_blueprint(&placing.plan, cell)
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
        let built = (placing.laying && placing.leaving.is_none())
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
            depth: key.depth + GHOST_AHEAD * projection.tile_height,
            ..key
        };
        let tint = if fits { GHOST_TINT } else { TAKEN_TINT };
        self.draws
            .push(SpriteDraw::tinted(key, texture, frame, layout, tint));
    }
}

#[cfg(test)]
#[path = "placing.test.rs"]
mod tests;
