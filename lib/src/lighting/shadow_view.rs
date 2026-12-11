//! Baked shadows for the selectable light phase: the client half of [`iso::lighting`].

use super::shadow_view_atlas;
use super::shadow_view_atlas::{ShadowAtlas, atlas_uv, square_in_slot};
use super::shadow_view_masks::SilhouetteMasks;
use iso::assets::{InkBox, SpriteLayout, stairs_sprite_source};
use iso::entities::Entity;
use iso::grid::{CHUNK_SIZE, ChunkCoord, WorldCoord, to_chunk_coord};
use iso::lighting::{
    BakePhase, BoxMetrics, CasterShapes, GroundBake, GroundCast, HeightField, MapArea, PhaseLight,
    SHADE_COLUMNS, SHADE_ROWS, SHADOW_MAP_PIXELS_PER_TILE, ShadeGrid, ShadeLatticeSpec,
    ShadowCaster, ShadowMap, ShadowPoint, ShadowReceiver, ShadowStamp, ShadowVolume, SpriteExtent,
    TerrainFace, parse_shadow_volumes, shade_grid, shaded_at, terrain_faces, volume_stamp,
};
use iso::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_block};
use iso::terrain::{TerrainColumn, TerrainMaterial, stairs_direction};
use iso::world::ChunkManager;
use macroquad::prelude::{get_time, screen_height, screen_width};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use crate::assets::sprites::{ShadeLattice, SpriteDraw, ground_key};
use crate::game::config::PHASE_TRANSITION_SECONDS;

/// The solid shape of every entity model, written by `artifacts/vox/clay/vox_shadow.py`.
const SHADOW_VOLUMES: &[u8] = include_bytes!("../../content/volumes/shadow-volumes.bin");

/// The shadow volumes, looked up by the artwork an entity draws.
#[derive(Default)]
pub struct ShadowVolumes {
    list: Vec<ShadowVolume>,
    by_artwork: HashMap<String, u32>,
}

impl ShadowVolumes {
    /// Reads the volumes out of `bytes`; a file it cannot read leaves every entity on its cut-out.
    pub fn read(bytes: &[u8]) -> Self {
        match parse_shadow_volumes(bytes) {
            Ok(entries) => {
                let mut volumes = Self::default();
                for (source, volume) in entries {
                    let index = volumes.list.len() as u32;
                    volumes.list.push(volume);
                    volumes
                        .by_artwork
                        .insert(iso::assets::artwork_key(&source).to_string(), index);
                }
                volumes
            }
            Err(reason) => {
                eprintln!("warning: {reason}; entity shadows fall back to their cut-outs");
                Self::default()
            }
        }
    }

    pub fn index_of(&self, source: &str) -> Option<u32> {
        self.by_artwork
            .get(iso::assets::artwork_key(source))
            .copied()
    }

    pub fn get(&self, index: u32) -> Option<&ShadowVolume> {
        self.list.get(index as usize)
    }
}

/// How long a frame may spend baking shadows.
pub const BAKE_BUDGET_MS: f64 = 2.0;

/// How long a chunk's shadows take to ease in once its bake lands.
pub const SHADOW_FADE_SECONDS: f32 = 1.6;

/// How far along the ease-in a chunk is, in `[0, 1]`: zero when its bake lands, one later.
fn fade_of(elapsed: f32) -> f32 {
    let t = (elapsed / SHADOW_FADE_SECONDS).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Rows of a chunk's map sent to the atlas in one piece of work.
const UPLOAD_ROWS: u32 = 204;

/// Columns whose lattice is read off the map in one piece of work.
const GROUND_SHADE_COLUMNS: usize = 128;

/// Ground shadows draw over the terrain of their own column and under anything standing on it.
pub const GROUND_SHADOW_LAYER: i32 = 1;

/// Quads across an exposed vertical face of ground, and down it, for the shadow on it.
const FACE_SHADE_STEPS: u32 = 3;

/// How far down a column's exposed side a shadow is worked out, in blocks.
pub const FACE_FLOOR: f64 = 10.0;

/// Corners across an entity's artwork, and down it, for the shadows it receives.
pub const ENTITY_SHADE_COLUMNS: u32 = 6;
pub const ENTITY_SHADE_ROWS: u32 = 10;

/// What one shown chunk's shadows amount to.
struct Baked {
    /// Whether each column's top face carries any coverage at all, indexed as the chunk's own
    /// columns are.
    ground: Vec<bool>,
    /// The shadows falling on the chunk's own entities, by the cell each one stands on.
    shaded: HashMap<(i32, i32), ShadeGrid>,
    /// The shadows falling on the chunk's stairs, by the cell each one stands on.
    stairs: HashMap<(i32, i32), ShadeGrid>,
    /// The chunk's own entities as casters, for its neighbours' bakes and for the player.
    casters: Vec<ShadowCaster>,
    /// The shadow on each of the chunk's exposed vertical faces, as coverage at its corners.
    faces: Vec<(TerrainFace, Rc<ShadeLattice>)>,
    /// Which of the nine chunks around it (itself included) were loaded when it was baked.
    baked_against: u16,
    /// Seconds since this chunk's bake landed; chunks baked for a phase change ease in as it grows.
    born: f32,
    /// Baked for the previous light: still shown, whole, until every chunk's replacement is ready.
    stale: bool,
}

/// A chunk baked anew for a phase change, held back until all of them are ready.
struct Rebaked {
    baked: Baked,
    /// Its map, still to be sent to its slot of the atlas.
    alpha: Vec<u8>,
}

/// A rebaked chunk on its way to the atlas, a few bands a frame.
struct Uploading {
    coord: ChunkCoord,
    rebaked: Rebaked,
    from: u32,
}

/// Seconds of its ease-in a rebaked chunk has already had when it shows, so the shadows are in
/// slightly ahead of the light that turns with them.
const DEFERRED_HEAD_START: f32 = PHASE_TRANSITION_SECONDS * 0.3;

/// Bands of a rebaked map sent to the atlas in one frame, over every chunk being sent.
const UPLOAD_BANDS_PER_FRAME: usize = 4;

/// The baked shadows of every shown chunk.
pub struct ShadowScene {
    phase: BakePhase,
    light: PhaseLight,
    masks: SilhouetteMasks,
    volumes: ShadowVolumes,
    /// Each volume's shadow under the current light, laid the first time a bake asks for it and
    /// copied into every map after that; a new phase forgets them all.
    stamps: RefCell<HashMap<u32, Rc<ShadowStamp>>>,
    chunks: HashMap<ChunkCoord, Baked>,
    /// One map, reused by every bake: it is over a megabyte of texels and only one chunk bakes at a
    /// time.
    scratch: ShadowMap,
    /// The maps of the shown chunks, on the GPU: the texture the scene's material samples.
    atlas: ShadowAtlas,
    working: Option<Pending>,
    /// The shadows the fires throw this frame; they are planned each frame and never baked.
    fire: crate::lighting::fire_shadow::FireShadows,
    fire_patches: Vec<crate::lighting::fire_shadow::FirePatch>,
    /// Parts of baked maps gone stale (something was taken out of the world), still to patch.
    patches: std::collections::VecDeque<iso::lighting::MapPatch>,
    /// The patch in hand.
    patching: Option<PatchJob>,
    /// The map patches are laid into: a small one, a few tiles across.
    patch_scratch: ShadowMap,
    tile_width: f64,
    box_height: f64,
    phase_fade: PhaseFade,
    /// The previous light's opacity, which stale chunks keep drawing with.
    previous_opacity: f64,
    /// Chunks baked for the new phase, waiting for the rest to be ready.
    rebaked: HashMap<ChunkCoord, Rebaked>,
    /// Rebaked chunks being sent to the atlas.
    uploading: VecDeque<Uploading>,
}

/// A patch of a chunk's map, part way through its bake.
struct PatchJob {
    patch: iso::lighting::MapPatch,
    casters: Vec<ShadowCaster>,
    ground: HeightField,
    map: GroundBake,
}

/// A chunk's bake, part way through.
struct Pending {
    coord: ChunkCoord,
    /// The neighbours it is being baked against. If that changes under it, it starts again.
    against: u16,
    /// The chunk's own entities as casters, kept for the [`Baked`] it becomes.
    own: Vec<ShadowCaster>,
    /// Those of the chunk and of its eight neighbours, which is what the map is laid from.
    casters: Vec<ShadowCaster>,
    ground: HeightField,
    map: GroundBake,
    shade: Vec<bool>,
    shaded: HashMap<(i32, i32), ShadeGrid>,
    /// The shadows falling on the chunk's stairs, by the cell each one stands on.
    stairs: HashMap<(i32, i32), ShadeGrid>,
    walls: Vec<TerrainFace>,
    faces: Vec<(TerrainFace, Rc<ShadeLattice>)>,
    stage: Reading,
    /// Baked to replace a stale chunk: its map is kept aside instead of sent to the atlas.
    deferred: bool,
    held: Vec<u8>,
}

/// How many entities, and how many exposed faces, are shaded in one step of a chunk's bake.
const ENTITIES_PER_STEP: usize = 16;
const FACES_PER_STEP: usize = 8;

/// The slice of a chunk's work a step covers: `count` items starting at `from`.
#[derive(Clone, Copy)]
struct Window {
    from: usize,
    count: usize,
}

/// What a [`Pending`] does next once its map is laid.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// Laying the map itself, caster by caster.
    Map,
    /// Sending the laid map to the chunk's slot of the shadow atlas.
    Upload(u32),
    /// Reading back which columns carry any coverage, from this one on.
    Ground(usize),
    /// Shading the chunk's own entities, from this one on.
    Entities(usize),
    /// Shading the chunk's exposed faces, from this one on.
    Faces(usize),
}

