use iso::assets::{SpriteLayout, ink_layout};
use iso::combat::{
    Ailment, BoonKind, POISE_TICKS, RaiderAct, RaiderKind, ShotKind, Upgrade, WispAct, direction,
};
use iso::grid::{WorldCoord, to_chunk_coord};
use iso::player::physics::{get_player_column, get_player_render_position};
use iso::projection::{GridPoint, ScreenPoint};
use iso::scene_order::PlayerSheet;
use iso_engine::particles::{light_by_day, push_glow, tone as colour};
use macroquad::prelude::Color;

use super::bars::Bar;
use super::fx::{FIRE, LAMPS_MAX, LEAF, TEAL, over};
use super::helper_view::row_of;
use super::lumps::{collect_fireball, collect_shot, collect_spark};
use super::raider_view::RaiderSheet;
use super::stance::{Stance, posed, stance_of};
use super::turret::aims;
use crate::assets::sprites::{SpriteAtlas, SpriteDraw};
use crate::effects::fire::FireSpot;
use crate::effects::flame::SHAPES;
use crate::effects::wisp::Hunt;
use crate::game::Game;
use crate::game::config::{HELPER_SCALE, HELPER_SIZE, RAIDER_SCALE, helper_art, raider_art};
use crate::game::frame::FrameView;
use crate::game::ground::WaterField;
use crate::game::scene::{Figure, PieceShadow, helper_sheets, player_feet, scale_player_layout};

/// The tint of a raider stuck in resin.
const RESIN_TINT: (f32, f32, f32) = (1.0, 0.84, 0.5);
/// The light at a raider's feet at night: its radius against a tile and how strong it is.
const NIGHT_GLOW: (f64, f32) = (0.62, 0.25);
/// How much of a campfire a stone in the air lights.
const SHOT_LAMP: f32 = 0.55;
/// How much of a campfire a ball of fire round the player lights.
const BALL_LAMP: f32 = 0.4;
/// How far back and how high the wisp gathers itself before it leaps, in columns and blocks.
const POISE_BACK: f64 = 0.55;
const POISE_RISE: f64 = 0.55;
/// How big its flame burns on its way to a raider.
const LUNGE_HEAT: f64 = 1.12;
/// The share of a shot's kick the body of a tower takes when its machine takes it whole.
const BODY_KICK: f64 = 0.3;
/// What the clay of a burning raider is multiplied by.
const BURN_TINT: (f32, f32, f32) = (1.0, 0.7, 0.52);
/// The tint of a poisoned raider.
const VENOM_TINT: (f32, f32, f32) = (0.72, 1.0, 0.52);
/// The sprite of a catapult's boulder: a piece of the world.
const BOULDER: (&str, &str) = ("/assets/rock/block_4.png", "rock_l");
/// How big those pieces are drawn against the world's.
const BOULDER_SIZE: f64 = 0.25;
/// Blocks above the ground the balls of fire circle at.
const BALL_LIFT: f64 = 0.3;
/// How big the shadow of what flies is against the player's.
const BOULDER_SHADOW: f64 = 0.34;
/// How big a boon is drawn against its piece, its shadow against the player's and its halo, in tiles.
const BOON_SIZE: f64 = 1.2;
const BOON_SHADOW: f64 = 0.42;
const BOON_HALO: f64 = 0.24;
/// The ticks and the blocks of the leap a new boon makes, and how it floats after it.
const BOON_LEAP: (f64, f64) = (9.0, 0.7);
const BOON_FLOATS: (f64, f64, f64) = (0.18, 0.05, 6.0);
/// Blocks over its foot the middle of a boon is.
const BOON_MIDDLE: f64 = 0.16;
/// The pace under which the player counts as standing.
const STILL: f64 = 0.05;
/// How wide a brute's bar and the king's are against the player's.
const BAR_WIDE: (f32, f32) = (0.7, 1.5);

