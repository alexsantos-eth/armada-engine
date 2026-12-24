use iso::assets::{
    AssetEntry, AssetManifest, InkBox, SpriteBand, SpriteFrame, SpriteLayout, artwork_key,
    ink_layout,
};
use iso::lighting::ShadeGrid;
use iso::player::VoxelFaces;
use iso::projection::ScreenPoint;
use iso::scene_order::{CoverMask, DrawKey, LengthAxis, compare_draw_keys, get_draw_depth};
use macroquad::prelude::*;
use std::collections::HashMap;
use std::rc::Rc;

use crate::rendering::depth_of_field::{DepthFrame, DepthStamp};
use crate::rendering::glow_material::{GlowMaterial, span_of};
use crate::rendering::scene_material::{Veil, vertex};
use crate::terrain::terrain_round::{
    ANCHOR, RADIUS, TEMPLATE_WIDTH, WallColumn, mesh_of, outline, wall_columns,
};

/// The shared atlas, which is the texture of everything that is not a sheet of player poses.
pub const ATLAS_TEXTURE: usize = 0;

/// The asset that is nothing but opaque white, for drawing flat colour out of the shared atlas.
pub const WHITE_PATCH: &str = "/assets/shadow/white.png";

/// The rasterized atlas plus the lookup from an asset to its frame, by [`artwork_key`].
pub struct SpriteAtlas {
    /// Every texture the manifest names, the shared atlas first.
    textures: Vec<Texture2D>,
    /// Which of those textures carry their normal map on the right half.
    sheet_normals: Vec<bool>,
    by_artwork: HashMap<String, SpriteAsset>,
    sheets: HashMap<String, SheetAsset>,
    /// The middle of [`WHITE_PATCH`] in the shared atlas, in texture coordinates.
    white: Option<(f32, f32)>,
    /// Where each sprite of the shared atlas is solid, by [`artwork_key`].
    masks: HashMap<String, CoverMask>,
    /// The same masks by the frame they were measured from, for a draw that only knows its frame.
    frame_masks: HashMap<(u32, u32, u32, u32), CoverMask>,
    /// The one mesh every draw is built in: Macroquad copies its vertices into the batch.
    scratch: Mesh,
    /// The depth the draw in hand writes, while the depth pass is drawing.
    stamp: Option<DepthStamp>,
    /// What light at night is drawn with so it hides behind the scene, once the game loads it.
    glow_material: Option<GlowMaterial>,
    /// Whether the glow material is aimed at this frame's depth map.
    glow_aimed: bool,
    /// Whether the glow material is the one drawing right now.
    glow_bound: bool,
    /// The depth frame of the frame being drawn, for the glow's own depth.
    glow_frame: Option<DepthFrame>,
    /// The depth span of the glow in hand, for the material to compare with the depth map.
    glow_span: Option<Vec3>,
}

/// What the manifest knows about one sprite: the pixels, and where they belong.
#[derive(Clone, Copy)]
pub struct SpriteAsset {
    pub frame: SpriteFrame,
    /// The artwork's place in the world, for everything the pipeline could measure.
    pub ink: Option<InkBox>,
    /// Which of the atlas's textures the frame is cut from.
    pub texture: usize,
}

/// A sheet of player poses: one texture, one row per facing and one column per pose.
#[derive(Clone)]
pub struct SheetAsset {
    pub ink: InkBox,
    pub texture: usize,
    columns: usize,
    rows: usize,
    frames: Vec<SpriteFrame>,
    poses: Vec<String>,
}

impl SheetAsset {
    /// The frame of pose `pose` in `facing`'s row, with both wrapped into the grid: an animation.
    pub fn frame(&self, facing: usize, pose: usize) -> SpriteFrame {
        let (facing, pose) = (facing % self.rows, pose % self.columns);
        self.frames[facing * self.columns + pose]
    }

    /// How many poses a row holds.
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// The names the artwork gives its columns, where it names them (a jump's phases); empty for a numbered cycle.
    pub fn poses(&self) -> &[String] {
        &self.poses
    }
}

impl SpriteAtlas {
    /// Builds the lookup over the textures the manifest names: the shared atlas, and then the sheet textures.
    pub fn new(
        atlas: Texture2D,
        extra: Vec<(String, Texture2D)>,
        manifest: &AssetManifest,
    ) -> Self {
        debug_assert_eq!(ATLAS_TEXTURE, 0, "the shared atlas is the first texture");
        let white_texture = atlas.clone();
        let mut this = Self {
            textures: vec![atlas],
            sheet_normals: vec![false],
            by_artwork: HashMap::new(),
            sheets: HashMap::new(),
            white: None,
            masks: HashMap::new(),
            frame_masks: HashMap::new(),
            stamp: None,
            glow_material: None,
            glow_aimed: false,
            glow_bound: false,
            glow_frame: None,
            glow_span: None,
            scratch: Mesh {
                vertices: Vec::new(),
                indices: Vec::new(),
                texture: None,
            },
        };
        for entry in manifest
            .entries
            .iter()
            .filter(|entry| entry.texture.is_none())
        {
            this.register(entry, ATLAS_TEXTURE);
        }
        this.white = this
            .by_artwork
            .get(artwork_key(WHITE_PATCH))
            .filter(|asset| asset.texture == ATLAS_TEXTURE)
            .map(|asset| {
                (
                    (asset.frame.x as f32 + asset.frame.width as f32 / 2.0) / white_texture.width(),
                    (asset.frame.y as f32 + asset.frame.height as f32 / 2.0)
                        / white_texture.height(),
                )
            });
        this.add_sheets(extra, manifest);
        this
    }

    /// Brings sheet textures that were left out of [`Self::new`], each under the path the manifest gave it.
    pub fn add_sheets(&mut self, extra: Vec<(String, Texture2D)>, manifest: &AssetManifest) {
        let mut added = Vec::new();
        for (path, texture) in extra {
            let index = self.textures.len();
            self.textures.push(texture);
            self.sheet_normals.push(false);
            added.push((path, index));
        }
        for entry in &manifest.entries {
            let Some(path) = &entry.texture else {
                continue;
            };
            let Some(&(_, index)) = added.iter().find(|(added, _)| added == path) else {
                continue;
            };
            if let Some(size) = entry.texture_size {
                self.sheet_normals[index] = self.textures[index].width() >= 2.0 * size.width as f32;
            }
            self.register(entry, index);
        }
    }

    /// Records the sheet and the sprite `entry` describes as cut from texture `texture`.
    fn register(&mut self, entry: &AssetEntry, texture: usize) {
        if let (Some(sheet), Some(frames)) = (&entry.sheet, &entry.frames)
            && let Some(ink) = entry.ink
        {
            self.sheets.insert(
                artwork_key(&entry.source).to_owned(),
                SheetAsset {
                    ink,
                    texture,
                    columns: sheet.columns as usize,
                    rows: sheet.rows as usize,
                    frames: frames.clone(),
                    poses: sheet.poses.clone(),
                },
            );
        }
        if let Some(frame) = entry.primary_frame() {
            self.by_artwork.insert(
                artwork_key(&entry.source).to_owned(),
                SpriteAsset {
                    frame,
                    ink: entry.ink,
                    texture,
                },
            );
        }
    }

    /// Measures where every sprite of the shared atlas is solid, out of the atlas's own pixels.
    pub fn measure_cover(&mut self, width: u32, height: u32, rgba: &[u8]) {
        self.masks = cover_masks(
            self.by_artwork
                .iter()
                .filter(|(_, asset)| asset.texture == ATLAS_TEXTURE && asset.ink.is_some())
                .map(|(key, asset)| (key.as_str(), asset.frame)),
            width,
            height,
            rgba,
        );
        self.frame_masks = self
            .by_artwork
            .iter()
            .filter(|(_, asset)| asset.texture == ATLAS_TEXTURE && asset.ink.is_some())
            .filter_map(|(key, asset)| {
                let frame = asset.frame;
                let mask = self.masks.get(key.as_str())?;
                Some(((frame.x, frame.y, frame.width, frame.height), mask.clone()))
            })
            .collect();
    }

    /// Where the artwork drawn from `frame` is solid, if it was measured.
    pub fn cover_of_frame(&self, frame: SpriteFrame) -> Option<&CoverMask> {
        self.frame_masks
            .get(&(frame.x, frame.y, frame.width, frame.height))
    }

    /// Where the artwork of `source` is solid, if it was measured.
    pub fn cover_mask(&self, source: &str) -> Option<&CoverMask> {
        self.masks.get(artwork_key(source))
    }

