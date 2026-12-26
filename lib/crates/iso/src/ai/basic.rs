use crate::ai::{NpcFlee, NpcGait, NpcHop, NpcKind};
use crate::grid::{CHUNK_SIZE, ChunkCoord, LocalCoord, WorldCoord, cell_key, to_world_coord};
use crate::npc::wander::{Npc, can_npc_stand};
use crate::player::{DustRandom, PlayerGround};
use crate::terrain::{TerrainMaterial, derive_seed, noise::lattice_at};
use crate::time::TICKS_PER_SECOND;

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
    /// Label of the stream that decides where it is born, apart from everybody else's.
    pub spawn_label: &'static str,
    /// Cells of a chunk that are tried as a home.
    pub spawn_tries: i32,
    /// The most of them one chunk gives birth to.
    pub per_chunk: usize,
    /// The share of the cells tried, on its ground, that do get one.
    pub chance: f64,
    /// Set on the id, so that it never shares one with another animal born on the same cell.
    pub id_bit: u64,
    /// Whether it is born only inside a settlement, on any dry ground, instead of on `surface`.
    pub village: bool,
    /// The fewest cells within [`WOODS_REACH`] of its home that must hold something tall and solid (a tree).
    pub woods: usize,
}

/// How far from a home, in cells along either axis, the cover of the woods is counted.
pub const WOODS_REACH: i32 = 3;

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
            step: SPEED / TICKS_PER_SECOND as f64,
            leash: LEASH,
            rest_ticks: REST_TICKS,
            stroll_cells: STROLL_CELLS,
            climbs: false,
            drops: true,
            sideways: true,
            turns_back: true,
            hop: None,
            flee: None,
        },
        body: (BODY_SIDE, BODY_HEIGHT),
        tints: &TINTS,
        scale_range: SCALE_RANGE,
        surface: TerrainMaterial::Sand,
        spawn_label: "npc-crab-spawn",
        spawn_tries: 48,
        per_chunk: PER_CHUNK,
        chance: 0.25,
        id_bit: ID_BIT,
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
            step: SPEED / TICKS_PER_SECOND as f64,
            leash: LEASH,
            rest_ticks: REST_TICKS,
            stroll_cells: STROLL_CELLS,
            climbs: false,
            drops: false,
            sideways: false,
            turns_back: true,
            hop: Some(HOP),
            flee: None,
        },
        body: (BODY_SIDE, BODY_HEIGHT),
        tints: &TINTS,
        scale_range: SCALE_RANGE,
        surface: TerrainMaterial::Grass,
        spawn_label: "npc-rabbit-spawn",
        spawn_tries: 48,
        per_chunk: PER_CHUNK,
        chance: 0.08,
        id_bit: ID_BIT,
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
        step: 2.2 / TICKS_PER_SECOND as f64,
        cells: 3,
        alert: false,
        lift: 0.0,
        delay: 0,
        vanish: false,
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
                step: SPEED / TICKS_PER_SECOND as f64,
                leash: LEASH,
                rest_ticks: REST_TICKS,
                stroll_cells: STROLL_CELLS,
                climbs: false,
                drops: true,
                sideways: false,
                turns_back: true,
                hop: None,
                flee: Some(FLEE),
            },
            body: (BODY_SIDE, BODY_HEIGHT),
            tints: &TINTS,
            scale_range: SCALE_RANGE,
            surface: TerrainMaterial::Grass,
            spawn_label,
            spawn_tries: 160,
            per_chunk: PER_CHUNK,
            chance: 0.12,
            id_bit,
            village: true,
            woods: 0,
        }
    }

    pub const CHICKEN: Animal = animal("npc-chicken-spawn", CHICKEN_ID_BIT);
    pub const HEN: Animal = animal("npc-hen-spawn", HEN_ID_BIT);
}

/// The meadow bird: it pecks about the grass, and takes wing the moment anybody comes near.
pub mod bird {
    use super::*;

    /// How fast it hops along, in columns per simulated second.
    pub const SPEED: f64 = 1.1;
    /// How many columns it strays from where it was born, along either axis.
    pub const LEASH: i32 = 6;
    /// The shortest and the longest rest between two hops, in ticks: it stands pecking.
    pub const REST_TICKS: (i32, i32) = (20, 120);
    /// The fewest and the most cells one hop-walk covers.
    pub const STROLL_CELLS: (i32, i32) = (1, 3);
    /// The scare: a player right next to it, walking or not, is watched for 1.2 s; then it climbs out of sight.
    pub const FLEE: NpcFlee = NpcFlee {
        radius: 1,
        step: 3.2 / TICKS_PER_SECOND as f64,
        cells: 8,
        alert: true,
        lift: 0.8,
        delay: 24,
        vanish: true,
    };
    /// Side of its square at its sheet's size, in blocks.
    pub const BODY_SIDE: f64 = 0.12;
    /// Height of its body at its sheet's size, in blocks.
    pub const BODY_HEIGHT: f64 = 0.25;
    /// The tints of its plumage: the sparrow brown as rendered, a darker one and a greyer one.
    pub const TINTS: [u32; 3] = [0xff_ff_ff, 0xd8_c0_a8, 0xc4_c8_d0];
    /// The smallest and the largest it is drawn, as a share of its sheet's size.
    pub const SCALE_RANGE: (f64, f64) = (1.0, 1.15);
    /// The most birds one chunk gives birth to.
    pub const PER_CHUNK: usize = 3;
    /// Set on a bird's id.
    pub const ID_BIT: u64 = 1 << 58;