/// The point the balls of fire circle and the blocks up they are.
fn balls_middle(view: &FrameView) -> (GridPoint, f64) {
    let hero = GridPoint {
        x: view.rp.x,
        y: view.rp.y,
    };
    (hero, view.rp.elevation + view.rp.height + BALL_LIFT)
}

impl Game {
    /// Queues the fight: the raiders, what flies, the sparks and the bars over whoever is hurt.
    pub(crate) fn collect_combat(&mut self, view: &FrameView, water: &WaterField) {
        self.combat.bars.clear();
        self.combat.floating.clear();
        self.collect_ghost(view);
        if !self.combat.live {
            if self.maker.is_some() {
                self.combat.fx.collect(
                    view.projection,
                    (&mut self.draws, &mut self.emissive),
                    self.night_share,
                );
            }
            return;
        }
        let alpha = self.stepper.interpolation_alpha();
        self.collect_raiders(view, water, alpha);
        self.collect_helpers(view, water, alpha);
        self.collect_flying(view, alpha);
        self.collect_sparks(view, alpha);
        self.collect_boons(view, alpha);
        self.shed_sparks(view);
        self.collect_bars(view);
        self.combat.floating = self.combat.numbers.laid(view.projection);
        self.collect_owned(view);
    }

    /// How a structure that shoots, is hit or goes up is drawn; nothing else has a stance.
    pub(crate) fn structure_stance(
        &self,
        entity: &iso::entities::Entity,
        projection: iso::projection::ProjectionConfig,
    ) -> Option<Stance> {
        let one = self.structure_of(entity)?;
        let share = if aims(one) { BODY_KICK } else { 1.0 };
        let alpha = self.stepper.interpolation_alpha();
        stance_of(one, (alpha, share), projection)
    }

    /// The defence an entity is, if it is one.
    fn structure_of(&self, entity: &iso::entities::Entity) -> Option<&iso::combat::Structure> {
        self.combat.fight.structure_at(WorldCoord {
            x: entity.x(),
            y: entity.y(),
        })
    }

    /// The two sprites of a tower that aims, its body and its machine, placed over `foot`.
    pub(crate) fn turret_layers(
        &self,
        entity: &iso::entities::Entity,
        foot: ScreenPoint,
        projection: iso::projection::ProjectionConfig,
    ) -> Option<[(usize, iso::assets::SpriteFrame, iso::assets::SpriteLayout); 2]> {
        let one = self.structure_of(entity)?;
        let art = self.combat.turrets.art_of(one, &self.combat.catalog)?;
        let alpha = self.stepper.interpolation_alpha();
        let layer = |sprite: &str, share: f64| {
            let texture = self.atlas.asset(sprite)?.texture;
            let (frame, layout) = self.atlas.standing(sprite, foot, projection.tile_width)?;
            let layout = match stance_of(one, (alpha, share), projection) {
                Some(stance) => posed(layout, foot, stance),
                None => layout,
            };
            Some((texture, frame, layout))
        };
        Some([layer(&art.body, BODY_KICK)?, layer(&art.machine, 1.0)?])
    }

    /// Whether the entity on that cell is still flying together out of its pieces.
    pub(crate) fn is_going_up(&self, entity: &iso::entities::Entity) -> bool {
        self.debris.raises(WorldCoord {
            x: entity.x(),
            y: entity.y(),
        })
    }

    /// The lamps of the fight this frame: its bursts of light, what flies and the balls of fire.
    pub(crate) fn fight_lamps(&self, view: &FrameView) -> Vec<FireSpot> {
        if !self.combat.live {
            return Vec::new();
        }
        let mut lamps = self.combat.fx.lamps();
        let alpha = self.stepper.interpolation_alpha();
        let (hero, height) = balls_middle(view);
        let shots = self.combat.fight.shots().iter();
        let stones = shots
            .filter(|shot| shot.kind != ShotKind::Dart)
            .map(|shot| (shot.shown(alpha), SHOT_LAMP));
        let balls = self.combat.fight.orbit(hero, alpha);
        let balls = balls.into_iter().map(|ball| ((ball, height), BALL_LAMP));
        let small = stones.take(LAMPS_MAX).chain(balls);
        lamps.extend(small.map(|((at, height), light)| {
            let at = over(at, height);
            FireSpot {
                x: at.x,
                y: at.y,
                ground: at.height,
                light,
                steady: true,
                cold: false,
            }
        }));
        lamps
    }