    /// Whether the atlas carries [`WHITE_PATCH`].
    pub fn has_white_patch(&self) -> bool {
        self.white.is_some()
    }

    pub fn asset(&self, source: &str) -> Option<SpriteAsset> {
        self.by_artwork.get(artwork_key(source)).copied()
    }

    /// The sheet of poses at `source`, for the player's animations.
    pub fn sheet(&self, source: &str) -> Option<&SheetAsset> {
        self.sheets.get(artwork_key(source))
    }

    /// The frame for something standing on `ground` and the rectangle to draw it.
    pub fn standing(
        &self,
        source: &str,
        ground: ScreenPoint,
        tile_width: f64,
    ) -> Option<(SpriteFrame, SpriteLayout)> {
        let asset = self.by_artwork.get(artwork_key(source))?;
        Some((asset.frame, ink_layout(ground, asset.ink?, tile_width)))
    }

    /// The texture a draw names, or the shared atlas if it names one that is not loaded.
    fn texture(&self, index: usize) -> &Texture2D {
        self.textures.get(index).unwrap_or(&self.textures[0])
    }

    /// Clears the scratch mesh and points it at `texture`: a draw fills it and hands it to Macroquad.
    fn begin_mesh(&mut self, texture: Option<Texture2D>) -> &mut Mesh {
        let mesh = &mut self.scratch;
        mesh.vertices.clear();
        mesh.indices.clear();
        mesh.texture = texture;
        mesh
    }

