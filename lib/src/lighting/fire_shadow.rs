//! The shadows a campfire throws on the entities around it.
//!
//! The sun's shadows are baked per chunk and a fire is nothing like the sun: every caster near
//! one is lit from its own side. So each caster in reach gets a stamp of its own volume laid
//! away from the flames (`iso::lighting::fire`), kept in the strip under the shadow atlas and
//! drawn over the ground cells it covers, in the order the baked shadows are.

use std::collections::HashMap;
use std::rc::Rc;

use iso::lighting::{
    BoxMetrics, ShadowMap, ShadowStamp, blur, fire_projection, fire_shadow_strength, volume_stamp,
};

use crate::lighting::shadow_view::ShadowVolumes;
use crate::lighting::shadow_view_atlas::{FIRE_SLOT_COUNT, FIRE_SLOT_TEXELS};

/// Texels per tile of a fire shadow: coarser than the baked ones (36), because the strip is
/// small and the edge of a firelit shadow is soft anyway.
pub const FIRE_STAMP_PIXELS_PER_TILE: u32 = 24;

/// The darkest a fire's shadow gets before the fire's own brightness scales it. Under the
/// sun's at its darkest: a fire's shadow is a hint, not a second sun.
pub const FIRE_SHADOW_OPACITY: f32 = 0.58;

/// Seconds a fire's shadow takes to ease in when its caster comes into the fire's reach, the
/// way the baked ones do after a bake lands.
pub const FIRE_SHADOW_FADE_SECONDS: f32 = crate::game::config::PHASE_TRANSITION_SECONDS;

/// Radius of each of the two box blurs that round a stamp's corners, in texels (about an
/// eighth of a tile): a swept square is a hard parallelogram, and the baked shadows are not.
const SOFTEN_TEXELS: u32 = 3;

/// A caster in view: the volume it throws, and the cell and level it stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireCaster {
    /// Index into the shadow volumes.
    pub volume: u32,
    /// Cell the entity is anchored on.
    pub cell: (i32, i32),
}

/// One fire for the planner: where it stands, in cell-centre tiles, and how bright it burns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireSource {
    pub x: f64,
    pub y: f64,
    /// `0.0` out to `1.2`, the light's response and flicker.
    pub intensity: f32,
}

/// What identifies a stamp: the volume and the rounded direction and length it was laid with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct StampKey {
    volume: u32,
    angle: i32,
    stretch: i32,
}

/// A shadow in the strip, ready to be drawn over the cells it covers.
pub struct FirePatch {
    /// The volume it throws: with `cell`, what identifies it from frame to frame.
    pub volume: u32,
    pub slot: usize,
    pub stamp: Rc<ShadowStamp>,
    /// The cell the caster stands on: the stamp's tiles are relative to it.
    pub cell: (i32, i32),
    /// Opacity the whole patch is drawn at.
    pub opacity: f32,
}

impl FirePatch {
    /// The cells it covers, and for each the texel square of the stamp it reads: `(cell, x, y)`
    /// with `x` and `y` the square's corner in the slot, in texels. Cells with no shadow in them
    /// are left out.
    pub fn cells(&self) -> Vec<((i32, i32), u32, u32)> {
        let stamp = &*self.stamp;
        let per = stamp.pixels_per_tile;
        let mut cells = Vec::new();
        for ty in 0..stamp.area.rows().max(0) as u32 {
            for tx in 0..stamp.area.columns().max(0) as u32 {
                let (x, y) = (tx * per, ty * per);
                let mut inked = false;
                'square: for row in y..y + per {
                    let start = (row * stamp.width + x) as usize;
                    if stamp.alpha[start..start + per as usize]
                        .iter()
                        .any(|a| *a > 8)
                    {
                        inked = true;
                        break 'square;
                    }
                }
                if inked {
                    cells.push((
                        (
                            self.cell.0 + stamp.area.min_x + tx as i32,
                            self.cell.1 + stamp.area.min_y + ty as i32,
                        ),
                        x,
                        y,
                    ));
                }
            }
        }
        cells
    }
}

/// The stamps made so far and the strip slots they sit in.
#[derive(Default)]
pub struct FireShadows {
    stamps: HashMap<StampKey, Rc<ShadowStamp>>,
    /// What each strip slot holds right now, so an unchanged shadow is not sent again.
    held: Vec<Option<StampKey>>,
    /// Seconds each shadow in reach has been drawn, by caster, for its fade-in; a caster that
    /// leaves the fire's reach forgets its age and eases in again on the way back.
    ages: HashMap<(u32, i32, i32), f32>,
}

/// What `plan` says to do with the strip: the slot to write, and what to write there.
pub struct SlotWrite {
    pub slot: usize,
    pub stamp: Rc<ShadowStamp>,
}