    /// Where the wisp goes while it fights, or `None` while it is by the player.
    pub(crate) fn wisp_hunt(&self) -> Option<Hunt> {
        if !self.combat.live {
            return None;
        }
        let wisp = self.combat.fight.wisp();
        let (at, height) = wisp.shown(self.stepper.interpolation_alpha());
        let (at, heat) = match wisp.act {
            WispAct::Home => return None,
            WispAct::Poised(id, ticks) => {
                let mut raiders = self.combat.fight.raiders().iter();
                let prey = raiders.find(|raider| raider.id == id)?;
                let away = direction(prey.at, at)?;
                let share = f64::from(ticks + 1) / f64::from(POISE_TICKS);
                let back = GridPoint {
                    x: at.x + away.x * POISE_BACK * share,
                    y: at.y + away.y * POISE_BACK * share,
                };
                (
                    over(back, height + POISE_RISE * share),
                    1.0 + (LUNGE_HEAT - 1.0) * share,
                )
            }
            WispAct::Lunging(_) => (over(at, height), LUNGE_HEAT),
            WispAct::Returning => (over(at, height), 1.0),
        };
        Some(Hunt {
            x: at.x,
            y: at.y,
            z: at.height,
            heat,
        })
    }

    /// The light the scene is baked in.
    fn baked_phase(&self) -> iso::lighting::BakePhase {
        self.shadows
            .as_ref()
            .map(crate::lighting::shadow_view::ShadowScene::phase)
            .unwrap_or_else(|| iso::lighting::phase_at(self.clock.tick))
    }

    fn collect_raiders(&mut self, view: &FrameView, water: &WaterField, alpha: f64) {
        let projection = view.projection;
        let phase = self.baked_phase();
        self.combat.views.begin();
        for index in 0..self.combat.fight.raiders().len() {
            let raider = &self.combat.fight.raiders()[index];
            let size = self.combat.catalog.raider(raider.kind).size;
            let (at, level) = raider.shown(alpha);
            let pose = self
                .combat
                .views
                .advance(raider, at, (size, alpha, view.frame_ms));
            let art = raider_art(raider.kind);
            let source = match pose.sheet {
                RaiderSheet::Walk => art.walk,
                RaiderSheet::Strike => art.strike,
                RaiderSheet::Fall => art.fall,
            };
            let Some(sheet) = self.atlas.sheet(source) else {
                continue;
            };
            if !self
                .manager
                .is_visible(to_chunk_coord(get_player_column(at)))
            {
                continue;
            }
            let ailment = raider.ails.shown().filter(|_| raider.stands());
            let feet = player_feet(at, level + pose.lift, projection);
            let ink = sheet.ink.scaled(RAIDER_SCALE * size);
            let layout = ink_layout(feet, ink, projection.tile_width);
            if !SpriteAtlas::on_screen(layout) {
                continue;
            }
            let marked = matches!(raider.kind, RaiderKind::Brute | RaiderKind::King);
            let hurt = marked
                && raider.stands()
                && raider.share() < 1.0
                && raider.act != RaiderAct::Rising(0);
            if hurt || ailment.is_some() {
                self.combat.bars.push(Bar {
                    head: (feet.x as f32, layout.y as f32),
                    share: hurt.then(|| raider.share() as f32),
                    ailment,
                    wide: if raider.kind == RaiderKind::King {
                        BAR_WIDE.1
                    } else {
                        BAR_WIDE.0
                    },
                });
            }
            let (red, green, blue) = match ailment {
                _ if raider.slow.1 > 0 => RESIN_TINT,
                Some(Ailment::Burn) => BURN_TINT,
                Some(Ailment::Venom) => VENOM_TINT,
                _ => (1.0, 1.0, 1.0),
            };
            let tint = Color::new(red, green, blue, 1.0);
            let jolts = &self.combat.jolts;
            let aside = jolts.aside(raider.id) * projection.tile_width;
            let squashed = scale_player_layout(layout, feet, pose.scale);
            let figure = Figure {
                texture: sheet.texture,
                frame: sheet.frame(pose.facing, pose.pose),
                layout: SpriteLayout {
                    x: squashed.x + aside,
                    ..squashed
                },
                feet,
                at,
                elevation: level,
                lift: pose.lift,
                tint,
                swim: None,
                white: jolts.white(raider.id),
            };
            self.push_figure(figure, water, (projection, phase));
            if self.night_share > 0.0 {
                self.push_night_glow((at, level), art.glow, size, projection);
            }
        }
        self.combat.views.finish();
    }