impl ShadowScene {
    /// An empty scene for `phase`, sampling `masks`.
    pub fn new(
        phase: BakePhase,
        masks: SilhouetteMasks,
        atlas: ShadowAtlas,
        tile_width: f64,
        box_height: f64,
    ) -> Self {
        Self {
            phase,
            light: phase.light(),
            masks,
            volumes: ShadowVolumes::read(SHADOW_VOLUMES),
            stamps: RefCell::new(HashMap::new()),
            chunks: HashMap::new(),
            scratch: ShadowMap::new(
                MapArea::around(0, 0, CHUNK_SIZE - 1, CHUNK_SIZE - 1),
                SHADOW_MAP_PIXELS_PER_TILE,
            ),
            atlas,
            working: None,
            fire: Default::default(),
            fire_patches: Vec::new(),
            patches: std::collections::VecDeque::new(),
            patching: None,
            patch_scratch: ShadowMap::new(MapArea::around(0, 0, 0, 0), SHADOW_MAP_PIXELS_PER_TILE),
            tile_width,
            box_height,
            phase_fade: PhaseFade::default(),
            previous_opacity: 0.0,
            rebaked: HashMap::new(),
            uploading: VecDeque::new(),
        }
    }

    /// The volume an entity throws its shadow from, when its artwork has one.
    pub fn volume_of(&self, entity: &Entity) -> Option<u32> {
        self.volumes.index_of(entity.texture_source())
    }

    /// Plans the shadows `fires` throw on `casters` this frame and sends the new ones to the strip
    /// under the atlas.
    pub fn plan_fire_shadows(
        &mut self,
        casters: &[crate::lighting::fire_shadow::FireCaster],
        fires: &[crate::lighting::fire_shadow::FireSource],
        dt_seconds: f32,
    ) {
        let metrics = BoxMetrics {
            tile_width: self.tile_width,
            box_height: self.box_height,
        };
        let (patches, writes) = self
            .fire
            .plan(casters, fires, &self.volumes, metrics, dt_seconds);
        for write in writes {
            self.atlas.put_fire(
                write.slot,
                write.stamp.width,
                write.stamp.height,
                &write.stamp.alpha,
            );
        }
        self.fire_patches = patches;
    }

    /// Queues this frame's fire shadows over the ground cells they cover, each at its own column's
    /// level, to be sorted with the baked ones.
    pub fn collect_fire_shadows(
        &self,
        ground_level: impl Fn(i32, i32) -> Option<f64>,
        projection: ProjectionConfig,
        out: &mut Vec<SpriteDraw>,
    ) {
        use crate::lighting::shadow_view_atlas::fire_uv;
        let per = f64::from(crate::lighting::fire_shadow::FIRE_STAMP_PIXELS_PER_TILE);
        let (near, far) = (0.5, per - 0.5);
        for patch in &self.fire_patches {
            for ((x, y), square_x, square_y) in patch.cells() {
                let Some(level) = ground_level(x, y) else {
                    continue;
                };
                let corner = |dx: f64, dy: f64| {
                    let point = project_block(
                        GridPoint {
                            x: f64::from(x) + dx,
                            y: f64::from(y) + dy,
                        },
                        level,
                        projection,
                    );
                    (point.screen_x, point.screen_y)
                };
                let texel = |dx: f64, dy: f64| {
                    fire_uv(
                        patch.slot,
                        (f64::from(square_x) + dx, f64::from(square_y) + dy),
                    )
                };
                out.push(SpriteDraw::ground_shadow(
                    ground_key(
                        f64::from(x) + 0.5,
                        f64::from(y) + 0.5,
                        level,
                        GROUND_SHADOW_LAYER,
                        projection.tile_height,
                    ),
                    [
                        corner(0.0, 0.0),
                        corner(1.0, 0.0),
                        corner(1.0, 1.0),
                        corner(0.0, 1.0),
                    ],
                    [
                        texel(near, near),
                        texel(far, near),
                        texel(far, far),
                        texel(near, far),
                    ],
                    patch.opacity,
                ));
            }
        }
    }