impl FireShadows {
    /// Plans this frame's patches for `casters` lit by `fires`: the nearest `FIRE_SLOT_COUNT`
    /// casters in reach win a slot. Returns the patches and the strip writes they need.
    pub fn plan(
        &mut self,
        casters: &[FireCaster],
        fires: &[FireSource],
        volumes: &ShadowVolumes,
        metrics: BoxMetrics,
        dt_seconds: f32,
    ) -> (Vec<FirePatch>, Vec<SlotWrite>) {
        if self.held.len() != FIRE_SLOT_COUNT {
            self.held = vec![None; FIRE_SLOT_COUNT];
        }
        let mut wanted: Vec<(f64, StampKey, &FireCaster, f32)> = Vec::new();
        for caster in casters {
            let foot = (
                f64::from(caster.cell.0) + 0.5,
                f64::from(caster.cell.1) + 0.5,
            );
            let Some((fire, distance)) = fires
                .iter()
                .map(|fire| (fire, (foot.0 - fire.x).hypot(foot.1 - fire.y)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
            else {
                continue;
            };
            let Some(light) = fire_projection(foot, (fire.x, fire.y)) else {
                continue;
            };
            let strength = fire_shadow_strength(distance) as f32 * fire.intensity;
            if strength < 0.02 {
                continue;
            }
            let key = StampKey {
                volume: caster.volume,
                angle: (light.dir_y.atan2(light.dir_x) * 1000.0).round() as i32,
                stretch: (light.stretch * 100.0).round() as i32,
            };
            wanted.push((distance, key, caster, strength));
        }
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
        wanted.truncate(FIRE_SLOT_COUNT);
        let mut patches = Vec::new();
        let mut writes = Vec::new();
        let mut taken = [false; FIRE_SLOT_COUNT];
        // Casters whose shadow already sits in a slot keep it; the rest take the free ones.
        let mut pending = Vec::new();
        for (_, key, caster, strength) in wanted {
            let slot = self
                .held
                .iter()
                .enumerate()
                .find(|(slot, held)| !taken[*slot] && **held == Some(key))
                .map(|(slot, _)| slot);
            match slot {
                Some(slot) => {
                    taken[slot] = true;
                    if let Some(stamp) = self.stamps.get(&key) {
                        patches.push(patch(slot, stamp, caster, strength));
                    }
                }
                None => pending.push((key, caster, strength)),
            }
        }
        for (key, caster, strength) in pending {
            let Some(slot) = taken.iter().position(|taken| !taken) else {
                break;
            };
            let Some(stamp) = self.stamp_for(key, volumes, metrics) else {
                continue;
            };
            if stamp.width > FIRE_SLOT_TEXELS || stamp.height > FIRE_SLOT_TEXELS {
                continue;
            }
            taken[slot] = true;
            self.held[slot] = Some(key);
            writes.push(SlotWrite {
                slot,
                stamp: Rc::clone(&stamp),
            });
            patches.push(patch(slot, &stamp, caster, strength));
        }
        let mut ages = HashMap::with_capacity(patches.len());
        for patch in &mut patches {
            let at = (patch.volume, patch.cell.0, patch.cell.1);
            let age = self.ages.get(&at).copied().unwrap_or(0.0) + dt_seconds.max(0.0);
            ages.insert(at, age);
            let t = (age / FIRE_SHADOW_FADE_SECONDS).clamp(0.0, 1.0);
            patch.opacity *= t * t * (3.0 - 2.0 * t);
        }
        self.ages = ages;
        (patches, writes)
    }

    fn stamp_for(
        &mut self,
        key: StampKey,
        volumes: &ShadowVolumes,
        metrics: BoxMetrics,
    ) -> Option<Rc<ShadowStamp>> {
        if let Some(stamp) = self.stamps.get(&key) {
            return Some(Rc::clone(stamp));
        }
        let volume = volumes.get(key.volume)?;
        let angle = f64::from(key.angle) / 1000.0;
        let light = iso::lighting::ShadowProjection {
            dir_x: angle.cos(),
            dir_y: angle.sin(),
            stretch: f64::from(key.stretch) / 100.0,
            alpha: 1.0,
        };
        let stamp = volume_stamp(volume, &light, metrics, FIRE_STAMP_PIXELS_PER_TILE);
        let mut map = ShadowMap {
            area: stamp.area,
            pixels_per_tile: stamp.pixels_per_tile,
            width: stamp.width,
            height: stamp.height,
            alpha: stamp.alpha,
        };
        blur(&mut map, SOFTEN_TEXELS);
        blur(&mut map, SOFTEN_TEXELS);
        let stamp = Rc::new(ShadowStamp {
            area: map.area,
            pixels_per_tile: map.pixels_per_tile,
            width: map.width,
            height: map.height,
            alpha: map.alpha,
        });
        if self.stamps.len() > 256 {
            self.stamps.clear();
        }
        self.stamps.insert(key, Rc::clone(&stamp));
        Some(stamp)
    }
}

fn patch(slot: usize, stamp: &Rc<ShadowStamp>, caster: &FireCaster, strength: f32) -> FirePatch {
    FirePatch {
        volume: caster.volume,
        slot,
        stamp: Rc::clone(stamp),
        cell: caster.cell,
        opacity: (FIRE_SHADOW_OPACITY * strength).clamp(0.0, 1.0),
    }
}

#[cfg(test)]
#[path = "fire_shadow.test.rs"]
mod tests;
