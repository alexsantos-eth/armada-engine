use std::collections::HashMap;

use macroquad::prelude::*;

use super::sheet::{Art, gather};

/// The pieces the native HUD draws; the manifest must carry them all.
pub(crate) const REQUIRED_PIECES: &[&str] = &[
    "hotbar",
    "slot",
    "slot_selected",
    "slot_empty",
    "slot_uncommon",
    "slot_rare",
    "slot_epic",
    "slot_legendary",
    "shop_row",
    "shop_row_selected",
    "shop_row_disabled",
    "progress_life",
    "progress_xp",
    "toast",
    "toast_warning",
    "coin",
    "market_mark",
    "smithy_mark",
    "ship_mark",
    "dart_tower_mark",
    "boulder_tower_mark",
    "flame_tower_mark",
    "resin_totem_mark",
    "amber_spire_mark",
    "harvest_mark",
    "bubble",
    "bubble_warning",
    "bubble_tail",
    "bubble_tail_warning",
    "action",
    "action_pressed",
    "stick_base",
    "stick_knob",
    "stick_knob_run",
    "touch_ring",
    "badge",
    "close",
    "page_less",
    "page_more",
    "hull_pip",
    "hull_pip_empty",
    "tool_hand",
    "backpack_closed",
    "backpack_open",
    "compass",
    "compass_open",
    "minimap_frame",
    "minimap_pin",
    "clock_button",
    "clock_button_open",
    "clock_frame",
    "clock_sun",
    "clock_moon",
    "progress",
    "progress_fill",
    "gear",
    "field",
    "field_focus",
    "switch_off",
    "switch_on",
    "key",
    "key_accent",
    "key_pressed",
    "key_accent_pressed",
    "gear_pressed",
    "place",
    "place_pressed",
    "place_off",
    "cancel",
    "cancel_pressed",
    "swap",
    "swap_pressed",
    "raise",
    "raise_pressed",
    "raze",
    "raze_pressed",
    "alert",
    "cell_free",
    "cell_taken",
    "shop_row_pressed",
    "save",
    "save_pressed",
];

/// Waits for all of `futures`, at most `JOIN_GROUP` at a time.
pub(crate) async fn join_in_groups<F: std::future::Future>(
    futures: impl Iterator<Item = F>,
) -> Vec<F::Output> {
    const JOIN_GROUP: usize = 24;
    let mut pending: Vec<F> = futures.collect();
    let mut done = Vec::with_capacity(pending.len());
    while !pending.is_empty() {
        let group: Vec<F> = pending.drain(..JOIN_GROUP.min(pending.len())).collect();
        done.extend(futures::future::join_all(group).await);
    }
    done
}

/// Where the manifest lives under `content/`.
pub(crate) const MANIFEST_PATH: &str = "content/ui/ui.json";

/// One exported piece: its PNG, its size in image pixels, the transparent room around the shape.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub(crate) struct Piece {
    pub(crate) file: String,
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) pad: f32,
    pub(crate) slice: f32,
}

/// The kit's manifest as exported.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UiManifest {
    pub(crate) schema_version: u32,
    pub(crate) scale: f32,
    pub(crate) items: String,
    pub(crate) colors: HashMap<String, String>,
    pub(crate) pieces: HashMap<String, Piece>,
}

/// The kit's colours the native HUD paints with, as RGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Palette {
    pub(crate) ink: [u8; 3],
    pub(crate) cream: [u8; 3],
    pub(crate) umber: [u8; 3],
    pub(crate) red: [u8; 3],
    pub(crate) leaf: [u8; 3],
    pub(crate) map: MapColors,
    /// The sky of each phase of the day, in the order of `iso::time::PHASES`.
    pub(crate) phases: [[u8; 3]; 7],
}

/// The kit's colours for the terrain on the minimap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MapColors {
    pub(crate) water: [u8; 3],
    pub(crate) sand: [u8; 3],
    pub(crate) ground: [u8; 3],
    pub(crate) grass: [u8; 3],
    pub(crate) path: [u8; 3],
    pub(crate) ice: [u8; 3],
    pub(crate) snow: [u8; 3],
    pub(crate) unseen: [u8; 3],
}

