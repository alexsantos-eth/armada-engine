use crate::ai::{NpcFlee, NpcGait, NpcHop, NpcKind};
use crate::grid::{ChunkCoord, ChunkGrid};
use crate::npc::Npc;
use crate::player::PlayerGround;
use crate::terrain::TerrainMaterial;
use iso_engine_core::creatures::{BirthRule, Cover};

/// Everything that tells one animal of the `basic` logic from another.
#[derive(Clone, Copy, Debug)]
pub struct Animal {
    pub gait: NpcGait,
    /// Side of its square and height of its body at its sheet's size, in blocks.
    pub body: (f64, f64),
    /// The tints of its coat, as `0xRRGGBB`; the first one is the artwork as rendered.
    pub tints: &'static [u32],
    /// The smallest and the largest it is drawn, as a share of its sheet's size.
    pub scale_range: (f64, f64),
    /// The ground it is born on.
    pub surface: TerrainMaterial,
    /// How many are born in a chunk, from which stream and with which bit on their ids.
    pub births: BirthRule,
    /// Whether it is born only inside a settlement, on any dry ground, instead of on `surface`.
    pub village: bool,
    /// The fewest cells around its home that must hold something tall and solid (a tree).
    pub woods: usize,
}

/// The beach crab.
pub mod crab {
    use super::*;

    /// How fast it scuttles, in columns per simulated second.
    pub const SPEED: f64 = 1.8;
    /// How many columns it strays from where it was born, along either axis.
    pub const LEASH: i32 = 4;
    /// The shortest and the longest rest between two scuttles, in ticks.
    pub const REST_TICKS: (i32, i32) = (20, 90);
    /// The fewest and the most cells one scuttle covers.
    pub const STROLL_CELLS: (i32, i32) = (1, 3);
    /// Side of its square at its sheet's size, in blocks: a low, wide shell.
    pub const BODY_SIDE: f64 = 0.24;
    /// Height of its body at its sheet's size, in blocks.
    pub const BODY_HEIGHT: f64 = 0.25;
    /// The tints of its shell: as rendered, a sun-bleached one and a deeper red.
    pub const TINTS: [u32; 3] = [0xff_ff_ff, 0xff_e4_cc, 0xe4_b4_ac];
    /// The smallest and the largest it is drawn, as a share of its sheet's size.
    pub const SCALE_RANGE: (f64, f64) = (0.8, 1.15);
    /// The most crabs one chunk gives birth to.
    pub const PER_CHUNK: usize = 3;
    /// Set on a crab's id.
    pub const ID_BIT: u64 = 1 << 63;

    pub const ANIMAL: Animal = Animal {
        gait: NpcGait {
            speed: SPEED,
            leash: LEASH,
            rest_ticks: REST_TICKS,
            stroll_cells: STROLL_CELLS,
            climbs: false,
            drops: true,
            sideways: true,
            turns_back: true,
            hop: None,
            flee: None,
            ..NpcGait::DEFAULT
        },
        body: (BODY_SIDE, BODY_HEIGHT),
        tints: &TINTS,
        scale_range: SCALE_RANGE,
        surface: TerrainMaterial::Sand,
        births: BirthRule {
            label: "npc-crab-spawn",
            tries: 48,
            per_chunk: PER_CHUNK,
            chance: 0.25,
            id_bits: ID_BIT,
            grid: ChunkGrid::DEFAULT,
        },
        village: false,
        woods: 0,
    };
}

/// The meadow rabbit.
pub mod rabbit {
    use super::*;

