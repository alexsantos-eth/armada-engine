use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use super::catalog::{LayoutRules, SettlementCatalog, ZoneProfile, ZoneRole};
use crate::grid::{WorldCoord, WorldRect};
use crate::terrain::{TerrainGenerator, TerrainMaterial, derive_seed, noise::lattice_at};

/// Rings of candidate sites around the origin that the spawn looks through for a settlement.
pub const SPAWN_SITE_RINGS: i32 = 6;
/// Columns the spawn stands in from the outer end of a road, so the first houses are in view.
const SPAWN_INWARD: i32 = 4;
/// Label for the stream that decides which candidate site hosts a settlement.
const SITE_LABEL: &str = "settlements-site";
/// Label for the stream that jitters a settlement off its site, along x.
const JITTER_X_LABEL: &str = "settlements-jitter-x";
/// Label for the stream that jitters a settlement off its site, along y.
const JITTER_Y_LABEL: &str = "settlements-jitter-y";
/// Label for the stream that sizes a settlement's grid, one lattice point per axis.
const SIZE_LABEL: &str = "settlements-size";
/// Label for the stream that trims the grid's corners.
const TRIM_LABEL: &str = "settlements-trim";
/// Label for the stream that decides whether a block on the camera's side is a park.
const FRONT_LABEL: &str = "settlements-front";
/// Label for the stream that deals a zone to every block.
const DEAL_LABEL: &str = "settlements-deal";
/// Label for the stream that counts the lots of a block and shuffles its slots.
const LOTS_LABEL: &str = "settlements-lots";
/// Columns along each axis of the plot a house block lays out: a building and its garden.
const PLOT_SPAN: i32 = 2;
/// Label for the stream that bends a block out of the plain square.
const SHAPE_LABEL: &str = "settlements-shape";
/// Label for the stream that places the road junctions and bends the roads between sites.
const ROAD_LABEL: &str = "settlements-road";
/// One building plot: the low corner of its columns, the zone that raises it and the low corner of its block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lot {
    /// The low corner of the plot: the column of a one-column lot, the front one of a 2×2 plot.
    pub anchor: WorldCoord,
    /// Columns the plot spans along each axis: 1 in a park, 2 everywhere else.
    pub span: i32,
    /// The zone whose lot weights choose the building.
    pub zone: usize,
    /// The low corner of the block the lot belongs to.
    pub block: WorldCoord,
    /// The blueprint it has to raise, by its place in the catalog: one of what no settlement lacks.
    pub must: Option<usize>,
}

/// A waymark beside one of the roads running out of a settlement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signpost {
    /// The column the post stands on, just off the road.
    pub coord: WorldCoord,
    /// The unit step towards the settlement: one of `(±1, 0)` or `(0, ±1)`.
    pub toward: WorldCoord,
}

/// The outline of one block of the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockShape {
    /// The plain square.
    Square,
    /// The square less one corner square of half its side, handed to the street; `high_x`.
    Notched {
        /// Whether the notch is on the high `x` side.
        high_x: bool,
        /// Whether the notch is on the high `y` side.
        high_y: bool,
    },
    /// The square less one whole side row, handed to the street.
    Shrunk {
        /// Whether the row lost is a column of fixed `x`.
        along_x: bool,
        /// Whether it is on the high side.
        high: bool,
    },
    /// The square plus the street towards its `+x` neighbour, which joins it as one block.
    MergedX,
    /// The square plus the street towards its `+y` neighbour, which joins it as one block.
    MergedY,
    /// The square cut in two by an alley through its middle: a column of fixed `x` when `along_x`, else a row.
    Split {
        /// Whether the alley is a column of fixed `x`.
        along_x: bool,
    },
}

/// Where one column falls along one axis of the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    /// On the street line that runs before block `line` (line `cols` closes the grid).
    Street(i32),
    /// Inside block `index`, at `offset` columns from its low side.
    Block(i32, i32),
}

/// One settlement of the world: a grid of square blocks cut by streets, each block dealt a zone.
#[derive(Clone, Debug, PartialEq)]
pub struct Settlement {
    /// The column at the middle of the grid.
    pub center: WorldCoord,
    origin: WorldCoord,
    cols: i32,
    rows: i32,
    layout: LayoutRules,
    blocks: Vec<Option<usize>>,
    shapes: Vec<BlockShape>,
    lots: Vec<Lot>,
    exits: [i32; 4],
    edge: usize,
    street: usize,
    verge: Option<usize>,
}

impl Settlement {
    /// Blocks along x.
    pub fn cols(&self) -> i32 {
        self.cols
    }

    /// Blocks along y.
    pub fn rows(&self) -> i32 {
        self.rows
    }

    /// The grid with its outer streets, margins excluded.
    pub fn bounds(&self) -> WorldRect {
        let street = self.layout.street;
        let pitch = self.layout.pitch();
        WorldRect {
            min_x: self.origin.x - street,
            min_y: self.origin.y - street,
            max_x: self.origin.x + self.cols * pitch - 1,
            max_y: self.origin.y + self.rows * pitch - 1,
        }
    }

