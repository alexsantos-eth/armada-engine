use iso_engine_core::terrain::{
    self as engine, LandSurfaces, Material, MaterialKind, RoadSurfaces,
};

/// The materials the land of Armada is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TerrainMaterial {
    /// Water, below the shore.
    Water,
    /// Sand, at the shore.
    Sand,
    /// Bare earth.
    Ground,
    /// Grass.
    Grass,
    /// A road.
    Path,
    /// A flight of steps carrying the road from the level below up to this block's own top.
    Stairs,
    /// A frozen lake in a snowy biome: walkable, and slippery underfoot.
    Ice,
}

impl TerrainMaterial {
    /// Whether anything may stand on a block of this material.
    pub fn bears_entities(self) -> bool {
        !matches!(self, Self::Stairs | Self::Ice)
    }
}

impl Material for TerrainMaterial {
    fn kind(self) -> MaterialKind {
        match self {
            Self::Water => MaterialKind::Liquid,
            Self::Path => MaterialKind::Road,
            Self::Stairs => MaterialKind::Stairs,
            Self::Sand | Self::Ground | Self::Grass | Self::Ice => MaterialKind::Solid,
        }
    }

    fn below(self) -> Self {
        match self {
            Self::Water => Self::Water,
            _ => Self::Ground,
        }
    }

    fn bears_entities(self) -> bool {
        Self::bears_entities(self)
    }

    fn grip(self) -> f64 {
        match self {
            Self::Ice => 0.2,
            _ => 1.0,
        }
    }
}

/// What the generator lays in each part of the landscape.
pub const LAND: LandSurfaces<TerrainMaterial> = LandSurfaces {
    water: TerrainMaterial::Water,
    shore: TerrainMaterial::Sand,
    bare: TerrainMaterial::Ground,
    cover: TerrainMaterial::Grass,
};

/// What roads are laid with.
pub const ROADS: RoadSurfaces<TerrainMaterial> = RoadSurfaces {
    road: TerrainMaterial::Path,
    stairs: TerrainMaterial::Stairs,
};

/// A column of the land.
pub type TerrainColumn = engine::TerrainColumn<TerrainMaterial>;

/// A block of a column.
pub type TerrainBlock = engine::TerrainBlock<TerrainMaterial>;

#[cfg(test)]
#[path = "material.test.rs"]
mod tests;