    /// How fast it hops along, in columns per simulated second.
    pub const SPEED: f64 = 1.6;
    /// How many columns it strays from where it was born, along either axis.
    pub const LEASH: i32 = 5;
    /// The shortest and the longest rest between two runs, in ticks: it sits about a while.
    pub const REST_TICKS: (i32, i32) = (30, 150);
    /// The fewest and the most cells one run covers.
    pub const STROLL_CELLS: (i32, i32) = (1, 4);
    /// The bigger hop: the share of level-ground steps it takes, and how high its feet go.
    pub const HOP: NpcHop = NpcHop {
        chance: 0.3,
        height: 0.2,
        per_step: 2,
    };
    /// Side of its square at its sheet's size, in blocks.
    pub const BODY_SIDE: f64 = 0.18;
    /// Height of its body at its sheet's size, in blocks (without the ears).
    pub const BODY_HEIGHT: f64 = 0.35;
    /// The tints of its coat: the pale fawn as rendered, a wild brown, a grey and a dark one.
    pub const TINTS: [u32; 4] = [0xff_ff_ff, 0xd6_b8_94, 0xbd_b8_b0, 0x9c_86_70];
    /// The smallest and the largest it is drawn, as a share of its sheet's size.
    pub const SCALE_RANGE: (f64, f64) = (0.85, 1.1);
    /// The most rabbits one chunk gives birth to.
    pub const PER_CHUNK: usize = 2;
    /// Set on a rabbit's id.
    pub const ID_BIT: u64 = 1 << 62;

    pub const ANIMAL: Animal = Animal {
        gait: NpcGait {
            speed: SPEED,
            leash: LEASH,
            rest_ticks: REST_TICKS,
            stroll_cells: STROLL_CELLS,
            climbs: false,
            drops: false,
            sideways: false,
            turns_back: true,
            hop: Some(HOP),
            flee: None,
            ..NpcGait::DEFAULT
        },
        body: (BODY_SIDE, BODY_HEIGHT),
        tints: &TINTS,
        scale_range: SCALE_RANGE,
        surface: TerrainMaterial::Grass,
        births: BirthRule {
            label: "npc-rabbit-spawn",
            tries: 48,
            per_chunk: PER_CHUNK,
            chance: 0.08,
            id_bits: ID_BIT,
            grid: ChunkGrid::DEFAULT,
        },
        village: false,
        woods: 0,
    };
}

/// The chicken and the hen of the villages.
pub mod chicken {
    use super::*;

    /// How fast it strolls, in columns per simulated second.
    pub const SPEED: f64 = 0.9;
    /// How many columns it strays from where it was born, along either axis.
    pub const LEASH: i32 = 5;
    /// The shortest and the longest rest between two strolls, in ticks: it stands pecking.
    pub const REST_TICKS: (i32, i32) = (40, 200);
    /// The fewest and the most cells one stroll covers.
    pub const STROLL_CELLS: (i32, i32) = (1, 3);
    /// The scare: a running player within 3 cells sends it off at 2.2 columns a second, 3 cells.
    pub const FLEE: NpcFlee = NpcFlee {
        radius: 3,
        speed: 2.2,
        cells: 3,
    };
    /// Side of its square at its sheet's size, in blocks.
    pub const BODY_SIDE: f64 = 0.16;
    /// Height of its body at its sheet's size, in blocks.
    pub const BODY_HEIGHT: f64 = 0.4;
    /// Each one is drawn as rendered: the white one and the brown one have a sheet of their own.
    pub const TINTS: [u32; 1] = [0xff_ff_ff];
    /// The smallest and the largest it is drawn, as a share of its sheet's size.
    pub const SCALE_RANGE: (f64, f64) = (1.1, 1.3);
    /// The most of each colour one chunk gives birth to.
    pub const PER_CHUNK: usize = 2;
    /// Set on a white chicken's id.
    pub const CHICKEN_ID_BIT: u64 = 1 << 61;
    /// Set on a brown hen's id.
    pub const HEN_ID_BIT: u64 = 1 << 60;