    /// Whether this phase's light casts shadows at all: at night it does not, and nothing is baked.
    pub fn casts(&self) -> bool {
        self.light.opacity() > 0.0
    }

    /// Whether a phase change is still being baked: some chunk has yet to be laid for the new light.
    pub fn rebaking(&self) -> bool {
        (self.phase_fade.active || !self.uploading.is_empty()) && self.casts()
    }

    /// The phase used by the current bake.
    pub fn phase(&self) -> BakePhase {
        self.phase
    }

    /// How far in a chunk's shadows have eased, `0.0` straight after its bake lands.
    pub fn chunk_fade(&self, coord: ChunkCoord) -> f32 {
        self.chunks
            .get(&coord)
            .map_or(0.0, |baked| self.fade_in(baked))
    }

    /// How visible a chunk's shadows are in `[0, 1]`: a stale bake stays whole, a fresh one eases in.
    fn fade_in(&self, baked: &Baked) -> f32 {
        if baked.stale {
            1.0
        } else {
            fade_of(baked.born)
        }
    }

    /// The opacity a chunk's shadows are drawn with: its own light's, times its fade.
    fn opacity_of(&self, baked: &Baked) -> f32 {
        let light = if baked.stale {
            self.previous_opacity
        } else {
            self.light.opacity()
        };
        (light * f64::from(self.fade_in(baked))) as f32
    }

    /// Selects a phase. The maps of the previous light stay up, as they were, until each chunk's
    /// new bake starts to be laid; a phase that casts no shadows discards them at once.
    pub fn set_phase(&mut self, phase: BakePhase) {
        if self.phase == phase {
            return;
        }
        let leaving = self.light.opacity();
        self.phase = phase;
        self.light = phase.light();
        self.stamps.borrow_mut().clear();
        self.phase_fade.phase_changed();
        if let Some(job) = self.working.take()
            && !self.chunks.contains_key(&job.coord)
        {
            self.atlas.release(job.coord);
        }
        self.patches.clear();
        self.patching = None;
        self.rebaked.clear();
        self.uploading.clear();
        if self.casts() {
            for baked in self.chunks.values_mut() {
                baked.stale = true;
            }
            self.previous_opacity = leaving;
        } else {
            for coord in self.chunks.keys().copied().collect::<Vec<_>>() {
                self.atlas.release(coord);
            }
            self.chunks.clear();
        }
    }

    /// Drops the bake of `coord` so the next update pass bakes it again: what an edit to that
    /// chunk's terrain or entities asks for, since its light no longer matches the ground.
    pub fn forget(&mut self, coord: ChunkCoord) {
        self.patches.retain(|patch| patch.coord != coord);
        if self
            .patching
            .as_ref()
            .is_some_and(|job| job.patch.coord == coord)
        {
            self.patching = None;
        }
        self.chunks.remove(&coord);
        self.rebaked.remove(&coord);
        self.uploading.retain(|item| item.coord != coord);
        self.atlas.release(coord);
        if self.working.as_ref().is_some_and(|job| job.coord == coord) {
            self.working = None;
        }
    }

    /// Takes out of the bake the shadow of what was just removed from the world: the columns of
    /// `stale` are baked again, a patch at a time, and copied over the maps of the chunks they fall
    /// in, instead of baking those chunks whole.
    pub fn erase(&mut self, manager: &ChunkManager, stale: iso::grid::WorldRect) {
        let reach = iso::grid::WorldRect {
            min_x: stale.min_x - iso::lighting::SHADOW_MAP_MARGIN,
            min_y: stale.min_y - iso::lighting::SHADOW_MAP_MARGIN,
            max_x: stale.max_x + iso::lighting::SHADOW_MAP_MARGIN,
            max_y: stale.max_y + iso::lighting::SHADOW_MAP_MARGIN,
        };
        for coord in iso::grid::chunks_in_rect(reach) {
            if self.working.as_ref().is_some_and(|job| job.coord == coord) {
                self.working = None;
            }
            if !self.chunks.contains_key(&coord) {
                continue;
            }
            let casters = self.casters_of(manager, coord);
            if let Some(baked) = self.chunks.get_mut(&coord) {
                baked.casters = casters;
            }
            if self.atlas.holds(coord)
                && let Some(patch) = iso::lighting::patch_of(coord, stale)
            {
                self.patches.push_back(patch);
            }
        }
    }

    /// Opens the next patch whose chunk is still baked and in the atlas.
    fn start_patch(&mut self, manager: &ChunkManager) -> bool {
        while let Some(patch) = self.patches.pop_front() {
            if !self.chunks.contains_key(&patch.coord) || !self.atlas.holds(patch.coord) {
                continue;
            }
            let casters = around(patch.coord)
                .iter()
                .flat_map(|coord| self.casters_of(manager, *coord))
                .collect();
            let chunk = iso::lighting::chunk_map_area(patch.coord);
            let ground =
                Self::ground_field(manager, chunk.min_x, chunk.min_y, chunk.max_x, chunk.max_y);
            self.patch_scratch.move_to(patch.baked);
            let level_at = |x: i32, y: i32| manager.column_at(x, y).map(|c| f64::from(c.elevation));
            let map = GroundBake::new(&self.patch_scratch, &level_at);
            self.patching = Some(PatchJob {
                patch,
                casters,
                ground,
                map,
            });
            return true;
        }
        false
    }

    /// Does one piece of the patch in hand; once it is laid, copies it over its chunk's map and
    /// reads which of its columns carry coverage now.
    fn advance_patch(&mut self, manager: &ChunkManager) {
        let Some(mut job) = self.patching.take() else {
            return;
        };
        let more = lay_step(
            BakeTools {
                masks: &self.masks,
                volumes: &self.volumes,
                stamps: &self.stamps,
                light: self.light.shadow,
                metrics: BoxMetrics {
                    tile_width: self.tile_width,
                    box_height: self.box_height,
                },
            },
            &mut self.patch_scratch,
            &mut job.map,
            &job.casters,
            &job.ground,
        );
        if more {
            self.patching = Some(job);
            return;
        }
        let coord = job.patch.coord;
        let copy = iso::lighting::copy_patch(
            &self.patch_scratch,
            job.patch.inner,
            iso::lighting::chunk_map_area(coord),
        );
        self.atlas.put_part(coord, &copy);
        let (Some(baked), Some(columns)) =
            (self.chunks.get_mut(&coord), manager.terrain_chunk(coord))
        else {
            return;
        };
        let inner = job.patch.inner;
        let per_tile = self.patch_scratch.pixels_per_tile;
        let width = self.patch_scratch.width;
        for (index, column) in columns.iter().enumerate() {
            let (x, y) = (column.coord.x, column.coord.y);
            if x < inner.min_x || x > inner.max_x || y < inner.min_y || y > inner.max_y {
                continue;
            }
            let Some((from_x, from_y)) = self.patch_scratch.square_of(x, y) else {
                continue;
            };
            let any = (from_y..from_y + per_tile).any(|row| {
                let start = (row * width + from_x) as usize;
                self.patch_scratch.alpha[start..start + per_tile as usize]
                    .iter()
                    .any(|&texel| texel > 0)
            });
            if let Some(slot) = baked.ground.get_mut(index) {
                *slot = any;
            }
        }
    }