    /// The outer end of each road running out of the settlement, in the order west, east, north, south.
    pub fn gates(&self) -> [WorldCoord; 4] {
        let pitch = self.layout.pitch();
        let reach = self.layout.exit;
        let bounds = self.bounds();
        let [low_x, high_x, low_y, high_y] = self.exits;
        let at = |x: i32, y: i32| WorldCoord { x, y };
        [
            at(bounds.min_x - reach, self.origin.y + low_x * pitch),
            at(bounds.max_x + reach, self.origin.y + high_x * pitch),
            at(self.origin.x + low_y * pitch, bounds.min_y - reach),
            at(self.origin.x + high_y * pitch, bounds.max_y + reach),
        ]
    }

    /// One signpost at the outer end of each road running out of the settlement, on the verge of the road.
    pub fn signposts(&self) -> Vec<Signpost> {
        let pitch = self.layout.pitch();
        let reach = self.layout.exit;
        let bounds = self.bounds();
        let lane = |origin: i32, line: i32| origin + line * pitch;
        let [low_x, high_x, low_y, high_y] = self.exits;
        let step = |x: i32, y: i32| WorldCoord { x, y };
        vec![
            Signpost {
                coord: step(bounds.min_x - reach + 1, lane(self.origin.y, low_x)),
                toward: step(1, 0),
            },
            Signpost {
                coord: step(bounds.max_x + reach - 1, lane(self.origin.y, high_x)),
                toward: step(-1, 0),
            },
            Signpost {
                coord: step(lane(self.origin.x, low_y), bounds.min_y - reach + 1),
                toward: step(0, 1),
            },
            Signpost {
                coord: step(lane(self.origin.x, high_y), bounds.max_y + reach - 1),
                toward: step(0, -1),
            },
        ]
    }

    /// The columns of block `(i, j)`, streets excluded.
    pub fn block_rect(&self, i: i32, j: i32) -> WorldRect {
        let pitch = self.layout.pitch();
        let min_x = self.origin.x + i * pitch;
        let min_y = self.origin.y + j * pitch;
        WorldRect {
            min_x,
            min_y,
            max_x: min_x + self.layout.block - 1,
            max_y: min_y + self.layout.block - 1,
        }
    }

    /// The zone dealt to block `(i, j)`, or `None` when it was trimmed or lies off the grid.
    pub fn block_zone(&self, i: i32, j: i32) -> Option<usize> {
        if i < 0 || j < 0 || i >= self.cols || j >= self.rows {
            return None;
        }
        self.blocks[(j * self.cols + i) as usize]
    }

    /// The outline of block `(i, j)`; a block off the grid or trimmed away is square.
    pub fn block_shape(&self, i: i32, j: i32) -> BlockShape {
        if i < 0 || j < 0 || i >= self.cols || j >= self.rows {
            return BlockShape::Square;
        }
        self.shapes[(j * self.cols + i) as usize]
    }

    /// Whether the cell at `(dx, dy)` from the low corner of block `(i, j)` was handed.
    fn is_carved(&self, i: i32, j: i32, dx: i32, dy: i32) -> bool {
        let last = self.layout.block - 1;
        let half = self.layout.block / 2;
        match self.block_shape(i, j) {
            BlockShape::Notched { high_x, high_y } => {
                let near_x = if high_x { last - dx } else { dx };
                let near_y = if high_y { last - dy } else { dy };
                near_x < half && near_y < half
            }
            BlockShape::Shrunk { along_x, high } => {
                let at = if along_x { dx } else { dy };
                at == if high { last } else { 0 }
            }
            BlockShape::Split { along_x } => (if along_x { dx } else { dy }) == half,
            _ => false,
        }
    }

    /// The building plots of this settlement, block by block.
    pub fn lots(&self) -> &[Lot] {
        &self.lots
    }

    /// Whether a lot of its own is kept for each of `musts`.
    pub fn has_musts(&self, musts: &[usize]) -> bool {
        musts
            .iter()
            .all(|must| self.lots.iter().any(|lot| lot.must == Some(*must)))
    }

    /// The index of the zone owning column `(x, y)`, or `None` when it lies outside the settlement.
    pub fn zone_at(&self, x: i32, y: i32) -> Option<usize> {
        let zone = self.base_zone_at(x, y)?;
        let Some(verge) = self.verge else {
            return Some(zone);
        };
        if zone == self.street || zone == self.edge {
            return Some(zone);
        }
        let street = Some(self.street);
        if self.base_zone_at(x + 1, y) == street || self.base_zone_at(x, y + 1) == street {
            Some(verge)
        } else {
            Some(zone)
        }
    }

    /// The zone of column `(x, y)`, or `None` when it lies outside the settlement.
    fn base_zone_at(&self, x: i32, y: i32) -> Option<usize> {
        let lane = self.lane_at(x, y)?;
        let bounds = self.bounds();
        let inside =
            x >= bounds.min_x && x <= bounds.max_x && y >= bounds.min_y && y <= bounds.max_y;
        if !inside {
            return Some(lane);
        }
        if self.is_paved(x, y) {
            Some(self.street)
        } else if lane == self.street {
            Some(self.edge)
        } else {
            Some(lane)
        }
    }

