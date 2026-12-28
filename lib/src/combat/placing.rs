use iso::building::fits_by_hand;
use iso::combat::{StructureKind, stood_blueprint};
use iso::entities::{Entity, EntityBlueprint, get_shape_footprint};
use iso::grid::WorldCoord;
use iso::items::ToolPerk;
use iso::player::physics::get_player_column;
use iso::projection::{GridPoint, ProjectionConfig, project_block};
use iso::scene_order::DrawKey;
use iso::services::{AudioService, SoundEvent};
use macroquad::prelude::{
    Color, KeyCode, Rect, is_key_down, is_key_pressed, screen_height, screen_width,
};

use super::plan::Plan;
use super::session::{heading_of, point_of};
use crate::assets::sprites::SpriteDraw;
use crate::game::Game;
use crate::game::frame::FrameView;

/// The share of a heading along an axis from which it aims at the next cell of that axis.
const AIM_TURNS: f64 = 0.38;
/// Columns the player walks the new way before the structure changes sides, and the cells it may lag behind.
const AIM_HOLDS: f64 = 0.6;
const AIM_LAGS: i32 = 1;
/// Columns the camera leans towards that cell, and the half-life of the lean, in milliseconds.
const LEAN: f64 = 0.5;
const LEAN_HALF_MS: f64 = 160.0;
/// The sides of the button that builds and of the one that gives up, and the gaps around and between them.
const PLACE_SIZE: f32 = 84.0;
const CANCEL_SIZE: f32 = 56.0;
const EDGE: f32 = 28.0;
const BETWEEN: f32 = 16.0;
/// Tiles towards the viewer the ghost sorts ahead, so the grass in front does not hide it.
const GHOST_AHEAD: f64 = 0.45;
/// The tint of the ghost of a structure where it fits and where it does not.
const GHOST_TINT: Color = Color::new(1.0, 1.0, 1.0, 0.82);
const TAKEN_TINT: Color = Color::new(1.0, 0.45, 0.38, 0.7);

/// What the player is choosing a place for: it goes beside them until they confirm it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Placing {
    pub(crate) plan: Plan,
    /// The cell next to the player it is on, the side of the player that is, and its own anchor.
    pub(crate) near: WorldCoord,
    pub(crate) side: (i32, i32),
    pub(crate) cell: WorldCoord,
    /// Where the player last looked at that cell, from which its walk another way is measured.
    pub(crate) held: GridPoint,
    /// Whether it fits there and what its shelf needs stands nearby.
    pub(crate) fits: bool,
    /// Whether one is up already and more go down as the player walks, while the button is held.
    pub(crate) laying: bool,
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

/// The cell next to the one under `at` towards `heading`.
pub(crate) fn aimed_cell(at: GridPoint, heading: GridPoint) -> WorldCoord {
    let long = heading.x.hypot(heading.y).max(1e-6);
    let step = |way: f64| match way / long {
        way if way > AIM_TURNS => 1,
        way if way < -AIM_TURNS => -1,
        _ => 0,
    };
    let under = get_player_column(at);
    WorldCoord {
        x: under.x + step(heading.x),
        y: under.y + step(heading.y),
    }
}

/// Where a structure at `cell` goes for a player now at `at` who looks to `heading`, and the new hold.
pub(crate) fn follow_cell(
    (cell, held): (WorldCoord, GridPoint),
    at: GridPoint,
    heading: GridPoint,
) -> (WorldCoord, GridPoint) {
    let aimed = aimed_cell(at, heading);
    if aimed == cell {
        return (cell, at);
    }
    let under = get_player_column(at);
    let lag = (cell.x - under.x).abs().max((cell.y - under.y).abs());
    let walked = (at.x - held.x).hypot(at.y - held.y);
    if cell == under || lag > AIM_LAGS || walked >= AIM_HOLDS {
        (aimed, at)
    } else {
        (cell, held)
    }
}

/// How far the camera leans after `elapsed_ms`, from `lean` towards what `heading` asks, or back without one.
pub(crate) fn leaned(lean: GridPoint, heading: Option<GridPoint>, elapsed_ms: f64) -> GridPoint {
    let to = heading.map_or(GridPoint { x: 0.0, y: 0.0 }, |heading| {
        let long = heading.x.hypot(heading.y).max(1e-6) / LEAN;
        GridPoint {
            x: heading.x / long,
            y: heading.y / long,
        }
    });
    let left = 0.5_f64.powf(elapsed_ms.max(0.0) / LEAN_HALF_MS);
    GridPoint {
        x: to.x + (lean.x - to.x) * left,
        y: to.y + (lean.y - to.y) * left,
    }
}