    /// Spends up to [`BAKE_BUDGET_MS`] bringing the bake up to date for `shown`, forgets what the
    /// stream no longer holds, and eases the chunks baked for a phase change in with `dt_seconds`
    /// of real time.
    pub fn update(&mut self, manager: &ChunkManager, shown: &[ChunkCoord], dt_seconds: f32) {
        let dropped: Vec<ChunkCoord> = self
            .chunks
            .keys()
            .copied()
            .filter(|coord| !manager.is_discovered(*coord))
            .collect();
        for coord in dropped {
            self.chunks.remove(&coord);
            self.rebaked.remove(&coord);
            self.uploading.retain(|item| item.coord != coord);
            self.atlas.release(coord);
        }
        let step = dt_seconds.max(0.0);
        for baked in self.chunks.values_mut() {
            baked.born = (baked.born + step).min(SHADOW_FADE_SECONDS);
        }
        debug_assert!(
            shown.len() <= shadow_view_atlas::SLOT_COUNT,
            "{} chunks shown against {} shadow slots: the atlas will thrash",
            shown.len(),
            shadow_view_atlas::SLOT_COUNT
        );
        for coord in shown {
            self.atlas.touch(*coord);
        }
        if !self.casts() {
            return;
        }
        if let Some(job) = &self.working {
            let stale = !manager.is_discovered(job.coord)
                || neighbours_loaded(manager, job.coord) != job.against;
            if stale {
                self.working = None;
            }
        }
        self.upload_rebaked();
        let until = get_time() + BAKE_BUDGET_MS / 1000.0;
        while self.patching.is_some() || self.start_patch(manager) {
            self.advance_patch(manager);
            if get_time() >= until {
                return;
            }
        }
        loop {
            if self.working.is_none() {
                let Some(coord) = self.next_to_bake(manager, shown) else {
                    self.commit_rebaked();
                    self.phase_fade.idle();
                    return;
                };
                self.start(manager, coord);
            }
            let fin = self.advance(manager);
            if fin {
                let Some(job) = self.working.take() else {
                    return;
                };
                let Pending {
                    coord,
                    against,
                    own,
                    shade,
                    shaded,
                    stairs,
                    faces,
                    deferred,
                    held,
                    ..
                } = job;
                let baked = Baked {
                    ground: shade,
                    shaded,
                    stairs,
                    casters: own,
                    faces,
                    baked_against: against,
                    born: if deferred {
                        DEFERRED_HEAD_START
                    } else {
                        self.phase_fade.fresh_born()
                    },
                    stale: false,
                };
                if deferred {
                    self.rebaked.insert(coord, Rebaked { baked, alpha: held });
                } else {
                    self.chunks.insert(coord, baked);
                }
            }
            if get_time() >= until {
                return;
            }
        }
    }

    /// The phase change is baked everywhere: the previous shadows go and the new ones start for
    /// the atlas, together.
    fn commit_rebaked(&mut self) {
        self.chunks.retain(|_, baked| !baked.stale);
        for (coord, rebaked) in std::mem::take(&mut self.rebaked) {
            self.uploading.push_back(Uploading {
                coord,
                rebaked,
                from: 0,
            });
        }
    }

    /// Sends a few bands of the rebaked maps to the atlas; a chunk shows once all of its map is in.
    fn upload_rebaked(&mut self) {
        for _ in 0..UPLOAD_BANDS_PER_FRAME {
            let Some(front) = self.uploading.front_mut() else {
                return;
            };
            let turned_out = self.atlas.put_alpha_rows(
                front.coord,
                &front.rebaked.alpha,
                front.from,
                UPLOAD_ROWS,
            );
            if let Some(coord) = turned_out {
                self.chunks.remove(&coord);
            }
            front.from += UPLOAD_ROWS;
            if front.from >= shadow_view_atlas::SLOT_TEXELS
                && let Some(done) = self.uploading.pop_front()
            {
                self.chunks.insert(done.coord, done.rebaked.baked);
            }
        }
    }

    /// The chunk most worth baking next: one that has no shadows at all before one that has shadows
    /// baked against fewer neighbours than it has now.
    fn next_to_bake(&self, manager: &ChunkManager, shown: &[ChunkCoord]) -> Option<ChunkCoord> {
        let mut first_time = None;
        let mut again = None;
        for coord in shown.iter().filter(|coord| manager.is_visible(**coord)) {
            if self.rebaked.contains_key(coord)
                || self.uploading.iter().any(|up| up.coord == *coord)
            {
                continue;
            }
            match self.chunks.get(coord) {
                Some(baked)
                    if !baked.stale
                        && baked.baked_against == neighbours_loaded(manager, *coord)
                        && self.atlas.holds(*coord) => {}
                Some(_) => again = again.or(Some(*coord)),
                None => {
                    first_time = Some(*coord);
                    break;
                }
            }
        }
        first_time.or(again)
    }

    /// Whether the bake has nothing left to do for `shown`: no job in hand, nothing left to bake,
    /// and every chunk shown faded all the way in.
    pub fn settled(&self, manager: &ChunkManager, shown: &[ChunkCoord]) -> bool {
        if !self.casts() {
            return true;
        }
        self.working.is_none()
            && self.uploading.is_empty()
            && self.patching.is_none()
            && self.patches.is_empty()
            && self.next_to_bake(manager, shown).is_none()
            && shown.iter().all(|coord| self.chunk_fade(*coord) >= 1.0)
    }