    /// Draws one frame of `texture` into the rectangle `layout` describes, multiplied by `tint`.
    pub fn draw(&self, texture: usize, frame: SpriteFrame, layout: SpriteLayout, tint: Color) {
        let source = self.source(frame);
        if texture != ATLAS_TEXTURE {
            let sheet = self.texture(texture).clone();
            let (width, height) = (sheet.width(), sheet.height());
            let mut vertices = Vec::with_capacity(4);
            for &(along, down) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].iter() {
                let mut corner = vertex(
                    (
                        layout.x as f32 + along * layout.width as f32,
                        layout.y as f32 + down * layout.height as f32,
                    ),
                    (
                        (source.x + along * source.w) / width,
                        (source.y + down * source.h) / height,
                    ),
                    tint,
                    (0.0, 0.0),
                    crate::rendering::scene_material::SPRITE,
                );
                corner.normal.x = self.map_flag(texture);
                vertices.push(corner);
            }
            draw_mesh(&Mesh {
                vertices,
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: Some(sheet),
            });
            return;
        }
        draw_texture_ex(
            self.texture(texture),
            layout.x as f32,
            layout.y as f32,
            tint,
            DrawTextureParams {
                source: Some(source),
                dest_size: Some(vec2(layout.width as f32, layout.height as f32)),
                ..Default::default()
            },
        );
    }

    /// Draws one frame of the shared atlas as a block of terrain: the same quad as [`Self::draw`].
    pub fn draw_terrain(&mut self, frame: SpriteFrame, layout: SpriteLayout, tint: Color) {
        let source = self.source(frame);
        let texture = self.texture(ATLAS_TEXTURE).clone();
        let (width, height) = (texture.width(), texture.height());
        let mesh = self.begin_mesh(Some(texture));
        for &(along, down) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].iter() {
            let mut corner = vertex(
                (
                    layout.x as f32 + along * layout.width as f32,
                    layout.y as f32 + down * layout.height as f32,
                ),
                (
                    (source.x + along * source.w) / width,
                    (source.y + down * source.h) / height,
                ),
                tint,
                (0.0, 0.0),
                crate::rendering::scene_material::SPRITE,
            );
            corner.normal.x = crate::rendering::scene_material::TERRAIN;
            mesh.vertices.push(corner);
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        self.submit();
    }

    /// Draws a block of terrain with some corners rounded: its top cut to the curve and its walls bent round it.
    pub fn draw_rounded(
        &mut self,
        frame: SpriteFrame,
        layout: SpriteLayout,
        tint: Color,
        round: &Rounded,
        terrain: bool,
    ) {
        let source = self.source(frame);
        let texture = self.texture(ATLAS_TEXTURE).clone();
        let (width, height) = (texture.width(), texture.height());
        let shape = mesh_of(round.corners);
        let scale = round.tile_width / TEMPLATE_WIDTH;
        let on_screen = |at: (f32, f32)| {
            (
                round.anchor.0 + (at.0 - ANCHOR.0) * scale,
                round.anchor.1 + (at.1 - ANCHOR.1) * scale,
            )
        };
        let mesh = self.begin_mesh(Some(texture));
        for point in &shape.vertices {
            let at = on_screen(point.at);
            let from = on_screen(point.from);
            let u = (source.x + ((from.0 - layout.x as f32) / layout.width as f32) * source.w)
                .clamp(source.x, source.x + source.w);
            let v = (source.y + ((from.1 - layout.y as f32) / layout.height as f32) * source.h)
                .clamp(source.y, source.y + source.h);
            let mut corner = vertex(
                at,
                (u / width, v / height),
                tint,
                (0.0, 0.0),
                crate::rendering::scene_material::SPRITE,
            );
            if terrain {
                corner.normal.x = crate::rendering::scene_material::TERRAIN;
                corner.normal.y = point.spin;
            }
            mesh.vertices.push(corner);
        }
        mesh.indices.extend_from_slice(&shape.indices);
        self.submit();
    }

    /// Draws one frame of `texture` into the rectangle `layout` describes, multiplied by `tint`.
    pub fn draw_veiled(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        tint: Color,
        veil: Veil,
    ) {
        let source = self.source(frame);
        let texture = self.texture(texture).clone();
        let (width, height) = (texture.width(), texture.height());
        let mesh = self.begin_mesh(Some(texture));
        for &(along, down) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].iter() {
            mesh.vertices.push(veil.over(vertex(
                (
                    layout.x as f32 + along * layout.width as f32,
                    layout.y as f32 + down * layout.height as f32,
                ),
                (
                    (source.x + along * source.w) / width,
                    (source.y + down * source.h) / height,
                ),
                tint,
                (0.0, 0.0),
                crate::rendering::scene_material::SPRITE,
            )));
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        self.submit();
    }

    /// Draws the part of a frame that falls inside `band`, which is a piece of the same artwork.
    pub fn draw_band(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        band: &SpriteBand,
        shade: Option<&ShadeLattice>,
        tint: Color,
        veil: Veil,
    ) {
        let source = self.source(frame);
        let texture = self.texture(texture).clone();
        let (width, height) = (texture.width(), texture.height());
        let mut pieces: Vec<Vec<Corner>> = Vec::new();
        let whole: Vec<Corner> = band
            .corners()
            .iter()
            .copied()
            .zip(band.uvs().iter().copied())
            .collect();
        match shade {
            None => pieces.push(whole),
            Some(shade) => pieces.extend(lattice_pieces(&whole, shade.columns, shade.rows)),
        }
        let mesh = self.begin_mesh(Some(texture));
        for piece in &pieces {
            let first = mesh.vertices.len() as u16;
            for &((x, y), (along, down)) in piece {
                let (along, down) = (along as f32, down as f32);
                let colour = match shade {
                    None => tint,
                    Some(shade) => {
                        let light = shade.light_in(along, down);
                        Color::new(light, light, light, 1.0)
                    }
                };
                mesh.vertices.push(veil.over(vertex(
                    (x as f32, y as f32),
                    (
                        (source.x + along * source.w) / width,
                        (source.y + down * source.h) / height,
                    ),
                    colour,
                    (0.0, 0.0),
                    crate::rendering::scene_material::SPRITE,
                )));
            }
            for i in 1..piece.len() as u16 - 1 {
                mesh.indices
                    .extend_from_slice(&[first, first + i, first + i + 1]);
            }
        }
        self.submit();
    }

    /// Draws one frame as a lattice of quads, each corner darkened by the shadows falling on it.
    pub fn draw_quad(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        corners: &[(f64, f64); 4],
        shade: Option<&ShadeLattice>,
    ) {
        let source = self.source(frame);
        let texture = self.texture(texture).clone();
        let (width, height) = (texture.width(), texture.height());
        let (columns, rows) = shade.map_or((1, 1), |shade| (shade.columns, shade.rows));
        let mesh = self.begin_mesh(Some(texture));
        for row in 0..=rows {
            let down = f64::from(row) / f64::from(rows);
            for column in 0..=columns {
                let along = f64::from(column) / f64::from(columns);
                let top = (
                    corners[0].0 + (corners[1].0 - corners[0].0) * along,
                    corners[0].1 + (corners[1].1 - corners[0].1) * along,
                );
                let bottom = (
                    corners[3].0 + (corners[2].0 - corners[3].0) * along,
                    corners[3].1 + (corners[2].1 - corners[3].1) * along,
                );
                let light = shade.map_or(1.0, |shade| shade.light_at(column, row));
                mesh.vertices.push(vertex(
                    (
                        (top.0 + (bottom.0 - top.0) * down) as f32,
                        (top.1 + (bottom.1 - top.1) * down) as f32,
                    ),
                    (
                        (source.x + along as f32 * source.w) / width,
                        (source.y + down as f32 * source.h) / height,
                    ),
                    Color::new(light, light, light, 1.0),
                    (0.0, 0.0),
                    crate::rendering::scene_material::SPRITE,
                ));
            }
        }
        for row in 0..rows {
            for column in 0..columns {
                let corner = (row * (columns + 1) + column) as u16;
                let next = corner + columns as u16 + 1;
                mesh.indices.extend_from_slice(&[
                    corner,
                    corner + 1,
                    next + 1,
                    corner,
                    next + 1,
                    next,
                ]);
            }
        }
        self.submit();
    }

    pub fn draw_shaded(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        (shade, tint): (&ShadeLattice, Color),
        veil: Veil,
    ) {
        let source = self.source(frame);
        let texture = self.texture(texture).clone();
        let (width, height) = (texture.width(), texture.height());
        let (columns, rows) = (shade.columns, shade.rows);
        let mesh = self.begin_mesh(Some(texture));
        for row in 0..=rows {
            let down = f32::from(row as u16) / rows as f32;
            for column in 0..=columns {
                let along = f32::from(column as u16) / columns as f32;
                let light = shade.light_at(column, row);
                mesh.vertices.push(veil.over(vertex(
                    (
                        layout.x as f32 + along * layout.width as f32,
                        layout.y as f32 + down * layout.height as f32,
                    ),
                    (
                        (source.x + along * source.w) / width,
                        (source.y + down * source.h) / height,
                    ),
                    Color::new(light * tint.r, light * tint.g, light * tint.b, 1.0),
                    (0.0, 0.0),
                    crate::rendering::scene_material::SPRITE,
                )));
            }
        }
        for row in 0..rows {
            for column in 0..columns {
                let corner = (row * (columns + 1) + column) as u16;
                let next = corner + columns as u16 + 1;
                mesh.indices.extend_from_slice(&[
                    corner,
                    corner + 1,
                    next + 1,
                    corner,
                    next + 1,
                    next,
                ]);
            }
        }
        self.submit();
    }

    /// Draws a shadow over the flat quad `corners`: a lattice of black, bent round the wall's rounded `ends`.
    pub fn draw_face_shadow(
        &mut self,
        corners: &[(f64, f64); 4],
        shade: &ShadeLattice,
        opacity: f32,
        ends: (bool, bool),
    ) {
        let rows = shade.rows;
        let (u, v) = self.white.unwrap_or((0.0, 0.0));
        let texture = self.white.map(|_| self.textures[ATLAS_TEXTURE].clone());
        let mut columns = wall_columns(ends.0, ends.1);
        if ends.0 || ends.1 {
            let (low, high) = (
                columns.iter().map(|c| c.read).fold(f32::MAX, f32::min),
                columns.iter().map(|c| c.read).fold(f32::MIN, f32::max),
            );
            for step in 1..shade.columns {
                let read = step as f32 / shade.columns as f32;
                if read > RADIUS && read < 1.0 - RADIUS && read > low && read < high {
                    columns.push(WallColumn {
                        read,
                        along: read,
                        inset: 0.0,
                        turn: 0.0,
                    });
                }
            }
            columns.sort_by(|a, b| a.read.total_cmp(&b.read));
        } else {
            columns = (0..=shade.columns)
                .map(|c| {
                    let read = c as f32 / shade.columns as f32;
                    WallColumn {
                        read,
                        along: read,
                        inset: 0.0,
                        turn: 0.0,
                    }
                })
                .collect();
        }
        let origin = (corners[0].0 as f32, corners[0].1 as f32);
        let along = (
            (corners[1].0 - corners[0].0) as f32,
            (corners[1].1 - corners[0].1) as f32,
        );
        let down = (
            (corners[3].0 - corners[0].0) as f32,
            (corners[3].1 - corners[0].1) as f32,
        );
        let mesh = self.begin_mesh(texture);
        for row in 0..=rows {
            let drop = row as f32 / rows as f32;
            for column in &columns {
                let light = shade.light_in(column.read, drop);
                let push = column.along - column.read;
                mesh.vertices.push(vertex(
                    (
                        origin.0 + along.0 * (column.read + push) - along.0 * column.inset
                            + down.0 * drop
                            + 0.0,
                        origin.1
                            + along.1 * (column.read + push)
                            + along.1 * column.inset
                            + down.1 * drop,
                    ),
                    (u, v),
                    Color::new(0.0, 0.0, 0.0, (1.0 - light) * opacity),
                    (0.0, 0.0),
                    crate::rendering::scene_material::SPRITE,
                ));
            }
        }
        let count = columns.len();
        for row in 0..rows as usize {
            for column in 0..count - 1 {
                let corner = (row * count + column) as u16;
                let next = corner + count as u16;
                mesh.indices.extend_from_slice(&[
                    corner,
                    corner + 1,
                    next + 1,
                    corner,
                    next + 1,
                    next,
                ]);
            }
        }
        self.submit();
    }

    /// Gives the atlas the material light is drawn with to hide behind the scene.
    pub fn set_glow_material(&mut self, material: Option<GlowMaterial>) {
        self.glow_material = material;
    }

    /// Whether there is a glow material to draw light with.
    pub fn has_glow_material(&self) -> bool {
        self.glow_material.is_some()
    }

    /// Aims the glow material at this frame's `depth_map`.
    pub fn aim_glow(&mut self, depth_map: &Texture2D, frame: &DepthFrame) -> bool {
        self.glow_aimed = self.glow_material.is_some();
        self.glow_frame = Some(*frame);
        if let Some(material) = &self.glow_material {
            material.aim(depth_map, frame);
        }
        self.glow_aimed
    }

    /// Goes back to drawing light plain, over everything.
    pub fn release_glow(&mut self) {
        self.glow_aimed = false;
        self.glow_frame = None;
        self.glow_span = None;
    }

    /// Draws the glow `draw` is, hidden pixel by pixel behind what the depth map says is.
    fn draw_glow_of(&mut self, draw: &SpriteDraw, quads: &[GlowQuad], colour: Color) {
        if !self.glow_aimed || self.glow_frame.is_none() {
            self.glow_span = None;
            self.draw_glow(quads, colour);
            return;
        }
        let frame = self.glow_frame.expect("checked above");
        let flat = matches!(draw.focus, Focus::Surface { .. });
        self.glow_span = Some(span_of(frame.stamp(draw.key, draw.focus), flat));
        self.draw_glow(quads, colour);
        self.glow_span = None;
    }

    /// Binds the glow material while a run of glow draws goes by and hands drawing back.
    fn glow_run(&mut self, glowing: bool) {
        let wanted = glowing && self.glow_aimed;
        if wanted == self.glow_bound {
            return;
        }
        self.glow_bound = wanted;
        if let Some(material) = &self.glow_material {
            if wanted {
                material.bind();
            } else {
                material.release();
            }
        }
    }

    /// Draws light of `colour` over `quads`, each a flat quad whose corners carry their own alpha.
    pub fn draw_glow(&mut self, quads: &[GlowQuad], colour: Color) {
        if quads.is_empty() {
            return;
        }
        let (u, v) = self.white.unwrap_or((0.0, 0.0));
        let texture = self.white.map(|_| self.textures[ATLAS_TEXTURE].clone());
        self.begin_mesh(texture);
        let span = self.glow_span;
        let mesh = &mut self.scratch;
        for quad in quads {
            let first = mesh.vertices.len() as u16;
            for (&(x, y), &alpha) in quad.corners.iter().zip(&quad.alphas) {
                let mut corner = vertex(
                    (x as f32, y as f32),
                    (u, v),
                    Color::new(colour.r, colour.g, colour.b, colour.a * alpha),
                    (0.0, 0.0),
                    crate::rendering::scene_material::SPRITE,
                );
                if let Some(span) = span {
                    corner.normal = vec4(span.x, span.y, span.z, 0.0);
                }
                mesh.vertices.push(corner);
            }
            mesh.indices.extend_from_slice(&[
                first,
                first + 1,
                first + 2,
                first,
                first + 2,
                first + 3,
            ]);
        }
        self.submit();
    }

    /// Draws one particle: a clay blob (or little cloud) that fills the voxel `faces` outline, as one mesh.
    pub fn draw_voxel(
        &mut self,
        faces: &VoxelFaces,
        colours: &[Color; 3],
        lit: Option<f32>,
        cloud: Option<u32>,
    ) {
        use crate::assets::blob::{blob, cloud_of, shaded};
        use crate::rendering::scene_material::{blob_flag, blob_weights};
        let (u, v) = self.white.unwrap_or((0.0, 0.0));
        let texture = self.white.map(|_| self.textures[ATLAS_TEXTURE].clone());
        let shape = match cloud {
            Some(seed) => cloud_of(faces, seed),
            None => blob(faces),
        };
        let mesh = self.begin_mesh(texture);
        for corner in &shape.corners {
            let mut colour = if lit.is_some() && cloud.is_none() {
                colours[0]
            } else {
                shaded(corner, colours)
            };
            colour.a *= corner.solid;
            let mut at = vertex(
                corner.at,
                (u, v),
                colour,
                (0.0, 0.0),
                crate::rendering::scene_material::SPRITE,
            );
            if let Some(strength) = lit {
                let (left, right) = blob_weights(corner.weights[1], corner.weights[2]);
                at.normal.x = blob_flag(strength);
                at.normal.y = left;
                at.normal.z = right;
            }
            mesh.vertices.push(at);
        }
        mesh.indices.extend_from_slice(&shape.indices);
        self.submit();
    }

    /// Draws the shadow baked on a column's top face: the cell's outline, rounded at `round`'s corners, shaded by the shadow atlas.
    pub fn draw_ground_shadow(
        &mut self,
        corners: &[(f64, f64); 4],
        map_uv: &[(f32, f32); 4],
        opacity: f32,
        round: u8,
    ) {
        let white = self.white.unwrap_or((0.0, 0.0));
        let colour = Color::new(0.0, 0.0, 0.0, opacity);
        let texture = self.textures[ATLAS_TEXTURE].clone();
        let mesh = self.begin_mesh(Some(texture));
        let outline = if round == 0 {
            vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        } else {
            outline(round)
        };
        let blend = |fx: f32, fy: f32| {
            let weights = [
                (1.0 - fx) * (1.0 - fy),
                fx * (1.0 - fy),
                fx * fy,
                (1.0 - fx) * fy,
            ];
            let x: f32 = (0..4).map(|i| weights[i] * corners[i].0 as f32).sum();
            let y: f32 = (0..4).map(|i| weights[i] * corners[i].1 as f32).sum();
            let u: f32 = (0..4).map(|i| weights[i] * map_uv[i].0).sum();
            let v: f32 = (0..4).map(|i| weights[i] * map_uv[i].1).sum();
            ((x, y), (u, v))
        };
        let centre = blend(0.5, 0.5);
        mesh.vertices.push(vertex(
            centre.0,
            white,
            colour,
            centre.1,
            crate::rendering::scene_material::SHADOW,
        ));
        for &(fx, fy) in &outline {
            let (at, uv) = blend(fx, fy);
            mesh.vertices.push(vertex(
                at,
                white,
                colour,
                uv,
                crate::rendering::scene_material::SHADOW,
            ));
        }
        let count = outline.len() as u16;
        for index in 0..count {
            mesh.indices
                .extend_from_slice(&[0, 1 + index, 1 + (index + 1) % count]);
        }
        self.submit();
    }

    /// Draws the top of a cell of water: the quad `corners`, each corner carrying its world position.
    pub fn draw_water(
        &mut self,
        corners: &[(f64, f64); 4],
        world: &[(f32, f32); 4],
        shore: &[f32; 4],
    ) {
        self.draw_water_as(
            crate::rendering::scene_material::WATER,
            corners,
            world,
            shore,
        );
    }

    /// Draws the foam of the shore over a cell of water: what `draw_water` paints, but only the foam.
    pub fn draw_foam(
        &mut self,
        corners: &[(f64, f64); 4],
        world: &[(f32, f32); 4],
        shore: &[f32; 4],
    ) {
        self.draw_water_as(
            crate::rendering::scene_material::FOAM,
            corners,
            world,
            shore,
        );
    }

    /// Draws the foam of a wave climbing the face of the bank.
    pub fn draw_wall_foam(&mut self, corners: &[(f64, f64); 4], along: &[(f32, f32); 4]) {
        self.draw_water_as(
            crate::rendering::scene_material::WALL_FOAM,
            corners,
            along,
            &[0.0; 4],
        );
    }

    fn draw_water_as(
        &mut self,
        kind: f32,
        corners: &[(f64, f64); 4],
        world: &[(f32, f32); 4],
        shore: &[f32; 4],
    ) {
        let texture = self.textures[ATLAS_TEXTURE].clone();
        let solid = self.white.filter(|_| self.stamp.is_some());
        let mesh = self.begin_mesh(Some(texture));
        for corner in 0..4 {
            let mut point = vertex(
                (corners[corner].0 as f32, corners[corner].1 as f32),
                solid.unwrap_or(world[corner]),
                WHITE,
                (0.0, 0.0),
                crate::rendering::scene_material::SPRITE,
            );
            point.normal.x = kind;
            point.normal.y = shore[corner];
            mesh.vertices.push(point);
        }
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        self.submit();
    }

    /// Draws a sprite's artwork as the water shows it: the polygon `points` on a water top.
    pub fn draw_reflection(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        points: &[(f64, f64)],
        uv: &[(f64, f64)],
        colour: Color,
    ) {
        let wobble = REFLECTION_WOBBLE / self.texture(texture).width();
        self.draw_polygon(
            texture,
            frame,
            points,
            uv,
            colour,
            crate::rendering::scene_material::WOBBLE + wobble,
        );
    }

    /// Draws `frame`'s artwork over the convex polygon `points`, each corner reading it at the matching `uv`.
    fn draw_polygon(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        points: &[(f64, f64)],
        uv: &[(f64, f64)],
        colour: Color,
        mark: f32,
    ) {
        if points.len() < 3 || points.len() != uv.len() {
            return;
        }
        let source = self.source(frame);
        let texture = self.texture(texture).clone();
        let (width, height) = (texture.width(), texture.height());
        let mesh = self.begin_mesh(Some(texture));
        for (point, read) in points.iter().zip(uv) {
            let mut corner = vertex(
                (point.0 as f32, point.1 as f32),
                (
                    (source.x + read.0 as f32 * source.w) / width,
                    (source.y + read.1 as f32 * source.h) / height,
                ),
                colour,
                (0.0, mark),
                crate::rendering::scene_material::SPRITE,
            );
            if mark >= crate::rendering::scene_material::WOBBLE {
                corner.normal.z = source.x / width * 0.5;
                corner.normal.w = -(source.x + source.w) / width;
            }
            mesh.vertices.push(corner);
        }
        for corner in 1..points.len() - 1 {
            let corner = corner as u16;
            mesh.indices.extend_from_slice(&[0, corner, corner + 1]);
        }
        self.submit();
    }

    /// Draws a sprite's artwork as a shadow on the ground: the polygon `points`.
    pub fn draw_silhouette(
        &mut self,
        texture: usize,
        frame: SpriteFrame,
        points: &[(f64, f64)],
        uv: &[(f64, f64)],
        alphas: &[f32],
    ) {
        if points.len() < 3 || points.len() != uv.len() || points.len() != alphas.len() {
            return;
        }
        let source = self.source(frame);
        let texture = self.texture(texture).clone();
        let (width, height) = (texture.width(), texture.height());
        let mesh = self.begin_mesh(Some(texture));
        for ((point, read), alpha) in points.iter().zip(uv).zip(alphas) {
            mesh.vertices.push(vertex(
                (point.0 as f32, point.1 as f32),
                (
                    (source.x + read.0 as f32 * source.w) / width,
                    (source.y + read.1 as f32 * source.h) / height,
                ),
                Color::new(0.0, 0.0, 0.0, *alpha),
                (0.0, 0.0),
                crate::rendering::scene_material::SPRITE,
            ));
        }
        for corner in 1..points.len() - 1 {
            let corner = corner as u16;
            mesh.indices.extend_from_slice(&[0, corner, corner + 1]);
        }
        self.submit();
    }

    /// Draws the clipped fan of a ground ellipse using the atlas scratch mesh.
    pub fn draw_ground_ellipse(
        &mut self,
        triangles: &[[crate::player::shadow_clip::ShadowVertex; 3]],
    ) {
        if triangles.is_empty() {
            return;
        }
        let mesh = self.begin_mesh(None);
        for triangle in triangles {
            for &((x, y), alpha) in triangle {
                mesh.vertices.push(Vertex::new(
                    x as f32,
                    y as f32,
                    0.0,
                    0.0,
                    0.0,
                    Color::new(0.0, 0.0, 0.0, alpha),
                ));
                mesh.indices.push((mesh.vertices.len() - 1) as u16);
            }
        }
        self.submit();
    }

    /// Hands the scratch mesh to Macroquad; during the depth pass every vertex first carries the depth stamp.
    fn submit(&mut self) {
        if let Some(stamp) = self.stamp {
            for vertex in &mut self.scratch.vertices {
                stamp.over(vertex);
            }
        }
        let flag = self.scratch.texture.as_ref().map_or(0.0, |texture| {
            self.textures
                .iter()
                .position(|known| known.raw_miniquad_id() == texture.raw_miniquad_id())
                .map_or(crate::rendering::scene_material::UNLIT, |index| {
                    self.map_flag(index)
                })
        });
        if flag != 0.0 {
            for vertex in &mut self.scratch.vertices {
                if vertex.normal.z < 0.5 {
                    vertex.normal.x = flag;
                }
            }
        }
        draw_mesh(&self.scratch);
    }

    /// What a sprite vertex drawn from texture `index` says about its normal map (`normal.x`): 0.
    fn map_flag(&self, index: usize) -> f32 {
        if index == ATLAS_TEXTURE {
            0.0
        } else if self.sheet_normals.get(index).copied().unwrap_or(false) {
            crate::rendering::scene_material::SHEET_NORMALS
        } else {
            crate::rendering::scene_material::UNLIT
        }
    }

    /// The frame's pixels in the atlas, pulled in by half a texel on every side.
    fn source(&self, frame: SpriteFrame) -> Rect {
        const INSET: f32 = 0.5;
        Rect::new(
            frame.x as f32 + INSET,
            frame.y as f32 + INSET,
            frame.width as f32 - INSET * 2.0,
            frame.height as f32 - INSET * 2.0,
        )
    }

    /// Whether `layout` would land anywhere within `screen`.
    pub fn on_screen_in(layout: SpriteLayout, screen: (f32, f32)) -> bool {
        let (x, y) = (layout.x as f32, layout.y as f32);
        x + layout.width as f32 >= 0.0
            && y + layout.height as f32 >= 0.0
            && x <= screen.0
            && y <= screen.1
    }

    /// Whether `layout` would land anywhere on screen.
    pub fn on_screen(layout: SpriteLayout) -> bool {
        Self::on_screen_in(layout, (screen_width(), screen_height()))
    }
}