impl UiManifest {
    /// The colours the HUD needs, or `None` when a token is missing or malformed.
    pub(crate) fn palette(&self) -> Option<Palette> {
        let token = |name: &str| self.colors.get(name).and_then(|value| hex_rgb(value));
        Some(Palette {
            ink: token("ink")?,
            cream: token("cream")?,
            umber: token("umber")?,
            red: token("red")?,
            leaf: token("leaf")?,
            map: MapColors {
                water: token("map_water")?,
                sand: token("map_sand")?,
                ground: token("map_ground")?,
                grass: token("map_grass")?,
                path: token("map_path")?,
                ice: token("map_ice")?,
                snow: token("map_snow")?,
                unseen: token("map_unseen")?,
            },
            phases: [
                token("phase_dawn")?,
                token("phase_morning")?,
                token("phase_day")?,
                token("phase_afternoon")?,
                token("phase_sunset")?,
                token("phase_dusk")?,
                token("phase_night")?,
            ],
        })
    }
}

/// `#rrggbb` (the hash optional) as RGB.
pub(crate) fn hex_rgb(value: &str) -> Option<[u8; 3]> {
    let hex = value.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let byte = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

/// Reads and checks the manifest: schema 1, a positive scale, every required piece and colour.
pub(crate) fn parse_manifest(text: &str) -> Result<UiManifest, String> {
    let manifest: UiManifest =
        serde_json::from_str(text).map_err(|err| format!("ui.json: {err}"))?;
    if manifest.schema_version != 1 {
        return Err(format!(
            "ui.json: schema {} is not 1",
            manifest.schema_version
        ));
    }
    if manifest.scale <= 0.0 {
        return Err("ui.json: scale must be positive".into());
    }
    if let Some(missing) = REQUIRED_PIECES
        .iter()
        .find(|name| !manifest.pieces.contains_key(**name))
    {
        return Err(format!("ui.json: missing piece {missing}"));
    }
    manifest
        .palette()
        .ok_or_else(|| "ui.json: missing a colour token".to_owned())?;
    Ok(manifest)
}

/// The loaded kit: the manifest, a picture per piece and per item, and the display face.
pub(crate) struct ClaySkin {
    pub(crate) manifest: UiManifest,
    pub(crate) palette: Palette,
    pub(crate) pieces: HashMap<String, Art>,
    pub(crate) items: HashMap<String, Art>,
    pub(crate) display: Font,
}

impl ClaySkin {
    /// Loads the exported kit through `path_of` (the client's content path), with an icon for each of `item_ids`.
    pub(crate) async fn load(
        path_of: impl Fn(&str) -> String,
        item_ids: impl Iterator<Item = String>,
    ) -> Option<Self> {
        let warn = |what: String| {
            eprintln!("warning: the clay HUD is off: {what}");
        };
        let text = match load_string(&path_of(MANIFEST_PATH)).await {
            Ok(text) => text,
            Err(err) => {
                warn(format!("could not read {MANIFEST_PATH}: {err}"));
                return None;
            }
        };
        let manifest = match parse_manifest(&text) {
            Ok(manifest) => manifest,
            Err(err) => {
                warn(err);
                return None;
            }
        };
        let palette = manifest.palette()?;
        let pieces_loaded = join_in_groups(manifest.pieces.iter().map(|(name, piece)| async {
            let path = path_of(&format!("content/{}", piece.file));
            (name.clone(), load_image(&path).await)
        }))
        .await;
        let mut names = Vec::new();
        let mut pictures = Vec::new();
        for (name, loaded) in pieces_loaded {
            match loaded {
                Ok(picture) => {
                    names.push(name);
                    pictures.push(picture);
                }
                Err(err) => {
                    warn(format!("could not load the piece {name}: {err}"));
                    return None;
                }
            }
        }
        let pieces = names.into_iter().zip(gather(&pictures)).collect();
        let item_ids: Vec<String> = item_ids.collect();
        let items_loaded = join_in_groups(item_ids.into_iter().map(|id| {
            let path = path_of(&format!("content/{}/{id}.png", manifest.items));
            async move { (id, load_image(&path).await) }
        }))
        .await;
        let (ids, icons): (Vec<_>, Vec<_>) = items_loaded
            .into_iter()
            .filter_map(|(id, loaded)| Some((id, loaded.ok()?)))
            .unzip();
        let items = ids.into_iter().zip(gather(&icons)).collect();
        let display = match load_ttf_font(&path_of(DISPLAY_FONT)).await {
            Ok(font) => font,
            Err(err) => {
                warn(format!("could not load {DISPLAY_FONT}: {err}"));
                return None;
            }
        };
        Some(Self {
            manifest,
            palette,
            pieces,
            items,
            display,
        })
    }
}

/// Fredoka Bold, the kit's display face: numbers, buttons, prompts and bubbles.
pub(crate) const DISPLAY_FONT: &str = "content/fonts/Fredoka-Bold.ttf";

#[cfg(test)]
#[path = "skin.test.rs"]
mod tests;
