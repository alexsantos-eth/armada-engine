use super::manifest::{AssetManifest, SpriteFrame, atlas_grid, atlas_page_count};
use std::collections::BTreeMap;

/// The half-size copy of the artwork a phone loads: where each sprite of the manifest landed in it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LiteAtlas {
    /// The file of its first page.
    pub atlas: String,
    /// Rows of its pages stacked end to end, like the manifest's own `atlasSize`.
    pub height: u32,
    /// The `[x, y, width, height]` of every still sprite, by id.
    pub frames: BTreeMap<String, [u32; 4]>,
    /// The half-size texture of every sheet of poses, by id.
    pub sheets: BTreeMap<String, LiteSheet>,
}

/// A sheet of poses at half size: the same grid, in smaller cells.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LiteSheet {
    /// The file it lives in.
    pub texture: String,
    /// The `[width, height]` of one cell.
    pub cell: [u32; 2],
}

/// Whether the half-size artwork is the one to load: on a phone, or where the full atlas breaks the batch.
pub fn wants_lite_atlas(phone: bool, full_height: u32, limit: u32) -> bool {
    let pages = atlas_page_count(full_height);
    phone || (pages > 1 && atlas_grid(pages, limit).is_none())
}

/// `manifest` with every frame moved to `lite`, or the id of the first entry `lite` does not hold.
pub fn lighten_manifest(
    mut manifest: AssetManifest,
    lite: &LiteAtlas,
) -> Result<AssetManifest, String> {
    for entry in &mut manifest.entries {
        if let Some(grid) = &entry.sheet {
            let Some(sheet) = lite.sheets.get(&entry.id) else {
                return Err(entry.id.clone());
            };
            let [width, height] = sheet.cell;
            let cells = (0..grid.rows).flat_map(|row| (0..grid.columns).map(move |c| (c, row)));
            entry.frames = Some(
                cells
                    .map(|(column, row)| SpriteFrame {
                        x: column * width,
                        y: row * height,
                        width,
                        height,
                    })
                    .collect(),
            );
            entry.texture_size = Some(SpriteFrame {
                x: 0,
                y: 0,
                width: grid.columns * width,
                height: grid.rows * height,
            });
            entry.texture = Some(sheet.texture.clone());
        } else {
            let Some(&[x, y, width, height]) = lite.frames.get(&entry.id) else {
                return Err(entry.id.clone());
            };
            entry.frame = Some(SpriteFrame {
                x,
                y,
                width,
                height,
            });
        }
    }
    manifest.atlas = lite.atlas.clone();
    manifest.atlas_size.height = lite.height;
    Ok(manifest)
}

#[cfg(test)]
#[path = "lite.test.rs"]
mod tests;