    /// Whether the cell inside the grid belongs to the paved network: the ring around the middle block.
    fn is_paved(&self, x: i32, y: i32) -> bool {
        let rank = |axis: Axis| match axis {
            Axis::Street(i) => (2 * i, true),
            Axis::Block(i, _) => (2 * i + 1, false),
        };
        let (px, on_x) = rank(self.axis(x, self.origin.x));
        let (py, on_y) = rank(self.axis(y, self.origin.y));
        let (ci, cj) = (self.cols / 2, self.rows / 2);
        let line_x = |i: i32| on_x && px == 2 * i;
        let line_y = |j: i32| on_y && py == 2 * j;
        let ring_x = (2 * ci..=2 * ci + 2).contains(&px);
        let ring_y = (2 * cj..=2 * cj + 2).contains(&py);
        (ring_x && (line_y(cj) || line_y(cj + 1)))
            || (ring_y && (line_x(ci) || line_x(ci + 1)))
            || (line_y(cj) && px < 2 * ci)
            || (line_y(cj + 1) && px > 2 * ci + 2)
            || (line_x(ci) && py < 2 * cj)
            || (line_x(ci + 1) && py > 2 * cj + 2)
    }

    /// Whether `(x, y)` is on the settlement's main road: the straight arm that runs west out of the roundabout.
    fn on_main_road(&self, x: i32, y: i32) -> bool {
        if self.base_zone_at(x, y) != Some(self.street) {
            return false;
        }
        let (ci, cj) = (self.cols / 2, self.rows / 2);
        let bounds = self.bounds();
        let rank_x = match self.axis(x, self.origin.x) {
            Axis::Street(i) => 2 * i,
            Axis::Block(i, _) => 2 * i + 1,
        };
        let on_line = |line: i32| self.axis(y, self.origin.y) == Axis::Street(line);
        (on_line(cj) && (x < bounds.min_x || rank_x < 2 * ci))
            || (on_line(cj + 1) && (x > bounds.max_x || rank_x > 2 * ci + 2))
    }

    /// Whether `(x, y)` is the column the main road takes from its verge: the one on its low `y` side.
    pub fn is_widening(&self, x: i32, y: i32) -> bool {
        self.base_zone_at(x, y) != Some(self.street)
            && self.on_main_road(x, y + 1)
            && self
                .base_zone_at(x, y)
                .is_none_or(|zone| zone != self.zone_of_center())
    }

    /// The zone dealt to the middle block, or `usize::MAX` when it was not dealt.
    fn zone_of_center(&self) -> usize {
        self.block_zone(self.cols / 2, self.rows / 2)
            .unwrap_or(usize::MAX)
    }

    /// The zone of column `(x, y)` before the unpaved lanes are handed back to the edge.
    fn lane_at(&self, x: i32, y: i32) -> Option<usize> {
        let bounds = self.bounds();
        let inside =
            x >= bounds.min_x && x <= bounds.max_x && y >= bounds.min_y && y <= bounds.max_y;
        if inside {
            let kept = |i: i32, j: i32| self.block_zone(i, j).is_some();
            return match (self.axis(x, self.origin.x), self.axis(y, self.origin.y)) {
                (Axis::Block(i, dx), Axis::Block(j, dy)) => match self.block_zone(i, j) {
                    Some(_) if self.is_carved(i, j, dx, dy) => Some(self.street),
                    Some(zone) => Some(zone),
                    None => Some(self.edge),
                },
                (Axis::Street(i), Axis::Block(j, _))
                    if self.block_shape(i - 1, j) == BlockShape::MergedX =>
                {
                    self.block_zone(i - 1, j)
                }
                (Axis::Block(i, _), Axis::Street(j))
                    if self.block_shape(i, j - 1) == BlockShape::MergedY =>
                {
                    self.block_zone(i, j - 1)
                }
                (Axis::Street(i), Axis::Block(j, _)) => {
                    Some(self.street_or_edge(kept(i - 1, j) || kept(i, j)))
                }
                (Axis::Block(i, _), Axis::Street(j)) => {
                    Some(self.street_or_edge(kept(i, j - 1) || kept(i, j)))
                }
                (Axis::Street(i), Axis::Street(j)) => Some(self.street_or_edge(
                    kept(i - 1, j - 1) || kept(i, j - 1) || kept(i - 1, j) || kept(i, j),
                )),
            };
        }
        if self.is_exit(x, y, bounds) {
            return Some(self.street);
        }
        let band = self.layout.edge;
        let near = x >= bounds.min_x - band
            && x <= bounds.max_x + band
            && y >= bounds.min_y - band
            && y <= bounds.max_y + band;
        near.then_some(self.edge)
    }

    fn street_or_edge(&self, street: bool) -> usize {
        if street { self.street } else { self.edge }
    }