    /// Queues those who help the player.
    fn collect_helpers(&mut self, view: &FrameView, water: &WaterField, alpha: f64) {
        let projection = view.projection;
        let phase = self.baked_phase();
        for index in 0..self.combat.fight.helpers().len() {
            let helper = &self.combat.fight.helpers()[index];
            let shown = get_player_render_position(&helper.body, alpha);
            let swim = helper.body.swim.as_ref();
            let swim = swim.map(|swim| (swim.depth, swim.level));
            let art = helper_art(helper.kind);
            let sheets = helper_sheets(&self.atlas, art);
            let pose = self
                .combat
                .helpers
                .advance(helper, (shown, alpha), (sheets, view.frame_ms));
            let Some(sheet) = self.atlas.sheet(match pose.sheet {
                None => art.work,
                Some(PlayerSheet::Idle) => art.idle,
                Some(PlayerSheet::Jump) => art.jump,
                Some(PlayerSheet::Climb) => art.climb,
                Some(PlayerSheet::Swim) => art.swim,
                Some(_) => art.walk,
            }) else {
                continue;
            };
            let at = GridPoint {
                x: shown.x,
                y: shown.y,
            };
            let level = shown.elevation + shown.height;
            let feet = player_feet(at, level, projection);
            let layout = scale_player_layout(
                ink_layout(feet, sheet.ink.scaled(HELPER_SCALE), projection.tile_width),
                feet,
                pose.scale,
            );
            let chunk = to_chunk_coord(get_player_column(at));
            if !self.manager.is_visible(chunk) || !SpriteAtlas::on_screen(layout) {
                continue;
            }
            let figure = Figure {
                texture: sheet.texture,
                frame: sheet.frame(row_of(pose.facing, sheet.rows()), pose.pose),
                layout,
                feet,
                at,
                elevation: shown.elevation,
                lift: shown.height,
                tint: Color::new(1.0, 1.0, 1.0, 1.0),
                swim,
                white: 0.0,
            };
            self.push_figure(figure, water, (projection, phase));
            if self.night_share > 0.0 {
                self.push_night_glow((at, level), art.glow, HELPER_SIZE, projection);
            }
        }
        self.combat.helpers.keep(self.combat.fight.helpers());
    }

    /// Queues the faint light at the feet of a raider at night, so its dark clay still reads.
    fn push_night_glow(
        &mut self,
        (at, level): (GridPoint, f64),
        tone: u32,
        size: f64,
        projection: iso::projection::ProjectionConfig,
    ) {
        let feet = player_feet(at, level, projection);
        let radii = (
            projection.tile_width * NIGHT_GLOW.0 * size,
            projection.tile_height * NIGHT_GLOW.0 * size,
        );
        let light = SHAPES.spot((feet.x, feet.y), radii, 1.0);
        let front = GridPoint {
            x: at.x - NIGHT_GLOW.0 * size,
            y: at.y - NIGHT_GLOW.0 * size,
        };
        let key = self.figure_draw_key(front, level, projection.tile_height);
        push_glow(
            key,
            light,
            colour(tone, NIGHT_GLOW.1 * self.night_share),
            &mut self.emissive,
        );
    }