/// What a keyboard asks for while something is being placed.
pub(crate) fn place_key() -> Option<PlacePress> {
    let pressed = |keys: &[KeyCode]| keys.iter().any(|key| is_key_pressed(*key));
    if pressed(&[KeyCode::E, KeyCode::Enter]) {
        Some(PlacePress::Build)
    } else if pressed(&[KeyCode::R]) {
        Some(PlacePress::Turn)
    } else {
        pressed(&[KeyCode::Escape]).then_some(PlacePress::Cancel)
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
            .toolbelt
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
        let held = self.hero_point();
        let near = aimed_cell(held, heading_of(self.animation.facing()));
        let mut placing = Placing {
            plan,
            near,
            side: (0, 0),
            cell: near,
            held,
            fits: false,
            laying: false,
            marks: Vec::new(),
        };
        self.anchor_placing(&mut placing);
        self.combat.placing = Some(placing);
    }

    /// Puts what is being placed beside the player, on the side of the cell it is on, and sees if it fits.
    fn anchor_placing(&self, placing: &mut Placing) {
        let under = get_player_column(self.hero_point());
        placing.side = (placing.near.x - under.x, placing.near.y - under.y);
        placing.cell = self.plan_anchor(&placing.plan, under, placing.side);
        self.check_placing(placing);
    }

    /// Sees whether what is being placed can go up where it is.
    fn check_placing(&self, placing: &mut Placing) {
        placing.fits = self.plan_fits(&placing.plan, placing.cell)
            && self.plan_allowed(&placing.plan, placing.cell);
    }

    /// Whether the button that builds is held down.
    fn holds_place(&self) -> bool {
        let pressed = self
            .place_layout()
            .is_some_and(|layout| crate::game::shop::pointer_on(layout.place));
        self.combat.scripted_hold
            || pressed
            || is_key_down(KeyCode::E)
            || is_key_down(KeyCode::Enter)
    }

    /// Keeps what is being placed beside the player, who has to walk a bit to have it change sides.
    pub(crate) fn follow_placing(&mut self) {
        let Some(mut placing) = self.combat.placing.take() else {
            return;
        };
        let at = self.hero_point();
        if placing.laying {
            if self.holds_place() {
                self.lay_on(placing, at);
            }
            return;
        }
        let heading = heading_of(self.animation.facing());
        let (near, held) = follow_cell((placing.near, placing.held), at, heading);
        placing.held = held;
        if near == placing.near {
            self.check_placing(&mut placing);
        } else {
            placing.near = near;
            self.anchor_placing(&mut placing);
        }
        self.combat.placing = Some(placing);
    }

    /// Goes on laying on the same side of the player as they walk, while they can pay.
    fn lay_on(&mut self, mut placing: Placing, at: GridPoint) {
        let under = get_player_column(at);
        placing.cell = WorldCoord {
            x: under.x + placing.side.0,
            y: under.y + placing.side.1,
        };
        self.check_placing(&mut placing);
        if placing.fits {
            if !self.can_pay(&placing.plan) {
                let _ = self.refuse_build("build.short");
                return;
            }
            if self.put_plan(&placing.plan, placing.cell) {
                self.pay_plan(&placing.plan);
                self.audio.play(SoundEvent::ItemDrop);
                self.unsaved_changes = true;
            }
            self.check_placing(&mut placing);
        }
        self.combat.placing = Some(placing);
    }

    /// Leans the view towards the structure being placed and tells how far, in columns.
    pub(crate) fn placing_lean(&mut self, elapsed_ms: f64) -> GridPoint {
        let placing = self.combat.placing.is_some();
        let heading = placing.then(|| heading_of(self.animation.facing()));
        self.combat.lean = leaned(self.combat.lean, heading, elapsed_ms);
        self.combat.lean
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

    /// Builds what is being placed, gives it up or changes its look; built, there is nothing left to place.
    pub(crate) fn press_placing(&mut self, press: PlacePress) {
        let Some(mut placing) = self.combat.placing.take() else {
            return;
        };
        match press {
            PlacePress::Cancel => self.audio.play(SoundEvent::InventoryClose),
            PlacePress::Turn => {
                placing.plan.turn(&self.building);
                self.anchor_placing(&mut placing);
                self.audio.play(SoundEvent::ItemDrop);
                self.combat.placing = Some(placing);
            }
            PlacePress::Build => {
                let refusal = if !self.can_pay(&placing.plan) {
                    Some("build.short".to_owned())
                } else if !self.plan_allowed(&placing.plan, placing.cell) {
                    let group = placing.plan.listed(&self.building);
                    let needs = group.and_then(|(group, _)| group.needs.clone());
                    Some(format!("build.needs.{}", needs.unwrap_or_default()))
                } else {
                    (!self.put_plan(&placing.plan, placing.cell))
                        .then(|| "build.no_room".to_owned())
                };
                if let Some(refusal) = refusal {
                    let _ = self.refuse_build(&refusal);
                    self.combat.placing = Some(placing);
                    return;
                }
                self.pay_plan(&placing.plan);
                self.celebrate_build();
                if placing.plan.runs_on(&self.building) {
                    placing.laying = true;
                    self.combat.placing = Some(placing);
                }
            }
        }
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
        let built = placing.laying || self.combat.fight.structure_at(cell).is_some();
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
