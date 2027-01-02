use iso::grid::WorldCoord;
use iso::minimap::MarkKind;
use iso::terrain::{TerrainColumn, TerrainMaterial};
use iso_engine::minimap::{Minimap, MinimapConfig};

use super::skin::MapColors;

/// How far it shows, how often it is redrawn and how height shades it, with the kit's colour for the undiscovered.
pub(super) const fn config(colours: &MapColors) -> MinimapConfig {
    MinimapConfig {
        radius: 20,
        refresh_ms: 600.0,
        shade_step: 0.05,
        shade_range: (0.7, 1.3),
        unseen: colours.unseen,
    }
}

/// The kit colour of a surface.
pub(super) fn colour_of(material: TerrainMaterial, snowy: bool, colours: &MapColors) -> [u8; 3] {
    match material {
        TerrainMaterial::Grass if snowy => colours.snow,
        TerrainMaterial::Water => colours.water,
        TerrainMaterial::Sand => colours.sand,
        TerrainMaterial::Ground => colours.ground,
        TerrainMaterial::Grass => colours.grass,
        TerrainMaterial::Path | TerrainMaterial::Stairs => colours.path,
        TerrainMaterial::Ice => colours.ice,
    }
}

/// The minimap, which starts with the kit's colours the first time it is shown.
#[derive(Debug, Default)]
pub(crate) struct MinimapView {
    map: Option<Minimap<MarkKind>>,
}

impl MinimapView {
    /// Redraws it around `centre` if it is due, and then returns it to have its marks set.
    pub(crate) fn update(
        &mut self,
        centre: WorldCoord,
        elapsed_ms: f64,
        colours: &MapColors,
        column: impl Fn(WorldCoord) -> Option<TerrainColumn>,
        snowy: impl Fn(WorldCoord) -> bool,
    ) -> Option<&mut Minimap<MarkKind>> {
        let map = self
            .map
            .get_or_insert_with(|| Minimap::with_config(config(colours)));
        map.update(centre, elapsed_ms, column, |column| {
            colour_of(column.surface, snowy(column.coord), colours)
        })
        .then_some(map)
    }

    /// The map, once it was shown.
    pub(crate) const fn map(&self) -> Option<&Minimap<MarkKind>> {
        self.map.as_ref()
    }
}

#[cfg(test)]
#[path = "minimap.test.rs"]
mod tests;
