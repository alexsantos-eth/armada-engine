//! Sheets that load after the first frame.

use iso::assets::AssetManifest;
use macroquad::experimental::coroutines::{Coroutine, start_coroutine};
use macroquad::prelude::*;
use std::collections::VecDeque;

use super::sprites::SpriteAtlas;

/// The player sheets the first frame needs; every other `player-16_*` sheet waits.
const BOOT_PLAYER_SHEETS: [&str; 4] = ["idle", "walk", "jump", "jetpack"];

/// Whether the sheet at `path` (a manifest texture path) loads after the first frame: the tool
/// swings and the rarer poses of the player, which are most of the download.
pub(crate) fn is_deferred(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let Some(stem) = name
        .strip_suffix(".png")
        .and_then(|stem| stem.strip_prefix("player-16_"))
    else {
        return false;
    };
    !BOOT_PLAYER_SHEETS.contains(&stem)
}

/// The sheets still on their way, fetched one at a time so they do not compete with each other.
pub(crate) struct DeferredSheets {
    manifest: AssetManifest,
    total: usize,
    queue: VecDeque<(String, String)>,
    current: Option<(String, Coroutine<Result<Texture2D, macroquad::Error>>)>,
}

impl DeferredSheets {
    /// Queues `sheets`, each a manifest path and the URL to fetch it from.
    pub(crate) fn new(manifest: AssetManifest, sheets: Vec<(String, String)>) -> Self {
        Self {
            manifest,
            total: sheets.len(),
            queue: sheets.into(),
            current: None,
        }
    }

    /// Whether every sheet has arrived or failed.
    pub(crate) fn is_done(&self) -> bool {
        self.queue.is_empty() && self.current.is_none()
    }

    /// How much of the download is over, from 0 to 1.
    pub(crate) fn share(&self) -> f32 {
        if self.total == 0 {
            return 1.0;
        }
        let pending = self.queue.len() + usize::from(self.current.is_some());
        1.0 - pending as f32 / self.total as f32
    }

    /// Hands a finished sheet to `atlas` and starts the next one; call it once a frame. Returns
    /// whether a sheet arrived, so whatever read the atlas's sheets at boot can read them again.
    pub(crate) fn poll(&mut self, atlas: &mut SpriteAtlas) -> bool {
        let mut arrived = false;
        if let Some((path, loading)) = &self.current {
            let Some(result) = loading.retrieve() else {
                return false;
            };
            match result {
                Ok(texture) => {
                    atlas.add_sheets(vec![(path.clone(), texture)], &self.manifest);
                    arrived = true;
                }
                Err(err) => eprintln!("warning: could not load the sheet at {path}: {err}"),
            }
            self.current = None;
        }
        if let Some((path, url)) = self.queue.pop_front() {
            self.current = Some((
                path,
                start_coroutine(async move { load_texture(&url).await }),
            ));
        }
        arrived
    }
}

#[cfg(test)]
#[path = "deferred.test.rs"]
mod tests;