    /// Where `value` falls along an axis whose first block starts at `origin`.
    fn axis(&self, value: i32, origin: i32) -> Axis {
        let street = self.layout.street;
        let shifted = value - origin + street;
        let index = shifted.div_euclid(self.layout.pitch());
        let offset = shifted.rem_euclid(self.layout.pitch());
        if offset < street {
            Axis::Street(index)
        } else {
            Axis::Block(index, offset - street)
        }
    }

    /// Whether `(x, y)`, outside the grid, lies on one of the four streets running into the wild.
    fn is_exit(&self, x: i32, y: i32, bounds: WorldRect) -> bool {
        let reach = self.layout.exit;
        let on_line =
            |value: i32, origin: i32, line: i32| self.axis(value, origin) == Axis::Street(line);
        let [low_x, high_x, low_y, high_y] = self.exits;
        let across_y = y >= bounds.min_y && y <= bounds.max_y;
        let across_x = x >= bounds.min_x && x <= bounds.max_x;
        (across_y
            && x < bounds.min_x
            && x >= bounds.min_x - reach
            && on_line(y, self.origin.y, low_x))
            || (across_y
                && x > bounds.max_x
                && x <= bounds.max_x + reach
                && on_line(y, self.origin.y, high_x))
            || (across_x
                && y < bounds.min_y
                && y >= bounds.min_y - reach
                && on_line(x, self.origin.x, low_y))
            || (across_x
                && y > bounds.max_y
                && y <= bounds.max_y + reach
                && on_line(x, self.origin.x, high_y))
    }
}

/// The settlement of each candidate site already looked at, or `None` where the site hosts none.
type RaisedSites = HashMap<(i32, i32), Option<Arc<Settlement>>>;

/// The settlements of a world: the field that lays them down and the blocks inside each one.
#[derive(Clone, Debug)]
pub struct WorldSettlements {
    catalog: SettlementCatalog,
    site: u64,
    jitter_x: u64,
    jitter_y: u64,
    size: u64,
    trim: u64,
    front: u64,
    deal: u64,
    lots: u64,
    shape: u64,
    pub(super) road: u64,
    ground: Option<TerrainGenerator>,
    gate: OnceLock<Option<WorldCoord>>,
    /// Every site resolved so far, shared by the clones the placement threads take.
    raised: Arc<Mutex<RaisedSites>>,
}

impl WorldSettlements {
    /// Builds the settlement field for `catalog` in the world of `seed`.
    pub fn new(seed: u64, catalog: &SettlementCatalog) -> Self {
        Self {
            catalog: catalog.clone(),
            site: derive_seed(seed, SITE_LABEL),
            jitter_x: derive_seed(seed, JITTER_X_LABEL),
            jitter_y: derive_seed(seed, JITTER_Y_LABEL),
            size: derive_seed(seed, SIZE_LABEL),
            trim: derive_seed(seed, TRIM_LABEL),
            front: derive_seed(seed, FRONT_LABEL),
            deal: derive_seed(seed, DEAL_LABEL),
            lots: derive_seed(seed, LOTS_LABEL),
            shape: derive_seed(seed, SHAPE_LABEL),
            road: derive_seed(seed, ROAD_LABEL),
            ground: None,
            gate: OnceLock::new(),
            raised: Arc::default(),
        }
    }

    /// The same field laid over the terrain `generator` raises.
    pub fn on_ground(mut self, generator: TerrainGenerator) -> Self {
        self.ground = Some(generator);
        self.gate = OnceLock::new();
        self.raised = Arc::default();
        self
    }

    /// A column on a road of the settlement nearest the origin that has all it must, where a new player stands.
    pub fn spawn_gate(&self) -> Option<WorldCoord> {
        *self.gate.get_or_init(|| {
            let distance = |gate: &WorldCoord| i64::from(gate.x).pow(2) + i64::from(gate.y).pow(2);
            let mut best: Option<WorldCoord> = None;
            for ring in 0..=SPAWN_SITE_RINGS {
                for site_x in -ring..=ring {
                    for site_y in -ring..=ring {
                        if site_x.abs().max(site_y.abs()) != ring {
                            continue;
                        }
                        let Some(settlement) = self
                            .settlement_of_site(site_x, site_y)
                            .filter(|settlement| settlement.has_musts(&self.catalog.musts))
                        else {
                            continue;
                        };
                        let inward = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                        for (gate, (dx, dy)) in settlement.gates().into_iter().zip(inward) {
                            let gate = WorldCoord {
                                x: gate.x + dx * SPAWN_INWARD,
                                y: gate.y + dy * SPAWN_INWARD,
                            };
                            let nearer = best.is_none_or(|held| {
                                (distance(&gate), gate.x, gate.y)
                                    < (distance(&held), held.x, held.y)
                            });
                            if nearer {
                                best = Some(gate);
                            }
                        }
                    }
                }
                if best.is_some() {
                    break;
                }
            }
            best
        })
    }

    /// The content this field was built from.
    pub fn catalog(&self) -> &SettlementCatalog {
        &self.catalog
    }

    /// The settlement covering column `(x, y)`, or `None` out in the wild.
    pub fn settlement_at(&self, x: i32, y: i32) -> Option<Settlement> {
        self.settlement_reaching(x, y)
            .filter(|settlement| settlement.zone_at(x, y).is_some())
            .map(|settlement| Settlement::clone(&settlement))
    }

