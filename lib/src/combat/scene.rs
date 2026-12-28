use iso::assets::ink_layout;
use iso::combat::{RaiderAct, RaiderKind, ShotKind};
use iso::grid::{WorldCoord, to_chunk_coord};
use iso::player::physics::get_player_column;
use iso::projection::GridPoint;
use macroquad::prelude::Color;

use super::bars::Bar;
use super::lumps::{collect_spark, lump, shot_lumps};
use super::session::swing_of;
use crate::assets::sprites::{SpriteAtlas, SpriteDraw};
use crate::effects::fire::colour;
use crate::effects::soft_glow;
use crate::game::Game;
use crate::game::config::{RAIDER_SCALE, raider_art};
use crate::game::frame::FrameView;
use crate::game::ground::WaterField;
use crate::game::scene::{Figure, PieceShadow, player_feet, scale_player_layout};

/// The tint of a raider stuck in resin.
const RESIN_TINT: (f32, f32, f32) = (1.0, 0.84, 0.5);
/// The light at a raider's feet at night: its radius against a tile and how strong it is.
const NIGHT_GLOW: (f64, f32) = (0.62, 0.25);
/// The sprites of the coconuts that circle the player and of a catapult's boulder: pieces of the world.
const COCONUT: (&str, &str) = ("/assets/beach/block_coconuts.png", "coconut");
const BOULDER: (&str, &str) = ("/assets/rock/block_4.png", "rock_l");
/// How big those pieces are drawn against the world's.
const COCONUT_SIZE: f64 = 1.25;
const BOULDER_SIZE: f64 = 0.55;
/// Blocks above the ground the coconuts circle at.
const COCONUT_LIFT: f64 = 0.22;
/// How big the shadow of what flies is against the player's.
const COCONUT_SHADOW: f64 = 0.42;
const BOULDER_SHADOW: f64 = 0.7;
/// How wide a brute's bar and the king's are against the player's.
const BAR_WIDE: (f32, f32) = (0.7, 1.5);

impl Game {
    /// Queues the fight: the raiders, what flies, the sparks and the bars over whoever is hurt.
    pub(crate) fn collect_combat(&mut self, view: &FrameView, water: &WaterField) {
        self.combat.bars.clear();
        if !self.combat.live {
            return;
        }
        let alpha = self.stepper.interpolation_alpha();
        self.collect_raiders(view, water, alpha);
        self.collect_flying(view, alpha);
        self.collect_sparks(view, alpha);
        self.collect_bars(view);
    }

