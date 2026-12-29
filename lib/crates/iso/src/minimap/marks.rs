use crate::combat::StructureKind;
use crate::economy::MerchantKind;

/// What a mark on the minimap stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    Market,
    Smithy,
    /// The player's ship.
    Ship,
    /// A defence the player built that shoots, burns or slows.
    Tower,
}

impl From<MerchantKind> for MarkKind {
    fn from(kind: MerchantKind) -> Self {
        match kind {
            MerchantKind::Market => Self::Market,
            MerchantKind::Smithy => Self::Smithy,
        }
    }
}

impl MarkKind {
    /// The mark of a structure the player built, if it has one: the towers and totems.
    pub const fn of_structure(kind: StructureKind) -> Option<Self> {
        match kind {
            StructureKind::DartTower
            | StructureKind::BoulderTower
            | StructureKind::FlameTower
            | StructureKind::ResinTotem
            | StructureKind::AmberSpire => Some(Self::Tower),
            _ => None,
        }
    }
}

/// A building on the minimap, as columns from the map's centre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapMark {
    pub dx: i32,
    pub dy: i32,
    pub kind: MarkKind,
}

/// The buildings (their column and kind) that lie within `radius` columns of `centre`.
pub fn marks_around(
    centre: (i32, i32),
    radius: i32,
    buildings: impl IntoIterator<Item = ((i32, i32), MarkKind)>,
) -> Vec<MapMark> {
    buildings
        .into_iter()
        .map(|((x, y), kind)| MapMark {
            dx: x - centre.0,
            dy: y - centre.1,
            kind,
        })
        .filter(|mark| mark.dx * mark.dx + mark.dy * mark.dy <= radius * radius)
        .collect()
}

#[cfg(test)]
#[path = "marks.test.rs"]
mod tests;