    /// The index of the zone owning column `(x, y)`, or `None` out in the wild.
    pub fn zone_at(&self, x: i32, y: i32) -> Option<usize> {
        self.settlement_reaching(x, y)
            .and_then(|settlement| settlement.zone_at(x, y))
    }

    /// The settlement of the site of `(x, y)` when the column falls within its grid and margins.
    fn settlement_reaching(&self, x: i32, y: i32) -> Option<Arc<Settlement>> {
        let spacing = self.catalog.spacing;
        let (site_x, site_y) = (x.div_euclid(spacing), y.div_euclid(spacing));
        let (origin, cols, rows) = self.frame_of_site(site_x, site_y)?;
        let layout = self.catalog.layout;
        let margin = layout.margin();
        let reach_x = origin.x - layout.street - margin..origin.x + cols * layout.pitch() + margin;
        let reach_y = origin.y - layout.street - margin..origin.y + rows * layout.pitch() + margin;
        if !reach_x.contains(&x) || !reach_y.contains(&y) {
            return None;
        }
        self.settlement_of_site(site_x, site_y)
    }

    /// The id of the zone owning column `(x, y)`, or `None` out in the wild.
    pub fn zone_id_at(&self, x: i32, y: i32) -> Option<&str> {
        self.zone_at(x, y)
            .map(|zone| self.catalog.zones[zone].id.as_str())
    }

    /// The zone of every column of `coords`, in the same order.
    pub fn zones_over(&self, coords: &[WorldCoord]) -> Vec<Option<usize>> {
        let mut sites: RaisedSites = HashMap::new();
        let spacing = self.catalog.spacing;
        coords
            .iter()
            .map(|coord| {
                let key = (coord.x.div_euclid(spacing), coord.y.div_euclid(spacing));
                sites
                    .entry(key)
                    .or_insert_with(|| self.settlement_of_site(key.0, key.1))
                    .as_ref()
                    .and_then(|settlement| settlement.zone_at(coord.x, coord.y))
            })
            .collect()
    }

    /// Whether each column of `coords` is a street or an exit, in the same order.
    pub fn streets_over(&self, coords: &[WorldCoord]) -> Vec<bool> {
        let street = Some(self.catalog.zone_of(ZoneRole::Street));
        self.zones_over(coords)
            .into_iter()
            .map(|zone| zone == street)
            .collect()
    }

    /// Whether each column of `coords` is a column the main road of its settlement takes from the verge beside it.
    pub fn widenings_over(&self, coords: &[WorldCoord]) -> Vec<bool> {
        let mut sites: RaisedSites = HashMap::new();
        let spacing = self.catalog.spacing;
        coords
            .iter()
            .map(|coord| {
                let key = (coord.x.div_euclid(spacing), coord.y.div_euclid(spacing));
                sites
                    .entry(key)
                    .or_insert_with(|| self.settlement_of_site(key.0, key.1))
                    .as_ref()
                    .is_some_and(|settlement| settlement.is_widening(coord.x, coord.y))
            })
            .collect()
    }

    /// Whether each column of `coords` lies inside a block that stands.
    pub fn blocks_over(&self, coords: &[WorldCoord]) -> Vec<bool> {
        self.zones_over(coords)
            .into_iter()
            .map(|zone| {
                zone.is_some_and(|zone| {
                    matches!(
                        self.catalog.zones[zone].role,
                        ZoneRole::Center | ZoneRole::Residential | ZoneRole::Park | ZoneRole::Verge
                    )
                })
            })
            .collect()
    }

    /// Every lot whose anchor falls inside `area`, settlement by settlement in site order.
    pub fn lots_in(&self, area: WorldRect) -> Vec<Lot> {
        let spacing = self.catalog.spacing;
        let mut lots = Vec::new();
        for site_y in area.min_y.div_euclid(spacing)..=area.max_y.div_euclid(spacing) {
            for site_x in area.min_x.div_euclid(spacing)..=area.max_x.div_euclid(spacing) {
                let Some(settlement) = self.settlement_of_site(site_x, site_y) else {
                    continue;
                };
                lots.extend(settlement.lots.iter().copied().filter(|lot| {
                    lot.anchor.x >= area.min_x
                        && lot.anchor.x <= area.max_x
                        && lot.anchor.y >= area.min_y
                        && lot.anchor.y <= area.max_y
                }));
            }
        }
        lots
    }

    /// Every signpost of the settlements whose sites touch `area`, kept when it stands inside it.
    pub fn signposts_in(&self, area: WorldRect) -> Vec<Signpost> {
        let spacing = self.catalog.spacing;
        let mut posts = Vec::new();
        for site_y in (area.min_y.div_euclid(spacing) - 1)..=(area.max_y.div_euclid(spacing) + 1) {
            for site_x in
                (area.min_x.div_euclid(spacing) - 1)..=(area.max_x.div_euclid(spacing) + 1)
            {
                let Some(settlement) = self.settlement_of_site(site_x, site_y) else {
                    continue;
                };
                posts.extend(settlement.signposts().into_iter().filter(|post| {
                    post.coord.x >= area.min_x
                        && post.coord.x <= area.max_x
                        && post.coord.y >= area.min_y
                        && post.coord.y <= area.max_y
                }));
            }
        }
        posts
    }

