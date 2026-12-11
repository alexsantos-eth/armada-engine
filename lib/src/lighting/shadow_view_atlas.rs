//! The shadow maps of the shown chunks, in one texture.

use iso::grid::{CHUNK_SIZE, ChunkCoord};
use iso::lighting::{MapArea, SHADOW_MAP_MARGIN, SHADOW_MAP_PIXELS_PER_TILE, ShadowMap};
use macroquad::prelude::*;

/// A slot's side in texels: a chunk's columns plus the margin its map is baked with.
pub const SLOT_TEXELS: u32 =
    (CHUNK_SIZE + 2 * SHADOW_MAP_MARGIN) as u32 * SHADOW_MAP_PIXELS_PER_TILE;

/// Slots across the atlas, and down it.
pub const SLOTS_ACROSS: u32 = 3;

/// How many chunks the atlas holds at once.
pub const SLOT_COUNT: usize = (SLOTS_ACROSS * SLOTS_ACROSS) as usize;

/// The width of the atlas, and the height of the chunk slots, in texels.
pub const ATLAS_TEXELS: u32 = SLOT_TEXELS * SLOTS_ACROSS;

/// The side of a fire slot, in texels: the strip under the chunk slots holds the shadows that fires
/// throw on the entities near them, one square each.
pub const FIRE_SLOT_TEXELS: u32 = 256;

/// How many fire shadows the strip holds at once.
pub const FIRE_SLOT_COUNT: usize = (ATLAS_TEXELS / FIRE_SLOT_TEXELS) as usize;

/// The atlas's height in texels: the chunk slots and the strip of fire slots under them.
pub const ATLAS_HEIGHT: u32 = ATLAS_TEXELS + FIRE_SLOT_TEXELS;

/// Which chunk is in which slot, and which slot to take when they are all busy.
pub struct SlotMap {
    /// What each slot holds: the chunk, and the tick it was last wanted at.
    held: Vec<Option<(ChunkCoord, u64)>>,
    /// Counts uses, not frames: the order slots were last wanted in is all that is needed.
    clock: u64,
}

impl Default for SlotMap {
    fn default() -> Self {
        Self::new()
    }
}

impl SlotMap {
    pub fn new() -> Self {
        Self {
            held: vec![None; SLOT_COUNT],
            clock: 0,
        }
    }

    /// The slot `coord` is in, without counting it as a use.
    pub fn slot_of(&self, coord: ChunkCoord) -> Option<usize> {
        self.held
            .iter()
            .position(|held| matches!(held, Some((held, _)) if *held == coord))
    }

    /// The slot `coord` is in, counting the ask as the most recent use of it.
    pub fn touch(&mut self, coord: ChunkCoord) -> Option<usize> {
        let slot = self.slot_of(coord)?;
        self.clock += 1;
        self.held[slot] = Some((coord, self.clock));
        Some(slot)
    }

    /// Gives `coord` a slot: the one it already has, else a free one, else the one whose chunk was
    /// wanted longest ago.
    pub fn claim(&mut self, coord: ChunkCoord) -> (usize, Option<ChunkCoord>) {
        self.clock += 1;
        if let Some(slot) = self.slot_of(coord) {
            self.held[slot] = Some((coord, self.clock));
            return (slot, None);
        }
        if let Some(slot) = self.held.iter().position(Option::is_none) {
            self.held[slot] = Some((coord, self.clock));
            return (slot, None);
        }
        let slot = self
            .held
            .iter()
            .enumerate()
            .min_by_key(|(_, held)| held.map_or(0, |(_, used)| used))
            .map_or(0, |(slot, _)| slot);
        let turned_out = self.held[slot].map(|(chunk, _)| chunk);
        self.held[slot] = Some((coord, self.clock));
        (slot, turned_out)
    }

    /// Frees whatever slot `coord` holds, because the stream has dropped it.
    pub fn release(&mut self, coord: ChunkCoord) {
        if let Some(slot) = self.slot_of(coord) {
            self.held[slot] = None;
        }
    }
}

/// Where a slot starts in the atlas, in texels.
pub fn slot_origin(slot: usize) -> (u32, u32) {
    let slot = slot as u32 % (SLOTS_ACROSS * SLOTS_ACROSS);
    (
        slot % SLOTS_ACROSS * SLOT_TEXELS,
        slot / SLOTS_ACROSS * SLOT_TEXELS,
    )
}

/// The texel square of column `(x, y)` inside the slot its own chunk holds.
pub fn square_in_slot(coord: ChunkCoord, x: i32, y: i32) -> Option<(u32, u32)> {
    let min_x = coord.cx * CHUNK_SIZE;
    let min_y = coord.cy * CHUNK_SIZE;
    MapArea::around(min_x, min_y, min_x + CHUNK_SIZE - 1, min_y + CHUNK_SIZE - 1).square_of(
        x,
        y,
        SHADOW_MAP_PIXELS_PER_TILE,
    )
}

/// The texture coordinate of a point of a chunk's map, in `[0, 1]` across the whole atlas.
pub fn atlas_uv(slot: usize, texel: (f64, f64)) -> (f32, f32) {
    let (origin_x, origin_y) = slot_origin(slot);
    (
        ((f64::from(origin_x) + texel.0) / f64::from(ATLAS_TEXELS)) as f32,
        ((f64::from(origin_y) + texel.1) / f64::from(ATLAS_HEIGHT)) as f32,
    )
}

/// The texture coordinate of a point of fire slot `slot`, in `[0, 1]` across the whole atlas.
pub fn fire_uv(slot: usize, texel: (f64, f64)) -> (f32, f32) {
    let origin = (slot % FIRE_SLOT_COUNT) as f64 * f64::from(FIRE_SLOT_TEXELS);
    (
        ((origin + texel.0) / f64::from(ATLAS_TEXELS)) as f32,
        ((f64::from(ATLAS_TEXELS) + texel.1) / f64::from(ATLAS_HEIGHT)) as f32,
    )
}

