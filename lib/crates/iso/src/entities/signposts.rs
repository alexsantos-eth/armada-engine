use crate::entities::blueprint::EntityCatalog;
use crate::entities::entity::Entity;
use crate::entities::placement::{PlacementContext, find_placement};
use crate::grid::{CellMap, SpatialIndex, WorldCoord, WorldRect};
use crate::settlements::{Gate, WorldSettlements};
use crate::terrain::TerrainColumn;

/// How far in along the road, and how far out from it, a post may move to find a free column.
const SEARCH_ALONG: i32 = 4;
const SEARCH_OUT: i32 = 2;

/// The gates of `settlements` whose post stands in `area`, whatever site each settlement is on.
fn gates_in(settlements: &WorldSettlements, area: WorldRect) -> Vec<Gate> {
    let spacing = settlements.config().spacing;
    let around = WorldRect {
        min_x: area.min_x - spacing,
        min_y: area.min_y - spacing,
        max_x: area.max_x + spacing,
        max_y: area.max_y + spacing,
    };
    let is_in = |post: WorldCoord| {
        (area.min_x..=area.max_x).contains(&post.x) && (area.min_y..=area.max_y).contains(&post.y)
    };
    let villages = settlements.settlements_in(around).into_iter();
    villages
        .flat_map(|village| village.gates())
        .filter(|gate| is_in(post_of(gate)))
        .collect()
}

/// Where the post of `gate` stands if it can: one step into the road from its end.
fn post_of(gate: &Gate) -> WorldCoord {
    WorldCoord {
        x: gate.at.x + gate.toward.x,
        y: gate.at.y + gate.toward.y,
    }
}

/// The blueprint whose arrow points along the step `toward`.
pub fn signpost_id(toward: WorldCoord) -> &'static str {
    match (toward.x.signum(), toward.y.signum()) {
        (1, _) => "signpost_px",
        (-1, _) => "signpost_mx",
        (_, 1) => "signpost_py",
        _ => "signpost_my",
    }
}

/// Raises the signposts of `settlements` that stand in `columns`; one that does not fit.
pub fn raise_signposts(
    columns: &[TerrainColumn],
    catalog: &EntityCatalog,
    placed: &mut SpatialIndex<Entity>,
    settlements: &WorldSettlements,
) -> Vec<Entity> {
    let Some(first) = columns.first() else {
        return Vec::new();
    };
    let area = columns.iter().fold(
        WorldRect {
            min_x: first.coord.x,
            min_y: first.coord.y,
            max_x: first.coord.x,
            max_y: first.coord.y,
        },
        |area, column| WorldRect {
            min_x: area.min_x.min(column.coord.x),
            min_y: area.min_y.min(column.coord.y),
            max_x: area.max_x.max(column.coord.x),
            max_y: area.max_y.max(column.coord.y),
        },
    );
    let mut columns_map = CellMap::new();
    for column in columns {
        let _ = columns_map.insert(column.coord, *column);
    }
    let mut gates = gates_in(settlements, area);
    gates.sort_by_key(|gate| (post_of(gate).y, post_of(gate).x));
    let mut raised = Vec::new();
    for gate in gates {
        let (post, toward) = (post_of(&gate), gate.toward);
        let id = signpost_id(toward);
        let Some(blueprint) = catalog.entities.iter().find(|blueprint| blueprint.id == id) else {
            continue;
        };
        let side = WorldCoord {
            x: toward.y.abs(),
            y: toward.x.abs(),
        };
        let spots = (0..=SEARCH_ALONG).flat_map(|along| {
            (0..=SEARCH_OUT).map(move |out| WorldCoord {
                x: post.x + toward.x * along + side.x * out,
                y: post.y + toward.y * along + side.y * out,
            })
        });
        for spot in spots {
            let mut context = PlacementContext::new(&columns_map, placed);
            let Some(placement) = find_placement(spot, blueprint, &mut context, 0) else {
                continue;
            };
            let entity = Entity::new(
                placement.anchor.x,
                placement.anchor.y,
                blueprint,
                placement.elevation,
            );
            if placed.insert(entity.clone(), &placement.footprint).is_ok() {
                raised.push(entity);
                break;
            }
        }
    }
    raised
}

#[cfg(test)]
#[path = "signposts.test.rs"]
mod tests;