    /// What grows on column `(x, y)`: its zone's profile, or the wilderness profile outside.
    pub fn profile_at(&self, x: i32, y: i32) -> &ZoneProfile {
        self.profile_of(self.zone_at(x, y))
    }

    /// What an already resolved zone grows; `None` is the wilderness outside every settlement.
    pub fn profile_of(&self, zone: Option<usize>) -> &ZoneProfile {
        match zone {
            Some(zone) => &self.catalog.zones[zone].profile,
            None => &self.catalog.wilderness,
        }
    }

    /// How thickly an already resolved zone grows its greenery; `0` plants none.
    pub fn greens_of(&self, zone: Option<usize>) -> f64 {
        match zone {
            Some(zone) => self.catalog.zones[zone].profile.greens,
            None => 0.0,
        }
    }

    /// The spacing the greenery of `zone` keeps at `distance` columns from the nearest building.
    pub fn greens_spacing(&self, zone: Option<usize>, distance: f64) -> Option<f64> {
        let density = self.greens_of(zone);
        if density <= 0.0 {
            return None;
        }
        let rules = &self.catalog.greens;
        let reach = (rules.far - rules.near).max(f64::EPSILON);
        let share = ((distance - rules.near) / reach).clamp(0.0, 1.0);
        let spacing = rules.tight + (rules.spacing - rules.tight) * share;
        Some((spacing / density).max(1.0))
    }

    /// Where the grid of the site `(site_x, site_y)` starts and how many blocks it spans along each axis.
    fn frame_of_site(&self, site_x: i32, site_y: i32) -> Option<(WorldCoord, i32, i32)> {
        let key = (i64::from(site_x), i64::from(site_y));
        if lattice_at(self.site, key.0, key.1) >= self.catalog.chance {
            return None;
        }
        let layout = self.catalog.layout;
        let count = |offset: i64| {
            let choices = layout.blocks_max - layout.blocks_min + 1;
            layout.blocks_min
                + ((lattice_at(self.size, key.0 * 2 + offset, key.1) * f64::from(choices)).floor()
                    as i32)
                    .min(choices - 1)
        };
        let span = (self.catalog.spacing - layout.max_extent()).max(1);
        let jitter = |stream: u64| {
            ((lattice_at(stream, key.0, key.1) * f64::from(span)).floor() as i32).min(span - 1)
        };
        let lead = layout.margin() + layout.street;
        let origin = WorldCoord {
            x: site_x * self.catalog.spacing + lead + jitter(self.jitter_x),
            y: site_y * self.catalog.spacing + lead + jitter(self.jitter_y),
        };
        Some((origin, count(0), count(1)))
    }

    /// The settlement the candidate site `(site_x, site_y)` hosts, when it hosts one.
    pub(super) fn settlement_of_site(&self, site_x: i32, site_y: i32) -> Option<Arc<Settlement>> {
        let key = (site_x, site_y);
        let known = self.raised_sites().get(&key).cloned();
        known.unwrap_or_else(|| {
            let raised = self.raise_site(site_x, site_y).map(Arc::new);
            self.raised_sites().entry(key).or_insert(raised).clone()
        })
    }

    /// The sites resolved so far, held only to look one up or to add one.
    fn raised_sites(&self) -> MutexGuard<'_, RaisedSites> {
        self.raised.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Lays out the settlement of the candidate site `(site_x, site_y)` from the seed.
    fn raise_site(&self, site_x: i32, site_y: i32) -> Option<Settlement> {
        let (origin, cols, rows) = self.frame_of_site(site_x, site_y)?;
        let layout = self.catalog.layout;
        let mut settlement = Settlement {
            center: WorldCoord {
                x: origin.x + (cols * layout.pitch() - layout.street) / 2,
                y: origin.y + (rows * layout.pitch() - layout.street) / 2,
            },
            origin,
            cols,
            rows,
            layout,
            blocks: Vec::with_capacity((cols * rows) as usize),
            shapes: vec![BlockShape::Square; (cols * rows) as usize],
            lots: Vec::new(),
            exits: [0; 4],
            edge: self.catalog.zone_of(ZoneRole::Edge),
            street: self.catalog.zone_of(ZoneRole::Street),
            verge: self.catalog.verge(),
        };
        for j in 0..rows {
            for i in 0..cols {
                let zone = self
                    .deal_block(&settlement, i, j)
                    .filter(|_| self.is_land(settlement.block_rect(i, j)));
                settlement.blocks.push(zone);
            }
        }
        settlement.block_zone(cols / 2, rows / 2)?;
        self.shape_blocks(&mut settlement);
        for j in 0..rows {
            for i in 0..cols {
                self.lay_lots(&mut settlement, i, j);
            }
        }
        self.grant_musts(&mut settlement);
        let (ci, cj) = (cols / 2, rows / 2);
        settlement.exits = [cj, cj + 1, ci, ci + 1];
        Some(settlement)
    }

