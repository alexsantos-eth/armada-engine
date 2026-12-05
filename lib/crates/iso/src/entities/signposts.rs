//! The signposts of the roads that run out of a settlement: a post with an arrow board beside the
//! road, pointing the way in.

use crate::entities::blueprint::EntityCatalog;
use crate::entities::entity::Entity;
use crate::entities::placement::{PlacementContext, find_placement};
use crate::grid::{CellMap, SpatialIndex, WorldCoord, WorldRect};
use crate::settlements::WorldSettlements;
use crate::terrain::TerrainColumn;

/// How far in along the road, and how far out from it, a post may move to find a free column.
const SEARCH_ALONG: i32 = 4;
const SEARCH_OUT: i32 = 2;

/// The blueprint whose arrow points along the step `toward`.
pub fn signpost_id(toward: WorldCoord) -> &'static str {
    match (toward.x.signum(), toward.y.signum()) {
        (1, _) => "signpost_px",
        (-1, _) => "signpost_mx",
        (_, 1) => "signpost_py",
        _ => "signpost_my",
    }
}

/// Raises the signposts of `settlements` that stand in `columns`; one that does not fit (water,
/// a tree, a building) is skipped. The way each one points comes from the road it stands beside.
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
    let mut posts = settlements.signposts_in(area);
    posts.sort_by_key(|post| (post.coord.y, post.coord.x));
    let mut raised = Vec::new();
    for post in posts {
        let id = signpost_id(post.toward);
        let Some(blueprint) = catalog.entities.iter().find(|blueprint| blueprint.id == id) else {
            continue;
        };
        // The verge is often taken by then: try the cells further in along the road and the next
        // one out from it, nearest first.
        let side = WorldCoord {
            x: post.toward.y.abs(),
            y: post.toward.x.abs(),
        };
        let spots = (0..=SEARCH_ALONG).flat_map(|along| {
            (0..=SEARCH_OUT).map(move |out| WorldCoord {
                x: post.coord.x + post.toward.x * along + side.x * out,
                y: post.coord.y + post.toward.y * along + side.y * out,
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