    /// Queues a piece of the world in the air: `(sprite of its entity, its name)` at `height` over `ground`.
    fn push_flying_piece(
        &mut self,
        view: &FrameView,
        (source, piece): (&str, &str),
        place: (GridPoint, f64, f64),
        sizes: (f64, f64),
    ) {
        let sprite = self
            .entity_parts
            .of_sprite(source)
            .and_then(|parts| parts.parts.iter().find(|part| part.piece == piece))
            .map(|part| format!("/assets/{}.png", part.sprite));
        if let Some(sprite) = sprite {
            self.push_flying_sprite(view, &sprite, place, sizes);
        }
    }

    /// Queues `sprite` in the air at `height` over `ground`, `size` times its own, with its shadow.
    fn push_flying_sprite(
        &mut self,
        view: &FrameView,
        sprite: &str,
        (at, height, ground): (GridPoint, f64, f64),
        (size, shadow): (f64, f64),
    ) {
        let projection = view.projection;
        let foot = player_feet(at, height, projection);
        let Some((frame, layout)) = self.atlas.standing(sprite, foot, projection.tile_width) else {
            return;
        };
        let texture = self.atlas.asset(sprite).map_or(0, |asset| asset.texture);
        let layout = iso::assets::SpriteLayout {
            x: foot.x - layout.width * size / 2.0,
            y: foot.y - layout.height * size,
            width: layout.width * size,
            height: layout.height * size,
        };
        if !SpriteAtlas::on_screen(layout) {
            return;
        }
        let light = self.baked_phase().light();
        Self::push_piece_shadow(
            (&self.manager, &mut self.draws),
            PieceShadow {
                column: get_player_column(at),
                ground: player_feet(at, ground, projection),
                elevation: ground,
                lift: (height - ground).max(0.0),
                scale: shadow,
                strength: 1.0,
            },
            (light, projection),
        );
        let key = self.figure_draw_key(at, ground, projection.tile_height);
        self.draws
            .push(SpriteDraw::whole(key, texture, frame, layout));
    }

    /// Queues the stones, the darts, the boulders, the balls of fire and all the light and clay of the fight.
    fn collect_flying(&mut self, view: &FrameView, alpha: f64) {
        let projection = view.projection;
        let mut boulders = Vec::new();
        let from = self.emissive.len();
        for shot in self.combat.fight.shots() {
            let (at, height) = shot.shown(alpha);
            self.combat
                .fx
                .trail(shot.kind, over(at, height), view.frame_ms);
            collect_shot(
                shot,
                alpha,
                projection,
                (&mut self.draws, &mut self.emissive),
            );
            if shot.kind == ShotKind::Boulder {
                let column = get_player_column(at);
                let ground = self
                    .manager
                    .column_at(column.x, column.y)
                    .map_or(height, |column| f64::from(column.elevation));
                boulders.push((at, height.max(ground), ground));
            }
        }
        light_by_day(
            (&mut self.draws, &mut self.emissive),
            from,
            self.night_share,
        );
        for place in boulders {
            self.push_flying_piece(view, BOULDER, place, (BOULDER_SIZE, BOULDER_SHADOW));
        }
        if !self.hide_player {
            let (hero, height) = balls_middle(view);
            let from = self.emissive.len();
            for ball in self.combat.fight.orbit(hero, alpha) {
                collect_fireball(ball, (hero, height), projection, &mut self.emissive);
            }
            light_by_day(
                (&mut self.draws, &mut self.emissive),
                from,
                self.night_share,
            );
        }
        self.combat.fx.collect(
            projection,
            (&mut self.draws, &mut self.emissive),
            self.night_share,
        );
    }

    fn collect_sparks(&mut self, view: &FrameView, alpha: f64) {
        let from = self.emissive.len();
        for spark in self.combat.fight.sparks().list() {
            collect_spark(
                spark,
                alpha,
                view.projection,
                (&mut self.draws, &mut self.emissive),
            );
        }
        light_by_day(
            (&mut self.draws, &mut self.emissive),
            from,
            self.night_share,
        );
    }