    /// Does one piece of the job in hand, and says whether that was the last of it.
    fn advance(&mut self, manager: &ChunkManager) -> bool {
        let Some(mut job) = self.working.take() else {
            return false;
        };
        let mut finished = false;
        match job.stage {
            Reading::Map => {
                let more = lay_step(
                    BakeTools {
                        masks: &self.masks,
                        volumes: &self.volumes,
                        stamps: &self.stamps,
                        light: self.light.shadow,
                        metrics: BoxMetrics {
                            tile_width: self.tile_width,
                            box_height: self.box_height,
                        },
                    },
                    &mut self.scratch,
                    &mut job.map,
                    &job.casters,
                    &job.ground,
                );
                if !more {
                    job.stage = Reading::Upload(0);
                }
            }
            Reading::Upload(_) if job.deferred => {
                job.held = self.scratch.alpha.clone();
                job.stage = Reading::Ground(0);
            }
            Reading::Upload(from) => {
                if let Some(turned_out) =
                    self.atlas
                        .put_rows(job.coord, &self.scratch, from, UPLOAD_ROWS)
                {
                    self.chunks.remove(&turned_out);
                }
                job.stage = if from + UPLOAD_ROWS >= shadow_view_atlas::SLOT_TEXELS {
                    Reading::Ground(0)
                } else {
                    Reading::Upload(from + UPLOAD_ROWS)
                };
            }
            Reading::Ground(from) => {
                let done = self.ground_cover(
                    manager,
                    job.coord,
                    from,
                    GROUND_SHADE_COLUMNS,
                    &mut job.shade,
                );
                job.stage = if done == 0 {
                    Reading::Entities(0)
                } else {
                    Reading::Ground(from + done)
                };
            }
            Reading::Entities(from) => {
                let done = self.shade_entities(
                    manager,
                    job.coord,
                    &job.casters,
                    &job.ground,
                    Window {
                        from,
                        count: ENTITIES_PER_STEP,
                    },
                    &mut job.shaded,
                );
                job.stage = if done == 0 {
                    job.stairs = self.shade_stairs(manager, job.coord, &job.casters, &job.ground);
                    job.walls = Self::walls_of(manager, job.coord);
                    Reading::Faces(0)
                } else {
                    Reading::Entities(from + done)
                };
            }
            Reading::Faces(from) => {
                let done = self.shade_faces(
                    &job.walls,
                    &job.casters,
                    &job.ground,
                    Window {
                        from,
                        count: FACES_PER_STEP,
                    },
                    &mut job.faces,
                );
                if done == 0 {
                    finished = true;
                } else {
                    job.stage = Reading::Faces(from + done);
                }
            }
        }
        self.working = Some(job);
        finished
    }

    /// Opens a bake of `coord`, up to the point where there is a map to lay into.
    fn start(&mut self, manager: &ChunkManager, coord: ChunkCoord) {
        let min_x = coord.cx * CHUNK_SIZE;
        let min_y = coord.cy * CHUNK_SIZE;
        let area = MapArea::around(min_x, min_y, min_x + CHUNK_SIZE - 1, min_y + CHUNK_SIZE - 1);
        let own = self.casters_of(manager, coord);
        let mut casters = own.clone();
        for other in around(coord) {
            if other == coord {
                continue;
            }
            match self.chunks.get(&other) {
                Some(baked) => casters.extend_from_slice(&baked.casters),
                None => casters.extend(self.casters_of(manager, other)),
            }
        }

        self.scratch.move_to(area);
        let level_at = |x: i32, y: i32| manager.column_at(x, y).map(|c| f64::from(c.elevation));
        let ground = Self::ground_field(manager, area.min_x, area.min_y, area.max_x, area.max_y);
        let map = GroundBake::new(&self.scratch, &level_at);
        let columns = manager
            .terrain_chunk(coord)
            .map_or(0, <[TerrainColumn]>::len);
        self.working = Some(Pending {
            coord,
            against: neighbours_loaded(manager, coord),
            own,
            casters,
            ground,
            map,
            shade: Vec::with_capacity(columns),
            shaded: HashMap::new(),
            stairs: HashMap::new(),
            walls: Vec::new(),
            faces: Vec::new(),
            stage: Reading::Map,
            deferred: self.chunks.get(&coord).is_some_and(|baked| baked.stale),
            held: Vec::new(),
        });
    }

    fn ground_field(
        manager: &ChunkManager,
        min_x: i32,
        min_y: i32,
        max_x: i32,
        max_y: i32,
    ) -> HeightField {
        HeightField::new(min_x, min_y, max_x, max_y, |x, y| {
            manager.column_at(x, y).map(|c| f64::from(c.elevation))
        })
    }

    /// Reads back which of `count` columns from `from` carry any coverage at all, appends the
    /// answers to `out`, and says how many columns it got through — fewer at the chunk's end.
    fn ground_cover(
        &self,
        manager: &ChunkManager,
        coord: ChunkCoord,
        from: usize,
        count: usize,
        out: &mut Vec<bool>,
    ) -> usize {
        let columns = manager
            .terrain_chunk(coord)
            .map_or(0, <[TerrainColumn]>::len);
        let Some(chunk) = manager
            .terrain_chunk(coord)
            .filter(|_| !self.scratch.is_empty())
        else {
            let blank = columns.saturating_sub(from).min(count);
            out.extend(std::iter::repeat_n(false, blank));
            return blank;
        };
        let per_tile = self.scratch.pixels_per_tile;
        let width = self.scratch.width;
        let mut done = 0;
        for column in chunk.iter().skip(from).take(count) {
            done += 1;
            let Some((from_x, from_y)) = self.scratch.square_of(column.coord.x, column.coord.y)
            else {
                out.push(false);
                continue;
            };
            let any = (from_y..from_y + per_tile).any(|y| {
                let row = (y * width) as usize;
                self.scratch.alpha[row + from_x as usize..row + (from_x + per_tile) as usize]
                    .iter()
                    .any(|&texel| texel > 0)
            });
            out.push(any);
        }
        done
    }

    /// The chunk's entities as casters, in the drawing's own measurements.
    fn casters_of(&self, manager: &ChunkManager, coord: ChunkCoord) -> Vec<ShadowCaster> {
        let Some(entities) = manager.entities_chunk(coord) else {
            return Vec::new();
        };
        entities
            .iter()
            .flat_map(|entity| self.casters_for(entity))
            .collect()
    }