    /// Gives what every settlement raises a level plot each, the nearest to the middle that is left.
    fn grant_musts(&self, settlement: &mut Settlement) {
        let middle = settlement.center;
        for must in &self.catalog.musts {
            let far = |lot: &Lot| {
                let (dx, dy) = (lot.anchor.x - middle.x, lot.anchor.y - middle.y);
                (dx * dx + dy * dy, lot.anchor.x, lot.anchor.y)
            };
            let free = settlement
                .lots
                .iter_mut()
                .filter(|lot| lot.must.is_none() && lot.span > 1)
                .filter(|lot| self.catalog.zones[lot.zone].role != ZoneRole::Center)
                .filter(|lot| self.is_level(lot))
                .min_by_key(|lot| far(lot));
            if let Some(lot) = free {
                lot.must = Some(*must);
            }
        }
    }

    /// Whether the columns of `lot` lie on dry land of one level, or there is no ground to ask.
    fn is_level(&self, lot: &Lot) -> bool {
        let Some(generator) = &self.ground else {
            return true;
        };
        let columns = (0..lot.span).flat_map(|dy| (0..lot.span).map(move |dx| (dx, dy)));
        let mut levels = columns.map(|(dx, dy)| {
            let column = generator.column_at(WorldCoord {
                x: lot.anchor.x + dx,
                y: lot.anchor.y + dy,
            });
            matches!(
                column.surface,
                TerrainMaterial::Grass | TerrainMaterial::Ground
            )
            .then_some(column.elevation)
        });
        let first = levels.next().flatten();
        first.is_some() && levels.all(|level| level == first)
    }

    /// Whether the corners and the middle of `rect` stand on land, or there is no ground to ask.
    fn is_land(&self, rect: WorldRect) -> bool {
        let Some(generator) = &self.ground else {
            return true;
        };
        [
            (rect.min_x, rect.min_y),
            (rect.max_x, rect.min_y),
            (rect.min_x, rect.max_y),
            (rect.max_x, rect.max_y),
            ((rect.min_x + rect.max_x) / 2, (rect.min_y + rect.max_y) / 2),
        ]
        .into_iter()
        .all(|(x, y)| {
            matches!(
                generator.column_at(WorldCoord { x, y }).surface,
                TerrainMaterial::Grass | TerrainMaterial::Ground
            )
        })
    }

    /// The zone block `(i, j)` is dealt, or `None` when the grid trims it away.
    fn deal_block(&self, settlement: &Settlement, i: i32, j: i32) -> Option<usize> {
        let (cols, rows) = (settlement.cols, settlement.rows);
        let rect = settlement.block_rect(i, j);
        let key = (i64::from(rect.min_x), i64::from(rect.min_y));
        if (i, j) == (cols / 2, rows / 2) {
            return Some(self.catalog.zone_of(ZoneRole::Center));
        }
        let corner = (i == 0 || i == cols - 1) && (j == 0 || j == rows - 1);
        if corner
            && cols >= 3
            && rows >= 3
            && lattice_at(self.trim, key.0, key.1) < self.catalog.layout.trim
        {
            return None;
        }
        let front = i == 0 || j == 0;
        let parks_only =
            front && lattice_at(self.front, key.0, key.1) < self.catalog.layout.front_park;
        let candidates: Vec<(usize, f64)> = self
            .catalog
            .zones
            .iter()
            .enumerate()
            .filter(|(_, zone)| match zone.role {
                ZoneRole::Park => true,
                ZoneRole::Residential => !parks_only,
                _ => false,
            })
            .map(|(index, zone)| (index, zone.share))
            .collect();
        let total: f64 = candidates.iter().map(|(_, share)| share).sum();
        if total <= 0.0 {
            return candidates.first().map(|(index, _)| *index);
        }
        let mut roll = lattice_at(self.deal, key.0, key.1) * total;
        for (index, share) in &candidates {
            if roll < *share {
                return Some(*index);
            }
            roll -= share;
        }
        candidates.last().map(|(index, _)| *index)
    }