/// The mask of each of `frames`, read from an image `width` by `height` pixels of four bytes.
pub(crate) fn cover_masks<'a>(
    frames: impl Iterator<Item = (&'a str, SpriteFrame)>,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> HashMap<String, CoverMask> {
    if rgba.len() < width as usize * height as usize * 4 {
        return HashMap::new();
    }
    frames
        .filter(|(_, frame)| {
            frame.x.saturating_add(frame.width) <= width
                && frame.y.saturating_add(frame.height) <= height
        })
        .map(|(key, frame)| {
            let mask = CoverMask::from_alpha(frame.width, frame.height, |x, y| {
                let pixel = (frame.y + y) as usize * width as usize + (frame.x + x) as usize;
                rgba[pixel * 4 + 3]
            });
            (key.to_owned(), mask)
        })
        .collect()
}

/// How dark each corner of a lattice over a sprite is: the shadows falling on it.
#[derive(Clone, Debug)]
pub struct ShadeLattice {
    columns: u32,
    rows: u32,
    /// One factor to multiply the artwork by per corner, row by row from its top left.
    light: Vec<f32>,
}

impl ShadeLattice {
    /// The lattice that draws `grid` faded by `fade`: a corner shaded `v` keeps `1 − v · fade` of its colour.
    pub fn faded(grid: &ShadeGrid, fade: f32) -> Self {
        let fade = fade.clamp(0.0, 1.0);
        let (columns, rows) = (grid.columns(), grid.rows());
        let mut light = Vec::with_capacity(((columns + 1) * (rows + 1)) as usize);
        for row in 0..=rows {
            for column in 0..=columns {
                light.push((1.0 - grid.at(column, row) * fade).clamp(0.0, 1.0));
            }
        }
        Self {
            columns,
            rows,
            light,
        }
    }