    pub(crate) const fn animal(spawn_label: &'static str, id_bit: u64) -> Animal {
        Animal {
            gait: NpcGait {
                speed: SPEED,
                leash: LEASH,
                rest_ticks: REST_TICKS,
                stroll_cells: STROLL_CELLS,
                climbs: false,
                drops: true,
                sideways: false,
                turns_back: true,
                hop: None,
                flee: Some(FLEE),
                ..NpcGait::DEFAULT
            },
            body: (BODY_SIDE, BODY_HEIGHT),
            tints: &TINTS,
            scale_range: SCALE_RANGE,
            surface: TerrainMaterial::Grass,
            births: BirthRule {
                label: spawn_label,
                tries: 160,
                per_chunk: PER_CHUNK,
                chance: 0.12,
                id_bits: id_bit,
                grid: ChunkGrid::DEFAULT,
            },
            village: true,
            woods: 0,
        }
    }

    pub const CHICKEN: Animal = animal("npc-chicken-spawn", CHICKEN_ID_BIT);
    pub const HEN: Animal = animal("npc-hen-spawn", HEN_ID_BIT);
}

/// The stag of the woods: it grazes in the open between the trees and bolts far, and early.
pub mod deer {
    use super::*;

    /// How fast it browses along, in columns per simulated second.
    pub const SPEED: f64 = 0.8;
    /// How many columns it strays from where it was born, along either axis.
    pub const LEASH: i32 = 8;
    /// The shortest and the longest rest between two strolls, in ticks: it stands grazing.
    pub const REST_TICKS: (i32, i32) = (50, 240);
    /// The fewest and the most cells one stroll covers.
    pub const STROLL_CELLS: (i32, i32) = (1, 3);
    /// Side of its square at its sheet's size, in blocks.
    pub const BODY_SIDE: f64 = 0.36;
    /// Height of its body at its sheet's size, in blocks (without the antlers).
    pub const BODY_HEIGHT: f64 = 1.0;
    /// It is drawn as rendered.
    pub const TINTS: [u32; 1] = [0xff_ff_ff];
    /// The smallest and the largest it is drawn, as a share of its sheet's size.
    pub const SCALE_RANGE: (f64, f64) = (1.8, 2.05);
    /// The most stags one chunk gives birth to.
    pub const PER_CHUNK: usize = 1;
    /// Set on a stag's id.
    pub const ID_BIT: u64 = 1 << 59;
    /// The trees that must stand within reach of its home: it lives in the woods.
    pub const WOODS: usize = 4;

    pub const ANIMAL: Animal = Animal {
        gait: NpcGait {
            speed: SPEED,
            leash: LEASH,
            rest_ticks: REST_TICKS,
            stroll_cells: STROLL_CELLS,
            climbs: false,
            drops: true,
            sideways: false,
            turns_back: true,
            hop: None,
            flee: None,
            ..NpcGait::DEFAULT
        },
        body: (BODY_SIDE, BODY_HEIGHT),
        tints: &TINTS,
        scale_range: SCALE_RANGE,
        surface: TerrainMaterial::Grass,
        births: BirthRule {
            label: "npc-deer-spawn",
            tries: 96,
            per_chunk: PER_CHUNK,
            chance: 0.1,
            id_bits: ID_BIT,
            grid: ChunkGrid::DEFAULT,
        },
        village: false,
        woods: WOODS,
    };
}

/// The animals of `kind` born in `chunk`: a few, on their ground.
pub fn spawn<G: PlayerGround<TerrainMaterial>>(
    seed: u64,
    chunk: ChunkCoord,
    ground: &G,
    kind: NpcKind,
    in_village: &dyn Fn(i32, i32) -> bool,
) -> Vec<Npc> {
    let animal = kind.animal();
    let woods = Cover {
        cells: animal.woods,
        ..Cover::DEFAULT
    };
    animal
        .births
        .births(seed, chunk, ground, kind, |home, column| {
            let at_home = if animal.village {
                in_village(home.x, home.y)
            } else {
                column.surface == animal.surface
            };
            at_home && woods.stands_around(ground, home)
        })
}

#[cfg(test)]
#[path = "basic.test.rs"]
pub(crate) mod tests;