    /// How far sideways a structure just hit is drawn, as a share of a tile's width; nothing else swings.
    pub(crate) fn structure_swing(&self, entity: &iso::entities::Entity) -> f64 {
        let cell = WorldCoord {
            x: entity.x(),
            y: entity.y(),
        };
        self.combat
            .fight
            .structure_at(cell)
            .filter(|one| one.shaken > 0)
            .map_or(0.0, |one| {
                swing_of(one.shaken, self.stepper.interpolation_alpha())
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
            let source = if pose.striking { art.strike } else { art.walk };
            let Some(sheet) = self.atlas.sheet(source) else {
                continue;
            };
            if !self
                .manager
                .is_visible(to_chunk_coord(get_player_column(at)))
            {
                continue;
            }
            let feet = player_feet(at, level, projection);
            let ink = sheet.ink.scaled(RAIDER_SCALE * size);
            let layout = ink_layout(feet, ink, projection.tile_width);
            if !SpriteAtlas::on_screen(layout) {
                continue;
            }
            let marked = matches!(raider.kind, RaiderKind::Brute | RaiderKind::King);
            if marked
                && raider.stands()
                && raider.share() < 1.0
                && raider.act != RaiderAct::Rising(0)
            {
                self.combat.bars.push(Bar {
                    head: (feet.x as f32, layout.y as f32),
                    share: raider.share() as f32,
                    wide: if raider.kind == RaiderKind::King {
                        BAR_WIDE.1
                    } else {
                        BAR_WIDE.0
                    },
                });
            }
            let tint = if raider.slow.1 > 0 {
                Color::new(RESIN_TINT.0, RESIN_TINT.1, RESIN_TINT.2, 1.0)
            } else {
                macroquad::color::WHITE
            };
            let figure = Figure {
                texture: sheet.texture,
                frame: sheet.frame(pose.facing, pose.pose),
                layout: scale_player_layout(layout, feet, pose.scale),
                feet,
                at,
                elevation: level,
                lift: 0.0,
                tint,
            };
            self.push_figure(figure, water, (projection, phase));
            if self.night_share > 0.0 {
                self.push_night_glow((at, level), art.glow, size, projection);
            }
        }
        self.combat.views.finish();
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
        let light = soft_glow::spot((feet.x, feet.y), radii, 1.0);
        let front = GridPoint {
            x: at.x - NIGHT_GLOW.0 * size,
            y: at.y - NIGHT_GLOW.0 * size,
        };
        let key = self.figure_draw_key(front, level, projection.tile_height);
        self.emissive.push(
            SpriteDraw::glow(key, light, colour(tone, NIGHT_GLOW.1 * self.night_share))
                .hidden_by_scene(None),
        );
    }

    /// Queues a piece of the world in the air: `(sprite of its entity, its name)` at `height` over `ground`.
    fn push_flying_piece(
        &mut self,
        view: &FrameView,
        (source, piece): (&str, &str),
        (at, height, ground): (GridPoint, f64, f64),
        (size, shadow): (f64, f64),
    ) {
        let projection = view.projection;
        let Some(sprite) = self
            .entity_parts
            .of_sprite(source)
            .and_then(|parts| parts.parts.iter().find(|part| part.piece == piece))
            .map(|part| format!("/assets/{}.png", part.sprite))
        else {
            return;
        };
        let foot = player_feet(at, height, projection);
        let Some((frame, layout)) = self.atlas.standing(&sprite, foot, projection.tile_width)
        else {
            return;
        };
        let texture = self.atlas.asset(&sprite).map_or(0, |asset| asset.texture);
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

    /// Queues the stones, the darts, the boulders, the coconuts and the wisp's bursts.
    fn collect_flying(&mut self, view: &FrameView, alpha: f64) {
        let projection = view.projection;
        let mut boulders = Vec::new();
        for shot in self.combat.fight.shots() {
            for one in shot_lumps(shot, alpha) {
                self.draws.push(lump(one, projection));
            }
            if shot.kind == ShotKind::Boulder {
                let (at, height) = shot.shown(alpha);
                let column = get_player_column(at);
                let ground = self
                    .manager
                    .column_at(column.x, column.y)
                    .map_or(height, |column| f64::from(column.elevation));
                boulders.push((at, height.max(ground), ground));
            }
        }
        for place in boulders {
            self.push_flying_piece(view, BOULDER, place, (BOULDER_SIZE, BOULDER_SHADOW));
        }
        if !self.hide_player {
            let hero = GridPoint {
                x: view.rp.x,
                y: view.rp.y,
            };
            let ground = view.rp.elevation;
            let height = ground + view.rp.height + COCONUT_LIFT;
            for at in self.combat.fight.orbit(hero, alpha) {
                self.push_flying_piece(
                    view,
                    COCONUT,
                    (at, height, ground),
                    (COCONUT_SIZE, COCONUT_SHADOW),
                );
            }
        }
        self.combat.blasts.collect(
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
        crate::effects::flame::light_by_day(
            (&mut self.draws, &mut self.emissive),
            from,
            self.night_share,
        );
    }

    /// Gathers the bars of the player and of the structures that are hurt.
    fn collect_bars(&mut self, view: &FrameView) {
        let projection = view.projection;
        let share = self.combat.fight.hero.share();
        if share < 1.0
            && !self.hide_player
            && let Some(body) = self.player_cover(view)
        {
            let middle = body.area.x + body.area.width / 2.0;
            self.combat.bars.push(Bar {
                head: (middle as f32, body.area.y as f32),
                share: share as f32,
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
                share: share as f32,
                wide: 1.0,
            });
        }
        self.combat.bars.append(&mut bars);
    }
}

#[cfg(test)]
#[path = "scene.test.rs"]
mod tests;