    /// One entity as casters: one per strip of its drawing (a screen column of its footprint), each
    /// standing on the cell that keys the strip and owning the band of the artwork that rests there.
    fn casters_for(&self, entity: &Entity) -> Vec<ShadowCaster> {
        let Some(silhouette) = self.masks.index_of(entity.texture_source()) else {
            return Vec::new();
        };
        let Some(extent) = self.extent_of(entity) else {
            return Vec::new();
        };
        let size = entity.size();
        let strips = iso::entities::strip_count(size);
        let from_left = entity.strips_from_left();
        // One cell along either axis moves half a tile across the screen and a quarter of one
        // down it, the 2:1 projection the whole engine draws in.
        let (half, quarter) = (self.tile_width / 2.0, self.tile_width / 4.0);
        let step_x = if from_left { half } else { -half };
        let elevation = f64::from(entity.elevation());
        let volume = self.volumes.index_of(entity.texture_source());
        // The volume stands on the anchor cell; the first strip lays it unless that strip is keyed
        // by another cell, in which case a caster with no band of its own lays it.
        let anchor_keys_first = iso::entities::strip_cell(size, from_left, 0) == (0, 0);
        let caster = |(dx, dy): (i32, i32), crop, cast| ShadowCaster {
            foot: (
                f64::from(entity.x() + dx) + 0.5,
                f64::from(entity.y() + dy) + 0.5,
            ),
            elevation,
            // The artwork does not move: it is the ground point under it that walks
            // along the footprint, so the extent walks back by as much.
            extent: SpriteExtent {
                left: extent.left - f64::from(dx - dy) * half,
                top: extent.top + f64::from(dx + dy) * quarter,
                ..extent
            },
            silhouette,
            crop,
            cast,
        };
        let mut casters: Vec<ShadowCaster> = (0..strips)
            .map(|index| {
                let cell = iso::entities::strip_cell(size, from_left, index);
                caster(
                    cell,
                    band_of(index, strips, step_x),
                    match (volume, index) {
                        (None, _) => GroundCast::Silhouette,
                        (Some(volume), 0) if anchor_keys_first => GroundCast::Volume(volume),
                        (Some(_), _) => GroundCast::Skip,
                    },
                )
            })
            .collect();
        if let (Some(volume), false) = (volume, anchor_keys_first) {
            casters.push(caster((0, 0), Some((0.0, 0.0)), GroundCast::Volume(volume)));
        }
        casters
    }

    /// Where an entity's artwork is drawn around the ground point it stands on.
    fn extent_of(&self, entity: &Entity) -> Option<SpriteExtent> {
        let ink = self.masks.ink_of(entity.texture_source())?;
        Some(extent_of_ink(ink, self.tile_width))
    }

    /// The lattices of the chunk's own entities, `window` of them, for the ones something shades;
    /// returns how many it processed.
    fn shade_entities(
        &self,
        manager: &ChunkManager,
        coord: ChunkCoord,
        casters: &[ShadowCaster],
        ground: &HeightField,
        window: Window,
        out: &mut HashMap<(i32, i32), ShadeGrid>,
    ) -> usize {
        let Some(entities) = manager.entities_chunk(coord) else {
            return 0;
        };
        let masks = &self.masks;
        let mut processed = 0;
        for entity in entities.iter().skip(window.from).take(window.count) {
            processed += 1;
            let Some(extent) = self.extent_of(entity) else {
                continue;
            };
            let receiver = ShadowReceiver {
                foot: (f64::from(entity.x()) + 0.5, f64::from(entity.y()) + 0.5),
                elevation: f64::from(entity.elevation()),
                extent,
            };
            // Its own strips stand on every cell of its footprint and must not shade it.
            let cells = iso::entities::get_entity_footprint_for(entity);
            let others: Vec<ShadowCaster> = casters
                .iter()
                .copied()
                .filter(|caster| {
                    !cells.iter().any(|cell| {
                        caster.foot == (f64::from(cell.x) + 0.5, f64::from(cell.y) + 0.5)
                    })
                })
                .collect();
            if let Some(grid) = shade_grid(
                &receiver,
                &others,
                &self.light.shadow,
                BoxMetrics {
                    tile_width: self.tile_width,
                    box_height: self.box_height,
                },
                &|index| masks.silhouette_of(index),
                Some(ground),
                ShadeLatticeSpec {
                    opacity: self.light.opacity(),
                    columns: ENTITY_SHADE_COLUMNS,
                    rows: ENTITY_SHADE_ROWS,
                },
            ) {
                out.insert((entity.x(), entity.y()), grid);
            }
        }
        processed
    }

    /// The shadows falling on each stairs sprite of the chunk: it is shaded as a sprite, through its
    /// own outline, because it does not fill its cell.
    fn shade_stairs(
        &self,
        manager: &ChunkManager,
        coord: ChunkCoord,
        casters: &[ShadowCaster],
        ground: &HeightField,
    ) -> HashMap<(i32, i32), ShadeGrid> {
        let mut out = HashMap::new();
        let Some(columns) = manager.terrain_chunk(coord) else {
            return out;
        };
        let masks = &self.masks;
        for column in columns
            .iter()
            .filter(|c| c.surface == TerrainMaterial::Stairs)
        {
            let Some(direction) = stairs_direction(column.coord, column.elevation, |at| {
                let other = manager.column_at(at.x, at.y)?;
                Some((other.surface, other.elevation))
            }) else {
                continue;
            };
            let Some(ink) = stairs_sprite_source(direction).and_then(|s| masks.ink_of(s)) else {
                continue;
            };
            let mut extent = extent_of_ink(ink, self.tile_width);
            // The block is drawn one step below the top of its column.
            extent.top += self.box_height;
            let receiver = ShadowReceiver {
                foot: (
                    f64::from(column.coord.x) + 0.5,
                    f64::from(column.coord.y) + 0.5,
                ),
                elevation: f64::from(column.elevation),
                extent,
            };
            if let Some(grid) = shade_grid(
                &receiver,
                casters,
                &self.light.shadow,
                BoxMetrics {
                    tile_width: self.tile_width,
                    box_height: self.box_height,
                },
                &|index| masks.silhouette_of(index),
                Some(ground),
                ShadeLatticeSpec {
                    opacity: self.light.opacity(),
                    columns: ENTITY_SHADE_COLUMNS,
                    rows: ENTITY_SHADE_ROWS,
                },
            ) {
                out.insert((column.coord.x, column.coord.y), grid);
            }
        }
        out
    }

    /// The shadow on the stairs standing at `cell`, ready to draw the sprite with.
    pub fn stairs_shade(&self, coord: ChunkCoord, cell: (i32, i32)) -> Option<Rc<ShadeLattice>> {
        let baked = self.chunks.get(&coord)?;
        lattice_of(baked.stairs.get(&cell)?, self.fade_in(baked))
    }

    /// The chunk's exposed vertical faces, ready to be shaded one step at a time.
    fn walls_of(manager: &ChunkManager, coord: ChunkCoord) -> Vec<TerrainFace> {
        let Some(columns) = manager.terrain_chunk(coord) else {
            return Vec::new();
        };
        let level_at = |x: i32, y: i32| manager.column_at(x, y).map(|c| f64::from(c.elevation));
        terrain_faces(
            columns
                .iter()
                .map(|c| (c.coord.x, c.coord.y, f64::from(c.elevation), c.surface)),
            level_at,
            FACE_FLOOR,
        )
    }

