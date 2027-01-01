use iso_engine_core::creatures::Species;
pub use iso_engine_core::creatures::{
    FleeConfig as NpcFlee, HopConfig as NpcHop, LookRule as NpcLookRule, WanderConfig as NpcGait,
};
use serde::{Deserialize, Serialize};

/// Which logic drives an NPC: the value of the `npc` key of an entity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NpcLogic {
    /// A simple animal: wanders over level ground near home, never climbs nor takes stairs and turns back at a wall.
    #[default]
    Basic,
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
            _ => None,
        }
    }

    /// The logic that drives it.
    pub fn logic(self) -> NpcLogic {
        match self {
            NpcKind::Crab | NpcKind::Rabbit | NpcKind::Chicken | NpcKind::Hen | NpcKind::Deer => {
                NpcLogic::Basic
            }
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
        }
    }
}

impl Species for NpcKind {
    /// How it moves.
    fn wander(&self) -> NpcGait {
        self.animal().gait
    }

    /// Side and height of its body at scale one.
    fn body(&self) -> (f64, f64) {
        self.animal().body
    }

    /// The tints and the size range it is drawn with.
    fn looks(&self) -> NpcLookRule {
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