    /// A lattice straight from coverage values, row by row, for a surface that has no artwork of its own.
    pub fn from_coverage(columns: u32, rows: u32, coverage: Vec<f32>) -> Self {
        let light = coverage
            .into_iter()
            .map(|value| (1.0 - value).clamp(0.0, 1.0))
            .collect();
        Self {
            columns,
            rows,
            light,
        }
    }

    /// The light `along` across the lattice and `down` it, both in `[0, 1]`, read between the corners around.
    pub(crate) fn light_in(&self, along: f32, down: f32) -> f32 {
        let place = |value: f32, count: u32| {
            let scaled = (value.clamp(0.0, 1.0)) * count as f32;
            let first = (scaled.floor() as u32).min(count.saturating_sub(1));
            (first, scaled - first as f32)
        };
        let (column, tx) = place(along, self.columns);
        let (row, ty) = place(down, self.rows);
        let top = self.light_at(column, row)
            + (self.light_at(column + 1, row) - self.light_at(column, row)) * tx;
        let bottom = self.light_at(column, row + 1)
            + (self.light_at(column + 1, row + 1) - self.light_at(column, row + 1)) * tx;
        top + (bottom - top) * ty
    }

    fn light_at(&self, column: u32, row: u32) -> f32 {
        self.light[(row * (self.columns + 1) + column) as usize]
    }
}

/// How far the waves shake a reflection sideways at most, in texels of what it mirrors: enough.
const REFLECTION_WOBBLE: f32 = 3.5;

/// Which corners of a block of terrain are rounded, and where its template sits on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rounded {
    /// The corners to round: a mask of the `terrain_round` corner bits.
    pub corners: u8,
    /// Where the block's ground anchor lies on screen.
    pub anchor: (f32, f32),
    /// The width of a tile on screen, in pixels.
    pub tile_width: f32,
}