    /// The shadow on `window` of the exposed faces starting at `window.from`, appended to `out`;
    /// returns how many it processed.
    fn shade_faces(
        &self,
        walls: &[TerrainFace],
        casters: &[ShadowCaster],
        ground: &HeightField,
        window: Window,
        out: &mut Vec<(TerrainFace, Rc<ShadeLattice>)>,
    ) -> usize {
        let masks = &self.masks;
        let mut processed = 0;
        for face in walls.iter().skip(window.from).take(window.count) {
            processed += 1;
            // A stairs sprite does not fill its cell: a face shadow would spill past its silhouette.
            if face.material == TerrainMaterial::Stairs {
                continue;
            }
            let mut grid =
                Vec::with_capacity(((FACE_SHADE_STEPS + 1) * (FACE_SHADE_STEPS + 1)) as usize);
            let mut any = false;
            for row in 0..=FACE_SHADE_STEPS {
                let down = f64::from(row) / f64::from(FACE_SHADE_STEPS);
                for column in 0..=FACE_SHADE_STEPS {
                    let along = f64::from(column) / f64::from(FACE_SHADE_STEPS);
                    let (x, y, elevation) = face.point(along, down);
                    let coverage = shaded_at(
                        ShadowPoint { x, y, elevation },
                        casters,
                        &self.light.shadow,
                        self.tile_width,
                        self.box_height,
                        &|index| masks.silhouette_of(index),
                        Some(ground),
                    );
                    any |= coverage > 0.0;
                    grid.push(coverage as f32);
                }
            }
            if any {
                out.push((
                    *face,
                    Rc::new(ShadeLattice::from_coverage(
                        FACE_SHADE_STEPS,
                        FACE_SHADE_STEPS,
                        grid,
                    )),
                ));
            }
        }
        processed
    }

    /// Queues the shadow on every exposed vertical face of `coord`'s ground.
    pub fn collect_faces(
        &self,
        coord: ChunkCoord,
        projection: ProjectionConfig,
        out: &mut Vec<SpriteDraw>,
    ) {
        let Some(baked) = self.chunks.get(&coord) else {
            return;
        };
        let opacity = self.opacity_of(baked);
        let (screen_w, screen_h) = (f64::from(screen_width()), f64::from(screen_height()));
        for (face, shade) in &baked.faces {
            let corner = |along: f64, down: f64| {
                let (x, y, level) = face.point(along, down);
                let point = project_block(GridPoint { x, y }, level, projection);
                (point.screen_x, point.screen_y)
            };
            let corners = [
                corner(0.0, 0.0),
                corner(1.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 1.0),
            ];
            let left = corners.iter().fold(f64::INFINITY, |l, c| l.min(c.0));
            let right = corners.iter().fold(f64::NEG_INFINITY, |r, c| r.max(c.0));
            let top = corners.iter().fold(f64::INFINITY, |t, c| t.min(c.1));
            let bottom = corners.iter().fold(f64::NEG_INFINITY, |b, c| b.max(c.1));
            if right < 0.0 || left > screen_w || bottom < 0.0 || top > screen_h {
                continue;
            }
            out.push(SpriteDraw::face_shadow(
                ground_key(
                    f64::from(face.x) + 0.5,
                    f64::from(face.y) + 0.5,
                    face.top,
                    GROUND_SHADOW_LAYER,
                    projection.tile_height,
                ),
                corners,
                Rc::clone(shade),
                opacity,
            ));
        }
    }

    /// The shadows falling on the entity standing at `cell`, if any were baked.
    pub fn shade_of(&self, coord: ChunkCoord, cell: (i32, i32)) -> Option<&ShadeGrid> {
        self.chunks.get(&coord)?.shaded.get(&cell)
    }

    /// The shadows falling on something standing where the player is, sampled now.
    pub fn shade_moving(
        &self,
        manager: &ChunkManager,
        receiver: &ShadowReceiver,
    ) -> Option<ShadeGrid> {
        let cell = WorldCoord {
            x: receiver.foot.0.floor() as i32,
            y: receiver.foot.1.floor() as i32,
        };
        let home = to_chunk_coord(cell);
        let ground = Self::ground_field(manager, cell.x, cell.y, cell.x, cell.y);
        let casters: Vec<ShadowCaster> = around(home)
            .into_iter()
            .filter_map(|coord| self.chunks.get(&coord))
            .flat_map(|baked| baked.casters.iter().copied())
            .collect();
        let masks = &self.masks;
        shade_grid(
            receiver,
            &casters,
            &self.light.shadow,
            BoxMetrics {
                tile_width: self.tile_width,
                box_height: self.box_height,
            },
            &|index| masks.silhouette_of(index),
            Some(&ground),
            ShadeLatticeSpec {
                opacity: self.light.opacity(),
                columns: SHADE_COLUMNS,
                rows: SHADE_ROWS,
            },
        )
    }

    /// How dark the baked shadows and the ground itself already make each of `points`, as the
    /// opacity the ground shadow is drawn with there.
    pub fn shade_points(&self, manager: &ChunkManager, points: &[ShadowPoint]) -> Vec<f32> {
        let Some(first) = points.first() else {
            return Vec::new();
        };
        let home = to_chunk_coord(WorldCoord {
            x: first.x.floor() as i32,
            y: first.y.floor() as i32,
        });
        let (mut low, mut high) = ((first.x, first.y), (first.x, first.y));
        for point in points {
            low = (low.0.min(point.x), low.1.min(point.y));
            high = (high.0.max(point.x), high.1.max(point.y));
        }
        let ground = Self::ground_field(
            manager,
            low.0.floor() as i32,
            low.1.floor() as i32,
            high.0.floor() as i32,
            high.1.floor() as i32,
        );
        let casters: Vec<ShadowCaster> = around(home)
            .into_iter()
            .filter_map(|coord| self.chunks.get(&coord))
            .flat_map(|baked| baked.casters.iter().copied())
            .collect();
        let masks = &self.masks;
        let opacity = self.light.opacity();
        points
            .iter()
            .map(|point| {
                let coverage = iso::lighting::shaded_at(
                    *point,
                    &casters,
                    &self.light.shadow,
                    self.tile_width,
                    self.box_height,
                    &|index| masks.silhouette_of(index),
                    Some(&ground),
                );
                (coverage.clamp(0.0, 1.0) * opacity) as f32
            })
            .collect()
    }

