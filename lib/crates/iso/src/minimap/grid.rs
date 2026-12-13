use crate::terrain::{TerrainColumn, TerrainMaterial};

/// One cell of the minimap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapCell {
    /// Beyond the round edge of the map.
    Outside,
    /// Inside the map, in a chunk that was never discovered.
    Unseen,
    /// The top of a terrain column.
    Land {
        material: TerrainMaterial,
        elevation: i32,
    },
}

/// The cells within `radius` columns of a centre column, row by row. Screen right is world
/// `+x` and screen down is world `-y`, so a map turned a quarter-eighth anticlockwise is the
/// isometric view the game draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapGrid {
    radius: i32,
    cells: Vec<MapCell>,
}

impl MapGrid {
    /// Reads the columns around `centre` through `column`, which answers `None` for a column whose
    /// chunk was never discovered.
    pub fn sample(
        centre: (i32, i32),
        radius: i32,
        column: impl Fn(i32, i32) -> Option<TerrainColumn>,
    ) -> Self {
        let radius = radius.max(1);
        let side = 2 * radius + 1;
        let cells = (0..side * side)
            .map(|index| {
                let (u, v) = (index % side - radius, index / side - radius);
                if u * u + v * v > radius * radius {
                    return MapCell::Outside;
                }
                match column(centre.0 + u, centre.1 - v) {
                    Some(top) => MapCell::Land {
                        material: top.surface,
                        elevation: top.elevation,
                    },
                    None => MapCell::Unseen,
                }
            })
            .collect();
        Self { radius, cells }
    }

    /// Columns from the centre to the edge.
    pub fn radius(&self) -> i32 {
        self.radius
    }

    /// Cells along one side.
    pub fn side(&self) -> usize {
        (2 * self.radius + 1) as usize
    }

    /// The cells, row by row from the top.
    pub fn cells(&self) -> &[MapCell] {
        &self.cells
    }
}

#[cfg(test)]
#[path = "grid.test.rs"]
mod tests;