/// What one queued draw puts on screen.
pub enum DrawKind {
    /// An atlas sprite, whole or cut to the band of its footprint standing on one cell.
    Sprite {
        /// Which of the atlas's textures the frame is cut from; `0` is the shared atlas.
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        /// The piece of the drawing this draw shows, for a sprite cut up across its footprint; `None`.
        band: Option<SpriteBand>,
        /// What the artwork is multiplied by: the colour zone the ground stands in, or [`WHITE`]
        tint: Color,
        /// How much of itself it keeps: below `1.0` while the player stands behind it.
        opacity: f32,
        /// The corners of a block of terrain drawn rounded instead of as the flat sprite.
        round: Option<Rounded>,
    },
    /// An atlas sprite drawn as a lattice, darkened by the shadows falling on it.
    Shaded {
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        shade: Rc<ShadeLattice>,
        /// The piece of the drawing this draw shows, as in [`DrawKind::Sprite`].
        band: Option<SpriteBand>,
        /// What the lit artwork is multiplied by; a band ignores it.
        tint: Color,
        /// How much of itself it keeps, as in [`DrawKind::Sprite`].
        opacity: f32,
    },
    /// A sprite drawn into a quad of its own instead of an upright rectangle: the player's body.
    Leaning {
        texture: usize,
        frame: SpriteFrame,
        corners: [(f64, f64); 4],
        /// The shadows falling on it, if any fall.
        shade: Option<Rc<ShadeLattice>>,
    },
    /// The baked shadow on a column's top face: the flat quad of its own cell, shaded from the chunk's square.
    GroundShadow {
        /// The quad's four corners on screen, from the one towards the camera, clockwise.
        corners: [(f64, f64); 4],
        /// Where each of those corners reads the shadow atlas.
        map_uv: [(f32, f32); 4],
        /// How dark the shadow is drawn: the lighting phase's own opacity.
        opacity: f32,
        /// The corners of the cell that are rounded, which the shadow stops short of.
        round: u8,
    },
    /// What the water shows of one sprite, on one cell of water: the artwork again, cut to that cell and drawn.
    Reflection {
        texture: usize,
        frame: SpriteFrame,
        /// The piece on screen, convex, as a fan from its first corner.
        points: Vec<(f64, f64)>,
        /// Where each of those corners reads the artwork, in `[0, 1]`.
        uv: Vec<(f64, f64)>,
        /// The tint and opacity the water lays over what it mirrors.
        colour: Color,
    },
    /// The top of one cell of water, painted by the shader: a flat quad carrying where it lies in the world.
    Water {
        /// The quad's four corners on screen, from the one towards the camera, clockwise.
        corners: [(f64, f64); 4],
        /// The world position of each corner, in cells.
        world: [(f32, f32); 4],
        /// How far each corner lies from the shore, in cells.
        shore: [f32; 4],
    },
    /// The foam of the shore over one cell of water, laid after the reflections: the same quad as `Water`.
    Foam {
        corners: [(f64, f64); 4],
        world: [(f32, f32); 4],
        shore: [f32; 4],
    },
    /// The foam of a wave on the vertical face of the bank at the waterline: a quad over the face.
    WallFoam {
        corners: [(f64, f64); 4],
        along: [(f32, f32); 4],
    },
    /// One voxel of a puff of the player's dust: three flat-coloured faces of a small block.
    Voxel {
        /// Where the voxel's faces are on screen, from [`iso::player::voxel_faces`] offset to the point it stands.
        faces: VoxelFaces,
        /// The colour of the top, the left face and the right face, each already the voxel's own shade.
        colours: [Color; 3],
        /// How strongly the scene's light shades it from its faces' normals (1 as a sprite is); `None` draws it as is.
        lit: Option<f32>,
        /// Drawn as a little cloud of lobes instead of a round blob, of the shape this seed grows (0 is the plain one).
        cloud: Option<u32>,
    },
    /// Light laid over the scene: flat quads of one colour whose corners fade by their own alpha, so a pane.
    Glow {
        quads: Vec<GlowQuad>,
        colour: Color,
        /// Whether what the scene draws in front of it hides it (see [`hide_behind_scene`]), and the frame.
        hidden_by_scene: Option<Option<SpriteFrame>>,
    },
    /// The baked shadow on one exposed vertical face of the ground.
    FaceShadow {
        /// The quad's four corners on screen, from the one towards the camera, clockwise.
        corners: [(f64, f64); 4],
        shade: Rc<ShadeLattice>,
        /// How dark the shadow is drawn: the lighting phase's own opacity.
        opacity: f32,
        /// Whether the face's near end and its far end are rounded corners the wall bends round.
        ends: (bool, bool),
    },
    /// One cell's share of a body's shadow: its own artwork in black over the polygon `points`.
    Silhouette {
        texture: usize,
        frame: SpriteFrame,
        points: Vec<(f64, f64)>,
        uv: Vec<(f64, f64)>,
        /// How dark each corner is.
        alphas: Vec<f32>,
    },
    /// A soft cast shadow on the ground: a fan fading from a dark core to a transparent rim.
    GroundEllipse {
        centre: ScreenPoint,
        width: f64,
        height: f64,
        /// The caster's own alpha at the core; the rim always fades to zero.
        alpha: f32,
        /// The screen-space anisotropy of the unsheared ground blob.
        shear: [[f64; 2]; 2],
        /// The top faces of the cells at the blob's own level: where it may show.
        clip: Vec<[(f64, f64); 4]>,
    },
}

/// One quad of a glow: its corners on screen and how opaque the light is at each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlowQuad {
    pub corners: [(f64, f64); 4],
    pub alphas: [f32; 4],
}

/// What a silhouette piece is made of: its screen corners, where each reads the art, and its darkness.
pub type SilhouetteCorners = (Vec<(f64, f64)>, Vec<(f64, f64)>, Vec<f32>);

/// One sprite queued for this frame, with the key it sorts by.
pub struct SpriteDraw {
    pub key: DrawKey,
    /// What depth of field reads this draw at: see [`Focus`].
    pub focus: Focus,
    pub kind: DrawKind,
}

/// How the depth-of-field pass places a draw in depth, so the blur follows the isometric depth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Focus {
    /// Something upright on its cell (an entity or a building's band): the whole artwork reads at its key's depth.
    Standing,
    /// A band of something standing on several cells: the whole thing reads at `depth`.
    Spanning { depth: f64 },
    /// A player sprite whose visible pixels always bypass the depth blur.
    Player,
    /// A block of terrain whose column's top face is at `top`.
    Surface { top: f64 },
}

impl SpriteDraw {
    /// A sprite drawn whole, which is everything standing on a single cell.
    pub fn whole(key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout) -> Self {
        Self::tinted(key, texture, frame, layout, WHITE)
    }

    /// The same block of terrain with `round`'s corners drawn rounded.
    pub fn rounded(mut self, round: Rounded) -> Self {
        if let DrawKind::Sprite { round: own, .. } = &mut self.kind {
            *own = Some(round);
        }
        self
    }

    /// This draw read as a block of terrain whose column tops out at `top`; see [`Focus`].
    pub fn on_surface(mut self, top: f64) -> Self {
        self.focus = Focus::Surface { top };
        self
    }