    /// Queues the ground shadow of every shaded column of `chunk`, to be sorted and drawn with
    /// everything else.
    pub fn collect_ground(
        &self,
        coord: ChunkCoord,
        columns: &[TerrainColumn],
        projection: ProjectionConfig,
        out: &mut Vec<SpriteDraw>,
    ) {
        let Some(baked) = self.chunks.get(&coord) else {
            return;
        };
        let Some(slot) = self.atlas.slot_of(coord) else {
            return;
        };
        let opacity = self.opacity_of(baked);
        let (screen_w, screen_h) = (f64::from(screen_width()), f64::from(screen_height()));
        let half_tile = projection.tile_width / 2.0;
        let per_tile = f64::from(SHADOW_MAP_PIXELS_PER_TILE);
        let (near, far) = (0.5, per_tile - 0.5);
        for (index, column) in columns.iter().enumerate() {
            if !baked.ground.get(index).copied().unwrap_or(false)
                || column.surface == TerrainMaterial::Stairs
            {
                continue;
            }
            let Some((square_x, square_y)) = square_in_slot(coord, column.coord.x, column.coord.y)
            else {
                continue;
            };
            let level = f64::from(column.elevation);
            let corner = |dx: f64, dy: f64| {
                let point = project_block(
                    GridPoint {
                        x: f64::from(column.coord.x) + dx,
                        y: f64::from(column.coord.y) + dy,
                    },
                    level,
                    projection,
                );
                (point.screen_x, point.screen_y)
            };
            let corners = [
                corner(0.0, 0.0),
                corner(1.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 1.0),
            ];
            if corners[0].0 + half_tile < 0.0
                || corners[0].0 - half_tile > screen_w
                || corners[0].1 < 0.0
                || corners[2].1 > screen_h
            {
                continue;
            }
            let texel = |dx: f64, dy: f64| {
                atlas_uv(slot, (f64::from(square_x) + dx, f64::from(square_y) + dy))
            };
            let map_uv = [
                texel(near, near),
                texel(far, near),
                texel(far, far),
                texel(near, far),
            ];
            out.push(SpriteDraw::ground_shadow(
                ground_key(
                    f64::from(column.coord.x) + 0.5,
                    f64::from(column.coord.y) + 0.5,
                    f64::from(column.elevation),
                    GROUND_SHADOW_LAYER,
                    projection.tile_height,
                ),
                corners,
                map_uv,
                opacity,
            ));
        }
    }
}

/// Where a measured drawing is drawn around the ground point it stands on, in screen pixels.
fn band_of(index: i32, cells: i32, step_x: f64) -> Option<(f64, f64)> {
    if cells <= 1 || step_x == 0.0 {
        return None;
    }
    let (near, far) = (0.0, step_x);
    let (from, to) = if step_x > 0.0 {
        (near, far)
    } else {
        (far, near)
    };
    Some((
        if index == 0 { f64::NEG_INFINITY } else { from },
        if index == cells - 1 {
            f64::INFINITY
        } else {
            to
        },
    ))
}

pub fn extent_of_ink(ink: InkBox, tile_width: f64) -> SpriteExtent {
    let layout = iso::assets::ink_layout(ScreenPoint { x: 0.0, y: 0.0 }, ink, tile_width);
    SpriteExtent {
        left: layout.x,
        top: layout.y,
        width: layout.width,
        height: layout.height,
    }
}

/// The receiver a sprite drawn into `layout` standing on `foot` at `elevation` makes.
pub fn receiver_of(
    layout: SpriteLayout,
    feet: ScreenPoint,
    foot: (f64, f64),
    elevation: f64,
) -> ShadowReceiver {
    ShadowReceiver {
        foot,
        elevation,
        extent: SpriteExtent {
            left: layout.x - feet.x,
            top: layout.y - feet.y,
            width: layout.width,
            height: layout.height,
        },
    }
}

/// A lattice ready to draw a sprite with, or `None` when nothing shades it after all — or when
/// `fade` is zero, so a chunk straight out of its bake draws as one unshaded quad.
pub fn lattice_of(grid: &ShadeGrid, fade: f32) -> Option<Rc<ShadeLattice>> {
    (fade > 0.0 && !grid.is_clear()).then(|| Rc::new(ShadeLattice::faded(grid, fade)))
}

/// The nine chunks around `coord`, itself included, in a fixed order.
struct BakeTools<'a> {
    masks: &'a SilhouetteMasks,
    volumes: &'a ShadowVolumes,
    stamps: &'a RefCell<HashMap<u32, Rc<ShadowStamp>>>,
    light: iso::lighting::ShadowProjection,
    metrics: BoxMetrics,
}

/// Does one piece of laying `casters` and `ground` into `map` with `bake`, and says whether any was
/// left; a volume's stamp is laid the first time it is asked for under this light and kept.
fn lay_step(
    tools: BakeTools<'_>,
    map: &mut ShadowMap,
    bake: &mut GroundBake,
    casters: &[ShadowCaster],
    ground: &HeightField,
) -> bool {
    let BakeTools {
        masks,
        volumes,
        stamps,
        light,
        metrics,
    } = tools;
    let stamp_of = |index: u32| {
        if let Some(stamp) = stamps.borrow().get(&index) {
            return Some(Rc::clone(stamp));
        }
        let stamp = Rc::new(volume_stamp(
            volumes.get(index)?,
            &light,
            metrics,
            SHADOW_MAP_PIXELS_PER_TILE,
        ));
        stamps.borrow_mut().insert(index, Rc::clone(&stamp));
        Some(stamp)
    };
    bake.step(
        map,
        casters,
        Some(ground),
        &light,
        metrics,
        CasterShapes {
            silhouette_of: &|index| masks.silhouette_of(index),
            stamp_of: &stamp_of,
        },
    )
}

fn around(coord: ChunkCoord) -> [ChunkCoord; 9] {
    let mut all = [coord; 9];
    let mut at = 0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            all[at] = ChunkCoord {
                cx: coord.cx + dx,
                cy: coord.cy + dy,
            };
            at += 1;
        }
    }
    all
}

/// Which of the nine chunks around `coord` the stream has, as one bit each: what a bake was made
/// against, so it can be made again when a neighbour arrives.
fn neighbours_loaded(manager: &ChunkManager, coord: ChunkCoord) -> u16 {
    around(coord)
        .iter()
        .enumerate()
        .filter(|(_, other)| manager.is_discovered(**other))
        .fold(0, |bits, (at, _)| bits | 1 << at)
}

/// Whether a phase change still owes fresh bakes their ease-in.
#[derive(Default)]
struct PhaseFade {
    active: bool,
}

impl PhaseFade {
    /// The fade clock a chunk that just landed starts from.
    fn fresh_born(&self) -> f32 {
        if self.active {
            0.0
        } else {
            SHADOW_FADE_SECONDS
        }
    }

    /// Opens the window: a phase change just invalidated every map.
    fn phase_changed(&mut self) {
        self.active = true;
    }

    /// Closes the window: an update pass found nothing left to bake.
    fn idle(&mut self) {
        self.active = false;
    }
}

#[cfg(test)]
#[path = "shadow_view.test.rs"]
mod tests;