/// One texture holding the shadow maps of the chunks on screen.
pub struct ShadowAtlas {
    texture: Texture2D,
    slots: SlotMap,
}

impl ShadowAtlas {
    /// An empty atlas.
    pub fn new() -> Self {
        let texture = unsafe {
            let gl = get_internal_gl();
            let id = gl.quad_context.new_texture(
                miniquad::TextureAccess::Static,
                miniquad::TextureSource::Empty,
                miniquad::TextureParams {
                    kind: miniquad::TextureKind::Texture2D,
                    format: miniquad::TextureFormat::Alpha,
                    wrap: miniquad::TextureWrap::Clamp,
                    min_filter: FilterMode::Linear,
                    mag_filter: FilterMode::Linear,
                    mipmap_filter: miniquad::MipmapFilterMode::None,
                    width: ATLAS_TEXELS,
                    height: ATLAS_HEIGHT,
                    allocate_mipmaps: false,
                    sample_count: 1,
                },
            );
            Texture2D::from_miniquad_texture(id)
        };
        Self {
            texture,
            slots: SlotMap::new(),
        }
    }

    /// The texture, to hand the scene's material.
    pub fn texture(&self) -> &Texture2D {
        &self.texture
    }

    /// Puts `rows` rows of `map`, from row `from`, in `coord`'s slot and returns the chunk turned
    /// out of that slot, if any. A slot is 1.5 MB, so the map goes up in bands, one per piece of
    /// work: a phone stalls a whole frame on a single upload that size.
    pub fn put_rows(
        &mut self,
        coord: ChunkCoord,
        map: &ShadowMap,
        from: u32,
        rows: u32,
    ) -> Option<ChunkCoord> {
        if map.width != SLOT_TEXELS || map.height != SLOT_TEXELS {
            return None;
        }
        self.put_alpha_rows(coord, &map.alpha, from, rows)
    }

    /// [`put_rows`](Self::put_rows) for a slot's worth of alpha held apart from a [`ShadowMap`].
    pub fn put_alpha_rows(
        &mut self,
        coord: ChunkCoord,
        alpha: &[u8],
        from: u32,
        rows: u32,
    ) -> Option<ChunkCoord> {
        if from >= SLOT_TEXELS {
            return None;
        }
        let (slot, turned_out) = self.slots.claim(coord);
        let (x, y) = slot_origin(slot);
        let rows = rows.min(SLOT_TEXELS - from);
        let start = (from * SLOT_TEXELS) as usize;
        let end = start + (rows * SLOT_TEXELS) as usize;
        let Some(band) = alpha.get(start..end) else {
            return turned_out;
        };
        unsafe {
            let gl = get_internal_gl();
            gl.quad_context.texture_update_part(
                self.texture.raw_miniquad_id(),
                x as i32,
                (y + from) as i32,
                SLOT_TEXELS as i32,
                rows as i32,
                band,
            );
        }
        turned_out
    }

    /// Copies a patch over part of `coord`'s map in its slot, and says whether the slot was there
    /// to take it.
    pub fn put_part(&mut self, coord: ChunkCoord, copy: &iso::lighting::PatchCopy) -> bool {
        let Some(slot) = self.slots.slot_of(coord) else {
            return false;
        };
        if copy.x + copy.width > SLOT_TEXELS
            || copy.y + copy.height > SLOT_TEXELS
            || copy.alpha.len() != (copy.width * copy.height) as usize
        {
            return false;
        }
        let (x, y) = slot_origin(slot);
        unsafe {
            let gl = get_internal_gl();
            gl.quad_context.texture_update_part(
                self.texture.raw_miniquad_id(),
                (x + copy.x) as i32,
                (y + copy.y) as i32,
                copy.width as i32,
                copy.height as i32,
                &copy.alpha,
            );
        }
        true
    }

    /// Writes a `width` by `height` shadow into fire slot `slot`, at its corner; a shadow that does
    /// not fit the slot is left out.
    pub fn put_fire(&mut self, slot: usize, width: u32, height: u32, alpha: &[u8]) -> bool {
        if slot >= FIRE_SLOT_COUNT
            || width > FIRE_SLOT_TEXELS
            || height > FIRE_SLOT_TEXELS
            || alpha.len() != (width * height) as usize
        {
            return false;
        }
        unsafe {
            let gl = get_internal_gl();
            gl.quad_context.texture_update_part(
                self.texture.raw_miniquad_id(),
                (slot as u32 * FIRE_SLOT_TEXELS) as i32,
                ATLAS_TEXELS as i32,
                width as i32,
                height as i32,
                alpha,
            );
        }
        true
    }

    /// Frees `coord`'s slot.
    pub fn release(&mut self, coord: ChunkCoord) {
        self.slots.release(coord);
    }

    /// Whether `coord`'s map is in the atlas, counting the ask as a use.
    pub fn touch(&mut self, coord: ChunkCoord) -> Option<usize> {
        self.slots.touch(coord)
    }

    /// Which slot `coord`'s map is in, for the texture coordinates of its columns.
    pub fn slot_of(&self, coord: ChunkCoord) -> Option<usize> {
        self.slots.slot_of(coord)
    }

    /// Whether `coord`'s map is in the atlas.
    pub fn holds(&self, coord: ChunkCoord) -> bool {
        self.slots.slot_of(coord).is_some()
    }
}

#[cfg(test)]
#[path = "shadow_view_atlas.test.rs"]
mod tests;