    /// Queues the boons on the ground: each bobs over its shadow in a halo of its own tone.
    fn collect_boons(&mut self, view: &FrameView, alpha: f64) {
        let projection = view.projection;
        for boon in self.combat.fight.boons().to_vec() {
            let Some(sprite) = self
                .entity_parts
                .look(boon.kind.key())
                .map(|look| format!("/assets/{}.png", look.sprite))
            else {
                continue;
            };
            let at = boon.shown(alpha);
            let age = f64::from(boon.age) + alpha;
            let leap = (age / BOON_LEAP.0).min(1.0);
            let lift = BOON_LEAP.1 * 4.0 * leap * (1.0 - leap)
                + leap * (BOON_FLOATS.0 + BOON_FLOATS.1 * (age / BOON_FLOATS.2).sin());
            let size = BOON_SIZE * boon.strength().sqrt();
            let place = (at, boon.level + lift, boon.level);
            self.push_flying_sprite(view, &sprite, place, (size, BOON_SHADOW));
            let tone = match boon.kind {
                BoonKind::Fruit => LEAF.1,
                BoonKind::Magnet => TEAL.1,
                BoonKind::Bomb => FIRE.1,
            };
            let middle = over(at, boon.level + lift + BOON_MIDDLE);
            let centre = middle.on_screen(projection);
            let reach = BOON_HALO * projection.tile_width * size;
            let halo = SHAPES.spot(centre, (reach, reach), 1.0);
            let key = self.figure_draw_key(at, boon.level, projection.tile_height);
            let strength = 0.45 * boon.strength() as f32;
            let from = self.emissive.len();
            push_glow(key, halo, colour(tone, strength), &mut self.emissive);
            light_by_day(
                (&mut self.draws, &mut self.emissive),
                from,
                self.night_share,
            );
        }
    }

    /// Has the player on the move leave the sparks of its trail behind while a raid lasts.
    fn shed_sparks(&mut self, view: &FrameView) {
        let rank = self.combat.fight.hero.rank(Upgrade::Trail);
        let pace = self.player.walk;
        let still = pace.x.hypot(pace.y) < STILL;
        if rank == 0 || still || !self.combat.fight.raids.raging() || self.hide_player {
            return self.combat.fx.rest_wake();
        }
        let at = GridPoint {
            x: view.rp.x,
            y: view.rp.y,
        };
        let feet = view.rp.elevation + view.rp.height;
        self.combat.fx.wake(over(at, feet), rank);
    }

    /// Gathers the bars of the player and of the structures that are hurt.
    fn collect_bars(&mut self, view: &FrameView) {
        let projection = view.projection;
        let hero = &self.combat.fight.hero;
        let (share, ailment) = (hero.share(), hero.ails.shown());
        if (share < 1.0 || ailment.is_some())
            && !self.hide_player
            && let Some(body) = self.player_cover(view)
        {
            let middle = body.area.x + body.area.width / 2.0;
            self.combat.bars.push(Bar {
                head: (middle as f32, body.area.y as f32),
                share: Some(share as f32),
                ailment,
                wide: 1.0,
            });
        }
        let mut bars = Vec::new();
        for one in self.combat.fight.structures() {
            let share = one.share(&self.combat.catalog);
            if share >= 1.0 {
                continue;
            }
            let foot = player_feet(one.at(), f64::from(one.ground), projection);
            let Some((_, layout)) = self
                .blueprint(&one.stats(&self.combat.catalog).blueprint)
                .and_then(|blueprint| {
                    self.atlas
                        .standing(&blueprint.asset.sprite, foot, projection.tile_width)
                })
            else {
                continue;
            };
            bars.push(Bar {
                head: (foot.x as f32, layout.y as f32),
                share: Some(share as f32),
                ailment: None,
                wide: 1.0,
            });
        }
        self.combat.bars.append(&mut bars);
    }
}

#[cfg(test)]
#[path = "scene.test.rs"]
mod tests;
