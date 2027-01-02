use std::collections::HashMap;

use iso::assets::{InkBox, SpriteFrame};
use iso::terrain::TerrainMaterial::{Grass, Ground, Ice, Path, Sand, Stairs, Water};

use super::*;

/// The artwork of `source`, told from any other by the hash of its name.
fn art(source: &str) -> BlockArt {
    let name = source
        .bytes()
        .fold(7u32, |sum, byte| sum.wrapping_mul(31) ^ u32::from(byte));
    BlockArt {
        frame: SpriteFrame {
            x: name,
            y: 0,
            width: 32,
            height: 32,
        },
        ink: InkBox {
            x: -0.5,
            y: -1.0,
            width: 1.0,
            height: 1.25,
        },
    }
}

/// Columns around the origin, all on the same level unless they say otherwise.
struct Around(HashMap<(i32, i32), TerrainColumn>);

impl Around {
    fn new(columns: &[(i32, i32, i32, TerrainMaterial)]) -> Self {
        let column = |&(x, y, elevation, surface): &(i32, i32, i32, TerrainMaterial)| {
            let column = TerrainColumn::new(WorldCoord { x, y }, elevation, surface);
            ((x, y), column)
        };
        Self(columns.iter().map(column).collect())
    }

    /// What the top of the column at the origin is drawn with.
    fn top(
        &self,
        frames: &TerrainFrames,
        look: &TerrainLook,
    ) -> Option<BlockPick<TerrainMaterial>> {
        let column = self.0[&(0, 0)];
        let place = BlockPlace {
            world: self,
            column,
            material: column.surface,
            on_top: true,
        };
        DressedTerrain { frames, look }.pick(&place)
    }
}

impl BlockWorld for Around {
    type Material = TerrainMaterial;

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        self.0.get(&(cell.x, cell.y)).copied()
    }
}

/// A land without plants, tints nor snow.
fn bare() -> TerrainLook {
    TerrainLook::new(7, |_| None, None).0
}

fn every_block() -> TerrainFrames {
    let (frames, missing, missing_paths) = TerrainFrames::new(|source| Some(art(source)));
    assert!(missing.is_empty() && missing_paths.is_empty());
    frames
}

fn drawn(columns: &[(i32, i32, i32, TerrainMaterial)]) -> BlockPick<TerrainMaterial> {
    let pick = Around::new(columns).top(&every_block(), &bare());
    pick.expect("every material has a block")
}

#[test]
fn an_empty_atlas_lacks_every_material_and_every_path() {
    let (frames, missing, missing_paths) = TerrainFrames::new(|_| None);
    assert_eq!(missing, MATERIALS);
    assert_eq!(missing_paths, (0..16).collect::<Vec<u8>>());
    assert_eq!(Around::new(&[(0, 0, 0, Grass)]).top(&frames, &bare()), None);
}

#[test]
fn a_block_alone_is_the_plain_one() {
    for material in [Water, Sand, Ground, Grass, Ice] {
        let plain = art(terrain_sprite_source(material));
        assert_eq!(drawn(&[(0, 0, 0, material)]).art, plain);
    }
}

#[test]
fn land_gives_way_to_what_is_softer() {
    let edge = |host, other| drawn(&[(0, 0, 2, host), (1, 0, 2, other)]).art;
    assert_eq!(edge(Grass, Ground), art(GROUND_EDGE_BLOCK_SOURCES[2]));
    assert_eq!(edge(Grass, Sand), art(SAND_EDGE_BLOCK_SOURCES[2]));
    assert_eq!(edge(Ground, Sand), art(GROUND_SAND_EDGE_BLOCK_SOURCES[2]));
    assert_eq!(edge(Sand, Ground), art(terrain_sprite_source(Sand)));
}

#[test]
fn bare_earth_wins_a_tie_with_the_sand() {
    let pick = drawn(&[(0, 0, 2, Grass), (1, 0, 2, Sand), (-1, 0, 2, Ground)]);
    assert_eq!(pick.blend.map(|blend| blend.fringe), Some(Ground));
}