    pub const ANIMAL: Animal = Animal {
        gait: NpcGait {
            step: SPEED / TICKS_PER_SECOND as f64,
            leash: LEASH,
            rest_ticks: REST_TICKS,
            stroll_cells: STROLL_CELLS,
            climbs: false,
            drops: false,
            sideways: false,
            turns_back: true,
            hop: None,
            flee: Some(FLEE),
        },
        body: (BODY_SIDE, BODY_HEIGHT),
        tints: &TINTS,
        scale_range: SCALE_RANGE,
        surface: TerrainMaterial::Grass,
        spawn_label: "npc-bird-spawn",
        spawn_tries: 64,
        per_chunk: PER_CHUNK,
        chance: 0.1,
        id_bit: ID_BIT,
        village: false,
        woods: 0,
    };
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
            step: SPEED / TICKS_PER_SECOND as f64,
            leash: LEASH,
            rest_ticks: REST_TICKS,
            stroll_cells: STROLL_CELLS,
            climbs: false,
            drops: true,
            sideways: false,
            turns_back: true,
            hop: None,
            flee: None,
        },
        body: (BODY_SIDE, BODY_HEIGHT),
        tints: &TINTS,
        scale_range: SCALE_RANGE,
        surface: TerrainMaterial::Grass,
        spawn_label: "npc-deer-spawn",
        spawn_tries: 96,
        per_chunk: PER_CHUNK,
        chance: 0.1,
        id_bit: ID_BIT,
        village: false,
        woods: WOODS,
    };
}

/// Whether enough trees stand within [`WOODS_REACH`] of `home` for an animal that needs `woods`.
fn in_woods<G: PlayerGround>(ground: &G, home: WorldCoord, woods: usize) -> bool {
    if woods == 0 {
        return true;
    }
    let mut trees = 0;
    for dx in -WOODS_REACH..=WOODS_REACH {
        for dy in -WOODS_REACH..=WOODS_REACH {
            let tall = ground
                .occupancy_at(home.x + dx, home.y + dy)
                .iter()
                .any(|obstacle| !obstacle.walkable && obstacle.height.is_some_and(|h| h >= 1.5));
            trees += usize::from(tall);
        }
    }
    trees >= woods
}

/// The animals of `kind` born in `chunk`: a few, on their ground.
pub fn spawn<G: PlayerGround>(
    seed: u64,
    chunk: ChunkCoord,
    ground: &G,
    kind: NpcKind,
    in_village: &dyn Fn(i32, i32) -> bool,
) -> Vec<Npc> {
    let animal = kind.animal();
    let stream = lattice_at(
        derive_seed(seed, animal.spawn_label),
        i64::from(chunk.cx),
        i64::from(chunk.cy),
    );
    let mut random = DustRandom::new(stream.to_bits());
    let mut born: Vec<Npc> = Vec::new();
    for _ in 0..animal.spawn_tries {
        if born.len() >= animal.per_chunk {
            break;
        }
        let side = f64::from(CHUNK_SIZE);
        let local = LocalCoord {
            lx: ((random.roll() * side) as i32).min(CHUNK_SIZE - 1),
            ly: ((random.roll() * side) as i32).min(CHUNK_SIZE - 1),
        };
        let chance = random.roll();
        let home = to_world_coord(chunk, local);
        if chance >= animal.chance || born.iter().any(|npc| npc.home == home) {
            continue;
        }
        let on_ground = if animal.village {
            in_village(home.x, home.y)
        } else {
            ground
                .column_at(home.x, home.y)
                .is_some_and(|column| column.surface == animal.surface)
        };
        if !on_ground || !in_woods(ground, home, animal.woods) || !can_npc_stand(ground, home, None)
        {
            continue;
        }
        let (Some(column), Ok(key)) = (ground.column_at(home.x, home.y), cell_key(home)) else {
            continue;
        };
        born.push(Npc::new(
            kind,
            key.as_u64() | animal.id_bit,
            home,
            column.elevation,
        ));
    }
    born
}

#[cfg(test)]
#[path = "basic.test.rs"]
mod tests;
