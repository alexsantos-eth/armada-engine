use super::*;

#[test]
fn columns_are_filled_with_earth_or_water() {
    use TerrainMaterial::{Grass, Ground, Ice, Path, Sand, Stairs, Water};
    for material in [Sand, Ground, Grass, Path, Stairs, Ice] {
        assert_eq!(material.below(), Ground);
        assert_ne!(material.kind(), MaterialKind::Liquid);
    }
    assert_eq!((Water.below(), Water.kind()), (Water, MaterialKind::Liquid));
}

#[test]
fn nothing_stands_on_stairs_or_ice() {
    let bears = |material| <TerrainMaterial as Material>::bears_entities(material);
    assert!(!bears(TerrainMaterial::Stairs) && !bears(TerrainMaterial::Ice));
    assert!(bears(TerrainMaterial::Grass) && bears(TerrainMaterial::Path));
}

#[test]
fn only_ice_is_slippery() {
    assert_eq!(TerrainMaterial::Ice.grip(), 0.2);
    assert_eq!(TerrainMaterial::Grass.grip(), 1.0);
}

#[test]
fn saves_and_catalogs_name_materials_in_lowercase() {
    let name = serde_json::to_string(&TerrainMaterial::Grass).expect("it serialises");
    assert_eq!(name, "\"grass\"");
}
