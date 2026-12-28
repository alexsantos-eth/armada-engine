use super::arena::Combat;
use super::catalog::StructureKind;
use crate::grid::WorldCoord;

/// The four sides a fence joins its neighbours by, a bit each, as the model turns: its +x is -y here.
pub const JOINS: [(i32, i32); 4] = [(0, -1), (-1, 0), (0, 1), (1, 0)];
/// The bits of the two sides along the model's y, which is x here.
const MODEL_Y: u8 = 0b1010;
/// How many ways a fence joins its neighbours.
const WAYS: u8 = 16;

impl StructureKind {
    /// Whether it closes a perimeter: raiders do not cross it, and only break it when it is in their way.
    pub const fn bars(self) -> bool {
        matches!(self, Self::Fence | Self::Wall | Self::Gate)
    }
}

/// How something that bars the way stands: the sides it joins, whether one is a wall, whether it is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stand {
    /// The neighbours it joins, a bit for each of [`JOINS`].
    pub joins: u8,
    /// Whether a stone wall is one of them.
    pub stone: bool,
    /// Whether it is swung open.
    pub open: bool,
}

/// The blueprint of `kind` as it stands, from the one of its level: a fence by its joins, a gate by its axis.
pub fn stood_blueprint(kind: StructureKind, base: &str, stand: Stand) -> String {
    match kind {
        StructureKind::Fence | StructureKind::Wall if stand.joins != 0 => {
            format!("{base}_{}", stand.joins)
        }
        StructureKind::Gate => {
            let look = if stand.stone { 2 } else { 1 };
            let axis = if stand.joins & MODEL_Y != 0 && stand.joins & !MODEL_Y == 0 {
                "y"
            } else {
                "x"
            };
            let open = if stand.open { "_open" } else { "" };
            format!("gate_{look}_{axis}{open}")
        }
        _ => base.to_owned(),
    }
}

/// Whether `blueprint` is one a structure of `kind` stands as, from the one of its level.
pub fn stands_as(kind: StructureKind, base: &str, blueprint: &str) -> bool {
    match kind {
        StructureKind::Fence | StructureKind::Wall => {
            blueprint.strip_prefix(base).is_some_and(|rest| {
                rest.is_empty()
                    || rest
                        .strip_prefix('_')
                        .and_then(|joins| joins.parse::<u8>().ok())
                        .is_some_and(|joins| (1..WAYS).contains(&joins))
            })
        }
        StructureKind::Gate => blueprint.starts_with("gate_"),
        _ => blueprint == base,
    }
}

/// Every blueprint a structure of `kind` may stand as, from the one of its level.
pub fn stood_blueprints(kind: StructureKind, base: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let ways = if kind.bars() { WAYS } else { 1 };
    for joins in 0..ways {
        for (stone, open) in [(false, false), (false, true), (true, false), (true, true)] {
            let stand = Stand { joins, stone, open };
            let blueprint = stood_blueprint(kind, base, stand);
            if !all.contains(&blueprint) {
                all.push(blueprint);
            }
        }
    }
    all
}

impl Combat {
    /// How a fence, a wall or a gate on `cell` stands by its neighbours; shut.
    pub fn stand_on(&self, cell: WorldCoord) -> Stand {
        let mut stand = Stand::default();
        for (bit, (dx, dy)) in JOINS.into_iter().enumerate() {
            let beside = WorldCoord {
                x: cell.x + dx,
                y: cell.y + dy,
            };
            if let Some(kind) = self.structure_at(beside).map(|one| one.kind)
                && kind.bars()
            {
                stand.joins |= 1 << bit;
                stand.stone |= kind == StructureKind::Wall;
            }
        }
        stand
    }
}

#[cfg(test)]
#[path = "fences.test.rs"]
mod tests;