    /// Bends blocks out of the plain square, row by row: each one that is neither the centre nor already part.
    fn shape_blocks(&self, settlement: &mut Settlement) {
        let shares = settlement.layout.shapes;
        let (cols, rows) = (settlement.cols, settlement.rows);
        let centre = (cols / 2, rows / 2);
        let mut locked = vec![false; (cols * rows) as usize];
        let index = |i: i32, j: i32| (j * cols + i) as usize;
        for j in 0..rows {
            for i in 0..cols {
                if (i, j) == centre || locked[index(i, j)] || settlement.block_zone(i, j).is_none()
                {
                    continue;
                }
                let rect = settlement.block_rect(i, j);
                let key = (i64::from(rect.min_x), i64::from(rect.min_y));
                let roll = lattice_at(self.shape, key.0, key.1);
                let pick = lattice_at(self.shape, key.0 + 7, key.1 + 13);
                let shape = if roll < shares.notch {
                    BlockShape::Notched {
                        high_x: pick < 0.5,
                        high_y: (pick * 4.0).fract() < 0.5,
                    }
                } else if roll < shares.notch + shares.shrink {
                    BlockShape::Shrunk {
                        along_x: pick < 0.5,
                        high: (pick * 4.0).fract() < 0.5,
                    }
                } else if roll < shares.notch + shares.shrink + shares.merge {
                    let free = |ni: i32, nj: i32| {
                        ni < cols
                            && nj < rows
                            && (ni, nj) != centre
                            && !locked[index(ni, nj)]
                            && settlement.block_zone(ni, nj).is_some()
                    };
                    let order = if pick < 0.5 {
                        [
                            (BlockShape::MergedX, (i + 1, j)),
                            (BlockShape::MergedY, (i, j + 1)),
                        ]
                    } else {
                        [
                            (BlockShape::MergedY, (i, j + 1)),
                            (BlockShape::MergedX, (i + 1, j)),
                        ]
                    };
                    match order.into_iter().find(|(_, (ni, nj))| free(*ni, *nj)) {
                        Some((shape, (ni, nj))) => {
                            locked[index(ni, nj)] = true;
                            settlement.blocks[index(ni, nj)] = settlement.blocks[index(i, j)];
                            shape
                        }
                        None => BlockShape::Square,
                    }
                } else if roll < shares.notch + shares.shrink + shares.merge + shares.split {
                    BlockShape::Split {
                        along_x: pick < 0.5,
                    }
                } else {
                    BlockShape::Square
                };
                settlement.shapes[index(i, j)] = shape;
            }
        }
    }

    /// Lays the lots of block `(i, j)`: a park takes every cell of its zone on one colour of the checkerboard.
    fn lay_lots(&self, settlement: &mut Settlement, i: i32, j: i32) {
        let Some(zone) = settlement.block_zone(i, j) else {
            return;
        };
        let layout = settlement.layout;
        if layout.lots_max == 0 {
            return;
        }
        let rect = settlement.block_rect(i, j);
        let block = WorldCoord {
            x: rect.min_x,
            y: rect.min_y,
        };
        let mut cells: Vec<WorldCoord> = (rect.min_y..=rect.max_y)
            .flat_map(|y| (rect.min_x..=rect.max_x).map(move |x| WorldCoord { x, y }))
            .collect();
        match settlement.block_shape(i, j) {
            BlockShape::MergedX => cells.extend((rect.min_y..=rect.max_y).map(|y| WorldCoord {
                x: rect.max_x + 1,
                y,
            })),
            BlockShape::MergedY => cells.extend((rect.min_x..=rect.max_x).map(|x| WorldCoord {
                x,
                y: rect.max_y + 1,
            })),
            _ => {}
        }
        let street = Some(settlement.street);
        let role = self.catalog.zones[zone].role;
        let park = role == ZoneRole::Park;
        let inner = layout.inner_lots && role == ZoneRole::Residential;
        let beside_street = |cell: &WorldCoord| {
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .any(|(dx, dy)| settlement.lane_at(cell.x + dx, cell.y + dy) == street)
        };
        let span = if park { 1 } else { PLOT_SPAN };
        let zone_all = |cell: &WorldCoord| {
            (0..span).all(|dy| {
                (0..span).all(|dx| settlement.zone_at(cell.x + dx, cell.y + dy) == Some(zone))
            })
        };
        let on_lattice = |cell: &WorldCoord| {
            if park {
                (cell.x + cell.y).rem_euclid(2) == 0
            } else {
                (cell.x - block.x).rem_euclid(PLOT_SPAN) == 0
                    && (cell.y - block.y).rem_euclid(PLOT_SPAN) == 0
            }
        };
        let touches_street = |cell: &WorldCoord| {
            (0..span).any(|dy| {
                (0..span).any(|dx| {
                    beside_street(&WorldCoord {
                        x: cell.x + dx,
                        y: cell.y + dy,
                    })
                })
            })
        };
        let mut slots: Vec<WorldCoord> = cells
            .into_iter()
            .filter(on_lattice)
            .filter(zone_all)
            .filter(|cell| park || inner || touches_street(cell))
            .collect();
        slots.sort_by_cached_key(|cell| {
            (
                !park && !touches_street(cell),
                lattice_at(self.lots, i64::from(cell.x) * 3 + 1, i64::from(cell.y)).to_bits(),
            )
        });
        let choices = layout.lots_max - layout.lots_min + 1;
        let count = layout.lots_min
            + ((lattice_at(self.lots, i64::from(block.x), i64::from(block.y)) * f64::from(choices))
                .floor() as u32)
                .min(choices - 1);
        let count = if park {
            slots.len()
        } else {
            (count.max(1) as usize).min(slots.len())
        };
        for anchor in slots.into_iter().take(count) {
            settlement.lots.push(Lot {
                anchor,
                span,
                zone,
                block,
                must: None,
            });
        }
    }
}

#[cfg(test)]
#[path = "field.test.rs"]
pub(in crate::settlements) mod tests;