    /// A sprite drawn whole and multiplied by `tint`: a block of ground in a colour zone.
    pub fn tinted(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        tint: Color,
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::Sprite {
                texture,
                frame,
                layout,
                band: None,
                tint,
                opacity: 1.0,
                round: None,
            },
        }
    }

    /// The same draw keeping `opacity` of itself: an entity's sprite the player stands behind.
    pub fn see_through(mut self, opacity: f32) -> Self {
        if let DrawKind::Sprite { opacity: own, .. } | DrawKind::Shaded { opacity: own, .. } =
            &mut self.kind
        {
            *own = opacity;
        }
        self
    }

    /// A reflection drawn at `share` of its opacity; any other draw is left as it is.
    pub fn fade_reflection(&mut self, share: f32) {
        if let DrawKind::Reflection { colour, .. } = &mut self.kind {
            colour.a *= share;
        }
    }

    /// The same draw multiplied by `tint`: a character's own coat.
    pub fn tinted_by(mut self, tint: Color) -> Self {
        if let DrawKind::Sprite { tint: own, .. } | DrawKind::Shaded { tint: own, .. } =
            &mut self.kind
        {
            *own = tint;
        }
        self
    }

    /// One band of a sprite whose footprint covers several cells.
    pub fn band(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        band: Option<SpriteBand>,
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::Sprite {
                texture,
                frame,
                layout,
                band,
                tint: WHITE,
                opacity: 1.0,
                round: None,
            },
        }
    }

    /// A sprite darkened by the shadows falling on it.
    pub fn shaded(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        shade: Rc<ShadeLattice>,
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::Shaded {
                texture,
                frame,
                layout,
                shade,
                band: None,
                tint: WHITE,
                opacity: 1.0,
            },
        }
    }

    /// One band of a sprite that spans several cells, darkened by the shadows falling on it.
    pub fn leaning(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        corners: [(f64, f64); 4],
        shade: Option<Rc<ShadeLattice>>,
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::Leaning {
                texture,
                frame,
                corners,
                shade,
            },
        }
    }

    pub fn shaded_band(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        shade: Rc<ShadeLattice>,
        band: SpriteBand,
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::Shaded {
                texture,
                frame,
                layout,
                shade,
                band: Some(band),
                tint: WHITE,
                opacity: 1.0,
            },
        }
    }

    /// The top of a cell of water, painted by the scene shader over `corners`.
    pub fn water(
        key: DrawKey,
        corners: [(f64, f64); 4],
        world: [(f32, f32); 4],
        shore: [f32; 4],
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::Water {
                corners,
                world,
                shore,
            },
        }
    }

    /// The foam along the shore of a cell of water, painted over its reflections.
    pub fn foam(
        key: DrawKey,
        corners: [(f64, f64); 4],
        world: [(f32, f32); 4],
        shore: [f32; 4],
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::Foam {
                corners,
                world,
                shore,
            },
        }
    }

    /// The foam of a wave on the vertical face of the bank, over its reflections.
    pub fn wall_foam(key: DrawKey, corners: [(f64, f64); 4], along: [(f32, f32); 4]) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::WallFoam { corners, along },
        }
    }

    /// The shadow baked on a column's top face, read from the shadow atlas.
    pub fn ground_shadow(
        key: DrawKey,
        corners: [(f64, f64); 4],
        map_uv: [(f32, f32); 4],
        opacity: f32,
        round: u8,
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::GroundShadow {
                corners,
                map_uv,
                opacity,
                round,
            },
        }
    }

    /// One water cell's share of what the water mirrors.
    pub fn reflection(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        points: Vec<(f64, f64)>,
        uv: Vec<(f64, f64)>,
        colour: Color,
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::Reflection {
                texture,
                frame,
                points,
                uv,
                colour,
            },
        }
    }

    /// One voxel of a puff of the player's dust.
    pub fn voxel(key: DrawKey, faces: VoxelFaces, colours: [Color; 3]) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::Voxel {
                faces,
                colours,
                lit: None,
                cloud: None,
            },
        }
    }

    /// Light of `colour` over the `quads`.
    pub fn glow(key: DrawKey, quads: Vec<GlowQuad>, colour: Color) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::Glow {
                quads,
                colour,
                hidden_by_scene: None,
            },
        }
    }

    /// This draw, if it is a glow, hidden where the scene draws something in front of it.
    pub fn hidden_by_scene(mut self, own: Option<SpriteFrame>) -> Self {
        if let DrawKind::Glow {
            hidden_by_scene, ..
        } = &mut self.kind
        {
            *hidden_by_scene = Some(own);
        }
        self
    }

    /// This draw, if it is a voxel, shaded by the scene's light instead of drawn as is: for a thing that is lit.
    pub fn lit(mut self, strength: f32) -> Self {
        if let DrawKind::Voxel { lit, .. } = &mut self.kind {
            *lit = Some(strength);
        }
        self
    }

    /// This draw, if it is a voxel, drawn as a little cloud instead of a round blob: for smoke, steam, dust.
    pub fn cloud(mut self) -> Self {
        if let DrawKind::Voxel { cloud, .. } = &mut self.kind {
            *cloud = Some(0);
        }
        self
    }

    /// The same cloud, of the shape `seed` grows, so a stream of smoke has no two puffs alike.
    pub fn cloud_seeded(mut self, seed: u32) -> Self {
        if let DrawKind::Voxel { cloud, .. } = &mut self.kind {
            *cloud = Some(seed.max(1));
        }
        self
    }

    /// A shadow on one exposed vertical face of the ground.
    pub fn face_shadow(
        key: DrawKey,
        corners: [(f64, f64); 4],
        shade: Rc<ShadeLattice>,
        opacity: f32,
        ends: (bool, bool),
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::FaceShadow {
                corners,
                shade,
                opacity,
                ends,
            },
        }
    }

    /// One cell's share of a body's cast shadow, drawn from the body's own artwork.
    pub fn silhouette(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        (points, uv, alphas): SilhouetteCorners,
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::Silhouette {
                texture,
                frame,
                points,
                uv,
                alphas,
            },
        }
    }

    /// A soft cast shadow on the ground: a core fading to a transparent rim, sheared by `shear` and cut.
    pub fn ground_ellipse(
        key: DrawKey,
        centre: ScreenPoint,
        width: f64,
        height: f64,
        alpha: f32,
        shear: [[f64; 2]; 2],
        clip: Vec<[(f64, f64); 4]>,
    ) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind: DrawKind::GroundEllipse {
                centre,
                width,
                height,
                alpha,
                shear,
                clip,
            },
        }
    }
}

/// Whether the sprite drawn by `draw` is solid at the screen point `at`: inside its band, if it is cut to one.
fn solid_at(atlas: &SpriteAtlas, draw: &SpriteDraw, at: (f64, f64)) -> bool {
    let (frame, layout, band) = match &draw.kind {
        DrawKind::Sprite {
            frame,
            layout,
            band,
            ..
        }
        | DrawKind::Shaded {
            frame,
            layout,
            band,
            ..
        } => (*frame, layout, band.as_ref()),
        _ => return false,
    };
    let (along, down) = (
        (at.0 - layout.x) / layout.width,
        (at.1 - layout.y) / layout.height,
    );
    if let Some(band) = band
        && !inside_convex(band.corners(), at)
    {
        return false;
    }
    atlas
        .cover_of_frame(frame)
        .is_some_and(|mask| mask.solid_at(along, down))
}

/// Whether `at` lies inside the convex polygon `corners`, whichever way it winds.
fn inside_convex(corners: &[(f64, f64)], at: (f64, f64)) -> bool {
    let (mut positive, mut negative) = (false, false);
    for (index, &(x, y)) in corners.iter().enumerate() {
        let (next_x, next_y) = corners[(index + 1) % corners.len()];
        let cross = (next_x - x) * (at.1 - y) - (next_y - y) * (at.0 - x);
        positive |= cross > 0.0;
        negative |= cross < 0.0;
    }
    !(positive && negative)
}

/// Takes the light out of the corners of every glow marked [`SpriteDraw::hidden_by_scene`] that something.
pub fn hide_behind_scene(atlas: &SpriteAtlas, scene: &[SpriteDraw], glows: &mut [SpriteDraw]) {
    hide_where(scene, glows, |draw, at| solid_at(atlas, draw, at));
}

/// [`hide_behind_scene`] with `solid` saying whether a sprite of the scene is solid at a point.
fn hide_where(
    scene: &[SpriteDraw],
    glows: &mut [SpriteDraw],
    solid: impl Fn(&SpriteDraw, (f64, f64)) -> bool,
) {
    for glow in glows.iter_mut() {
        let key = glow.key;
        let DrawKind::Glow {
            quads,
            hidden_by_scene: Some(own),
            ..
        } = &mut glow.kind
        else {
            continue;
        };
        let own = *own;
        let (mut low, mut high) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for corner in quads.iter().flat_map(|quad| quad.corners) {
            low = (low.0.min(corner.0), low.1.min(corner.1));
            high = (high.0.max(corner.0), high.1.max(corner.1));
        }
        let covers: Vec<&SpriteDraw> = scene
            .iter()
            .filter(|draw| draw.key.layer == crate::game::config::ENTITY_LAYER)
            .filter(|draw| compare_draw_keys(&draw.key, &key) == std::cmp::Ordering::Greater)
            .filter(|draw| match &draw.kind {
                DrawKind::Sprite { frame, .. } | DrawKind::Shaded { frame, .. }
                    if Some(*frame) == own =>
                {
                    false
                }
                DrawKind::Sprite { layout, .. } | DrawKind::Shaded { layout, .. } => {
                    layout.x < high.0
                        && layout.x + layout.width > low.0
                        && layout.y < high.1
                        && layout.y + layout.height > low.1
                }
                _ => false,
            })
            .collect();
        if covers.is_empty() {
            continue;
        }
        for quad in quads.iter_mut() {
            for (corner, alpha) in quad.corners.iter().zip(quad.alphas.iter_mut()) {
                if covers.iter().any(|draw| solid(draw, *corner)) {
                    *alpha = 0.0;
                }
            }
        }
    }
}

/// Sorts the queued sprites far to near and draws them, with `material` bound throughout.
pub fn draw_sorted(
    atlas: &mut SpriteAtlas,
    material: Option<&crate::rendering::scene_material::SceneMaterial>,
    draws: &mut [SpriteDraw],
) {
    if let Some(material) = material {
        material.bind();
    }
    draw_queue(atlas, draws, material.is_some());
    if let Some(material) = material {
        material.release();
    }
}

/// Redraws the sorted `draws` as depths for the depth of field, with the depth material bound by the caller.
pub fn draw_depth(atlas: &mut SpriteAtlas, draws: &[SpriteDraw], frame: &DepthFrame) {
    let plain = Veil::of(1.0, false);
    for draw in draws {
        atlas.stamp = Some(frame.stamp(draw.key, draw.focus));
        match &draw.kind {
            DrawKind::Shaded {
                texture,
                frame,
                band: None,
                layout,
                shade,
                ..
            } if draw.focus == Focus::Player => {
                atlas.draw_shaded(*texture, *frame, *layout, (shade.as_ref(), WHITE), plain);
            }
            DrawKind::Sprite {
                frame,
                layout,
                band: None,
                tint,
                round: Some(round),
                ..
            } => atlas.draw_rounded(*frame, *layout, *tint, round, false),
            DrawKind::Sprite {
                texture,
                frame,
                band,
                layout,
                opacity,
                ..
            }
            | DrawKind::Shaded {
                texture,
                frame,
                band,
                layout,
                opacity,
                ..
            } if *opacity >= 1.0 => match band {
                Some(band) => atlas.draw_band(*texture, *frame, band, None, WHITE, plain),
                None => atlas.draw_veiled(*texture, *frame, *layout, WHITE, plain),
            },
            DrawKind::Leaning {
                texture,
                frame,
                corners,
                ..
            } => atlas.draw_quad(*texture, *frame, corners, None),
            DrawKind::Water {
                corners,
                world,
                shore,
            } => atlas.draw_water(corners, world, shore),
            DrawKind::Voxel {
                faces,
                colours,
                lit,
                cloud: None,
            } => atlas.draw_voxel(faces, colours, *lit, None),
            _ => {}
        }
    }
    atlas.stamp = None;
}

