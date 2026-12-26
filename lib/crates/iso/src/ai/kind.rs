use serde::{Deserialize, Serialize};

/// Which logic drives an NPC: the value of the `npc` key of an entity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NpcLogic {
    /// A simple animal: wanders over level ground near home, never climbs nor takes stairs and turns back at a wall.
    #[default]
    Basic,
}

/// How a logic moves: its pace, its leash, its rests and its strolls, and what ground it may take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NpcGait {
    /// Columns advanced per tick.
    pub step: f64,
    pub leash: i32,
    pub rest_ticks: (i32, i32),
    pub stroll_cells: (i32, i32),
    /// Whether it climbs a block one higher or takes a flight of stairs: only ground.
    pub climbs: bool,
    /// Whether it walks off a block onto ground one lower.
    pub drops: bool,
    /// Whether it walks sideways (faces across its way) instead of looking where it goes.
    pub sideways: bool,
    /// Whether it turns back when it runs into a wall, the water or its leash.
    pub turns_back: bool,
    /// The bigger hop it takes now and then over level ground, if it hops at all.
    pub hop: Option<NpcHop>,
    /// How it runs from a player who is running near it, if it is skittish at all.
    pub flee: Option<NpcFlee>,
}

/// A scare: the animal bolts from a running player within `radius` cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NpcFlee {
    /// How near the running player has to be, in cells along either axis.
    pub radius: i32,
    /// Columns advanced per tick while it bolts.
    pub step: f64,
    /// The most cells one bolt covers before it looks about again.
    pub cells: i32,
    /// Whether a player who only walks near it scares it too, not just one who runs.
    pub alert: bool,
    /// How high its feet go, in blocks, when it takes wing to bolt; `0` for an animal that runs.
    pub lift: f64,
    /// Ticks it stays put, watching the player, before it bolts.
    pub delay: i32,
    /// Whether it flies out of sight and is gone when the bolt ends.
    pub vanish: bool,
}

/// A hop off the ground over level ground, only for show: the step lands where a walk would.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NpcHop {
    /// The share of the steps over level ground it takes off on.
    pub chance: f64,
    /// How high its feet go at the top, in blocks.
    pub height: f64,
    /// How many hops make up one step: each covers that part of a cell.
    pub per_step: u32,
}

/// How one character looks: tints and size range of its logic.
#[derive(Clone, Copy, Debug)]
pub struct NpcLookRule {
    pub tints: &'static [u32],
    pub scale: (f64, f64),
}

/// Which animal an NPC is: the entity of the catalog that declares it, driven by its logic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NpcKind {
    /// The beach crab (`"crab"`), of the `basic` logic.
    Crab,
    /// The meadow rabbit (`"rabbit"`), of the `basic` logic.
    Rabbit,
    /// The white village chicken (`"chicken"`), of the `basic` logic.
    Chicken,
    /// The brown village hen (`"hen"`), of the `basic` logic.
    Hen,
    /// The stag of the woods (`"deer"`), of the `basic` logic.
    Deer,
    /// The meadow bird (`"bird"`), of the `basic` logic.
    Bird,
}

impl NpcKind {
    /// The animal the catalog entity `id` stands for, if the game knows one by that name.
    pub fn of_entity(id: &str) -> Option<Self> {
        match id {
            "crab" => Some(NpcKind::Crab),
            "rabbit" => Some(NpcKind::Rabbit),
            "chicken" => Some(NpcKind::Chicken),
            "hen" => Some(NpcKind::Hen),
            "deer" => Some(NpcKind::Deer),
            "bird" => Some(NpcKind::Bird),
            _ => None,
        }
    }

    /// The logic that drives it.
    pub fn logic(self) -> NpcLogic {
        match self {
            NpcKind::Crab
            | NpcKind::Rabbit
            | NpcKind::Chicken
            | NpcKind::Hen
            | NpcKind::Deer
            | NpcKind::Bird => NpcLogic::Basic,
        }
    }

    /// Everything that tells it from the other animals of its logic.
    pub fn animal(self) -> super::basic::Animal {
        match self {
            NpcKind::Crab => super::basic::crab::ANIMAL,
            NpcKind::Rabbit => super::basic::rabbit::ANIMAL,
            NpcKind::Chicken => super::basic::chicken::CHICKEN,
            NpcKind::Hen => super::basic::chicken::HEN,
            NpcKind::Deer => super::basic::deer::ANIMAL,
            NpcKind::Bird => super::basic::bird::ANIMAL,
        }
    }

    /// How it moves.
    pub fn gait(self) -> NpcGait {
        self.animal().gait
    }

    /// Side and height of its body at scale one.
    pub fn body_size(self) -> (f64, f64) {
        self.animal().body
    }

    /// The tints and the size range it is drawn with.
    pub fn look_rule(self) -> NpcLookRule {
        let animal = self.animal();
        NpcLookRule {
            tints: animal.tints,
            scale: animal.scale_range,
        }
    }
}

#[cfg(test)]
#[path = "kind.test.rs"]
mod tests;