#[test]
fn a_path_joins_its_neighbours_with_earth_on_its_corners() {
    let pick = drawn(&[(0, 0, 2, Path), (0, 1, 2, Path), (1, 0, 2, Ground)]);
    assert_eq!(pick.art, art(path_sprite_source(2)));
    let patch = art(GROUND_EDGE_LAYER_BLOCK_SOURCES[2]);
    assert_eq!(pick.patch, Some((patch, Ground)));
}

#[test]
fn a_wide_road_tapers_to_a_narrow_one() {
    let square = [
        (0, 0, 2, Path),
        (1, 0, 2, Path),
        (0, 1, 2, Path),
        (1, 1, 2, Path),
    ];
    assert_eq!(drawn(&square).art, art(WIDE_PATH_BLOCK_SOURCES[3]));
    let joined = [&square[..], &[(-1, 0, 2, Path)]].concat();
    let taper = iso::assets::wide_taper_index(3, 4).expect("it is one of the tapers");
    assert_eq!(drawn(&joined).art, art(WIDE_TAPER_BLOCK_SOURCES[taper]));
}

#[test]
fn stairs_climb_away_from_the_path_below() {
    for (side, source) in STAIRS_BLOCK_SOURCES {
        let pick = drawn(&[(0, 0, 2, Stairs), (-side.x, -side.y, 1, Path)]);
        assert_eq!(pick.art, art(source));
    }
    let lost = drawn(&[(0, 0, 2, Stairs)]);
    assert_eq!(lost.art, art(terrain_sprite_source(Stairs)));
}

#[test]
fn what_is_under_the_top_is_plain() {
    let land = Around::new(&[(0, 0, 2, Grass), (1, 0, 2, Sand)]);
    let place = BlockPlace {
        world: &land,
        column: land.0[&(0, 0)],
        material: Ground,
        on_top: false,
    };
    let (frames, look) = (every_block(), bare());
    let dressed = DressedTerrain {
        frames: &frames,
        look: &look,
    };
    let pick = dressed.pick(&place).expect("it has a block");
    assert_eq!(pick, art(terrain_sprite_source(Ground)).into());
    assert_eq!(dressed.reach(), (1.0, 0.25));
    let cell = WorldCoord { x: 3, y: 4 };
    assert_eq!(dressed.tint(Grass, cell), look.tint(Grass, 3, 4));
}

#[test]
fn snow_covers_the_paths_and_the_edges_of_a_snowy_biome() {
    let biomes = crate::terrain::terrain_view_appearance::tests::shipped_biomes();
    let (look, _) = TerrainLook::new(7, |source| Some(art(source)), Some(&biomes));
    let (x, y) = (-4000..4000)
        .step_by(40)
        .flat_map(|x| (-4000..4000).step_by(40).map(move |y| (x, y)))
        .find(|&(x, y)| look.is_snowy(x, y) && look.is_snowy(x + 1, y))
        .expect("the world has snow");
    let picked = |frames: &TerrainFrames, own, other| {
        let land = Around::new(&[(x, y, 2, own), (x + 1, y, 2, other)]);
        let place = BlockPlace {
            world: &land,
            column: land.0[&(x, y)],
            material: own,
            on_top: true,
        };
        let look = &look;
        DressedTerrain { frames, look }.pick(&place).expect("drawn")
    };
    let frames = every_block();
    assert_eq!(
        picked(&frames, Path, Path),
        art(SNOW_PATH_BLOCK_SOURCES[1]).into()
    );
    assert_eq!(picked(&frames, Grass, Ground).blend, None);

    let (thawed, ..) = TerrainFrames::new(|source| (!source.contains("snow")).then(|| art(source)));
    assert_eq!(
        picked(&thawed, Path, Path),
        art(path_sprite_source(1)).into()
    );
}

#[test]
fn the_land_reads_the_world_of_the_frame() {
    let manager = ChunkManager::default();
    let water = WaterField::from_chunks(std::iter::empty(), []);
    let land = TerrainLand {
        manager: &manager,
        water: &water,
        shadows: None,
    };
    let cell = WorldCoord { x: 0, y: 0 };
    assert!(land.column_at(cell).is_none() && land.water_at(cell).is_none());
    assert!(land.shade_on_stairs(cell).is_none());
}