fn draw_queue(atlas: &mut SpriteAtlas, draws: &mut [SpriteDraw], dithered: bool) {
    draws.sort_by(|a, b| compare_draw_keys(&a.key, &b.key));
    for draw in draws.iter() {
        atlas.glow_run(matches!(draw.kind, DrawKind::Glow { .. }));
        match &draw.kind {
            DrawKind::Sprite {
                texture,
                frame,
                band: Some(band),
                tint,
                opacity,
                ..
            } => {
                atlas.draw_band(
                    *texture,
                    *frame,
                    band,
                    None,
                    *tint,
                    Veil::of(*opacity, dithered),
                );
            }
            DrawKind::Sprite {
                texture,
                frame,
                layout,
                band: None,
                tint,
                opacity,
                round,
            } => {
                if let Some(round) = round {
                    atlas.draw_rounded(*frame, *layout, *tint, round, dithered);
                } else if *opacity < 1.0 || draw.focus == Focus::Player {
                    atlas.draw_veiled(
                        *texture,
                        *frame,
                        *layout,
                        *tint,
                        Veil::of(*opacity, dithered),
                    );
                } else if dithered
                    && *texture == ATLAS_TEXTURE
                    && matches!(draw.focus, Focus::Surface { .. })
                {
                    atlas.draw_terrain(*frame, *layout, *tint);
                } else {
                    atlas.draw(*texture, *frame, *layout, *tint);
                }
            }
            DrawKind::Shaded {
                texture,
                frame,
                shade,
                band: Some(band),
                opacity,
                ..
            } => {
                atlas.draw_band(
                    *texture,
                    *frame,
                    band,
                    Some(shade.as_ref()),
                    WHITE,
                    Veil::of(*opacity, dithered),
                );
            }
            DrawKind::Shaded {
                texture,
                frame,
                layout,
                shade,
                band: None,
                tint,
                opacity,
            } => {
                atlas.draw_shaded(
                    *texture,
                    *frame,
                    *layout,
                    (shade.as_ref(), *tint),
                    Veil::of(*opacity, dithered),
                );
            }
            DrawKind::Leaning {
                texture,
                frame,
                corners,
                shade,
            } => {
                atlas.draw_quad(*texture, *frame, corners, shade.as_deref());
            }
            DrawKind::GroundShadow {
                corners,
                map_uv,
                opacity,
                round,
            } => {
                atlas.draw_ground_shadow(corners, map_uv, *opacity, *round);
            }
            DrawKind::Reflection {
                texture,
                frame,
                points,
                uv,
                colour,
            } => {
                atlas.draw_reflection(*texture, *frame, points, uv, *colour);
            }
            DrawKind::Water {
                corners,
                world,
                shore,
            } => {
                if dithered {
                    atlas.draw_water(corners, world, shore);
                }
            }
            DrawKind::Foam {
                corners,
                world,
                shore,
            } => {
                if dithered {
                    atlas.draw_foam(corners, world, shore);
                }
            }
            DrawKind::WallFoam { corners, along } => {
                if dithered {
                    atlas.draw_wall_foam(corners, along);
                }
            }
            DrawKind::Voxel {
                faces,
                colours,
                lit,
                cloud,
            } => {
                atlas.draw_voxel(faces, colours, *lit, *cloud);
            }
            DrawKind::Glow { quads, colour, .. } => {
                atlas.draw_glow_of(draw, quads, *colour);
            }
            DrawKind::FaceShadow {
                corners,
                shade,
                opacity,
                ends,
            } => {
                atlas.draw_face_shadow(corners, shade, *opacity, *ends);
            }
            DrawKind::Silhouette {
                texture,
                frame,
                points,
                uv,
                alphas,
            } => {
                atlas.draw_silhouette(*texture, *frame, points, uv, alphas);
            }
            DrawKind::GroundEllipse {
                centre,
                width,
                height,
                alpha,
                shear,
                clip,
            } => {
                let triangles = crate::player::shadow_clip::cast_pieces(
                    *centre, *width, *height, *shear, *alpha, clip, 20,
                );
                atlas.draw_ground_ellipse(&triangles);
            }
        }
    }
    atlas.glow_run(false);
}

/// Depth key of something standing on the cell whose centre is `(x, y)`, at `elevation`.
pub fn scene_key(x: f64, y: f64, elevation: f64, layer: i32, tile_height: f64) -> DrawKey {
    DrawKey {
        depth: get_draw_depth(
            -(tile_height / 2.0) * (x + y),
            elevation,
            x,
            tile_height,
            0,
            LengthAxis::X,
        ),
        layer,
    }
}

/// Depth key of a cell's surface: the terrain itself, and what is painted onto it — a baked shadow.
pub fn ground_key(x: f64, y: f64, elevation: f64, layer: i32, tile_height: f64) -> DrawKey {
    let key = scene_key(x, y, elevation, layer, tile_height);
    DrawKey {
        depth: key.depth - tile_height / 2.0,
        ..key
    }
}

#[cfg(test)]
#[path = "sprites.test.rs"]
mod tests;

/// A corner of a band: where it lands on screen and where it reads the artwork.
type Corner = ((f64, f64), (f64, f64));

/// Cuts a convex `polygon` by the lines of a `columns` x `rows` lattice over the artwork, so each piece lies.
fn lattice_pieces(polygon: &[Corner], columns: u32, rows: u32) -> Vec<Vec<Corner>> {
    let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for &(_, (u, v)) in polygon {
        lo = (lo.0.min(u), lo.1.min(v));
        hi = (hi.0.max(u), hi.1.max(v));
    }
    let span = |low: f64, high: f64, count: u32| {
        let last = count.saturating_sub(1);
        let first = ((low.clamp(0.0, 1.0) * f64::from(count)).floor() as u32).min(last);
        let end = ((high.clamp(0.0, 1.0) * f64::from(count)).floor() as u32).min(last);
        first..=end
    };
    let mut pieces = Vec::new();
    for row in span(lo.1, hi.1, rows) {
        for column in span(lo.0, hi.0, columns) {
            let (u0, u1) = (
                f64::from(column) / f64::from(columns),
                f64::from(column + 1) / f64::from(columns),
            );
            let (v0, v1) = (
                f64::from(row) / f64::from(rows),
                f64::from(row + 1) / f64::from(rows),
            );
            let mut piece = polygon.to_vec();
            piece = clip_corners(piece, |uv| uv.0 - u0);
            piece = clip_corners(piece, |uv| u1 - uv.0);
            piece = clip_corners(piece, |uv| uv.1 - v0);
            piece = clip_corners(piece, |uv| v1 - uv.1);
            if piece.len() >= 3 {
                pieces.push(piece);
            }
        }
    }
    pieces
}

/// The part of a convex polygon where `inside` of the reading position is not negative.
fn clip_corners(polygon: Vec<Corner>, inside: impl Fn((f64, f64)) -> f64) -> Vec<Corner> {
    let mut out = Vec::with_capacity(polygon.len() + 2);
    for (i, &to) in polygon.iter().enumerate() {
        let from = polygon[(i + polygon.len() - 1) % polygon.len()];
        let (d_from, d_to) = (inside(from.1), inside(to.1));
        if (d_from < 0.0) != (d_to < 0.0) {
            let t = d_from / (d_from - d_to);
            out.push((
                (
                    from.0.0 + (to.0.0 - from.0.0) * t,
                    from.0.1 + (to.0.1 - from.0.1) * t,
                ),
                (
                    from.1.0 + (to.1.0 - from.1.0) * t,
                    from.1.1 + (to.1.1 - from.1.1) * t,
                ),
            ));
        }
        if d_to >= 0.0 {
            out.push(to);
        }
    }
    out
}
