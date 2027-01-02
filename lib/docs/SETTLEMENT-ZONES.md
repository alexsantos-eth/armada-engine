# Villages and semantic zones

The world does not scatter buildings: it gathers them in villages, and each village is a **grid of blocks cut by streets**. `iso::settlements` is a pure layer that runs before the WFC: it neither places anything nor touches the terrain, it only answers which zone covers a column, where the streets are and where each house goes. The mechanism is the engine's (`iso_engine_core::settlements`): sites, blocks, streets, lots and roads. The content lives in `data/settlements.json` (`schemaVersion` 2) and is validated by `iso::settlements::parse_settlements` against the entity catalog and the families of `wfc.json`. The summary of the contract is in [ARCHITECTURE.md](ARCHITECTURE.md#villages-and-semantic-zones) and the API catalog in the `mod.md` of `iso::settlements`.

## Sites

The candidates form a grid of `spacing` columns (46). Each site hosts a village with probability `chance` (0.9), and the village is shifted inside its cell without leaving it. Validation requires a `spacing` larger than the widest possible village with its margins, so a column belongs to one village at most, and resolving it means looking only at the site of its own cell.

Everything is a pure function of the seed and the absolute coordinates: it is not saved but computed again on load, and a chunk comes out the same alone as next to its neighbours. The field is laid over the terrain (`WorldSettlements::on_ground`, with the world's own `TerrainGenerator`): a block whose corners or centre are not dry land (grass or earth) is trimmed, and a site whose central block is not hosts no village.

## Layout

Each village rolls its size (`layout.blocks`, from 3 × 3 to 5 × 5 blocks of `layout.block` = 5 columns, with streets of `layout.street` = 1). A strip `edge` of `layout.edge` columns surrounds the grid, and each side opens a street that goes on for `layout.exit` columns into the field, so the village is entered head-on and never locks the player in between walls of houses.

Each block gets a zone by its **role** (`zones[].role`):

- `center`: the middle block, the square with the mead hall or the temple.
- `residential` and `park`: the rest, shared out by `share`. The blocks on the camera's side (row and column 0, those of low `x`/`y`) are a park with probability `frontPark`.
- Each corner of a grid of 3 × 3 or more is trimmed with probability `trim`, so that the outline does not come out square. Streets surround every block left standing.
- `layout.shapes` breaks the monotony: a block loses a corner of half a side (`notch`) or a whole row (`shrink`), swallows the street towards its `+x` or `+y` neighbour to form a double block (`merge`) or is split in two by an alley (`split`). What it loses becomes street, and the central square always stays square.

**Nothing covers a street.** The camera looks from low `x`/`y`, so what is on the `-x`/`-y` side of a street is drawn in front of it. Every block tile whose `+x` or `+y` neighbour is a street goes to the `verge` zone (`ZoneRole::Verge`), which only admits low decoration (bushes, rocks, runes, campfires; height 1), with neither lots nor trees. It is also where most hanging lanterns (`hanging_lantern`) come out, to light the side of the streets; they carry their own `maxPerChunk` limit (10), outside the `lights` family.

## Zones of the content

| Zone | Role | `share` | `greens` | What it raises |
| --- | --- | --- | --- | --- |
| `center` | center | — | 0.6 | mead hall, temple, shrine, stalls, circle of runes, smithy, watchtower |
| `residential` | residential | 3.0 | 1.6 | mix of houses, smithy, healer's house, stalls |
| `row` | residential, `uniform` | 1.2 | 1.4 | rows of a single kind of house |
| `market` | residential | 0.8 | 1.0 | market stall, timber yard, quarry, herbalist and foundry, mixed with houses |
| `workshops` | residential, `uniform` | 0.7 | 1.2 | smithies or healer's houses |
| `green` | park | 1.2 | 2.5 | groves, bushes, runes |
| `edge` | edge | — | 0.9 | watchtowers, sheds, stray cabins |
| `street` | street | — | 0 | nothing (street) |
| `verge` | verge | — | 0 | low decoration |

A `uniform` zone chooses once per block, so some blocks are a row of workshops or of houses of the same kind; the market one chooses on each lot, so that the shops of a block are different.

## Lots

`iso::entities::lots::raise_lots` raises a building on each lot right after the biome pass and before the WFC, chosen by the `lots` weights of its zone; when the preferred one does not fit, it gives way to the next.

- A park raises a lot on every tile of its zone of one colour of the chequerboard (groves, runes or campfires), so it comes out dense.
- `musts` (today `market_stall` and `smithy`) are the buildings every village with room raises at least once, on the flat lot nearest the centre; the player appears next to a village that has them all.
- The other blocks, square included, raise between `layout.lots.min` and `layout.lots.max` lots (2 to 4) of **2×2 tiles** (`Lot.span` = 2), on a grid of two from the block's low corner, off the verge, touching a street. The building (a 1×1 model, a 2×1 one or the 2×2 ones) goes at the back of the lot (the corner of greatest `x + y`), and the tiles it leaves free are dressed with the `plot` weights of `settlements.json` (fences, flower beds, mushrooms, logs, rocks, bushes and the odd tree; 85 % of the tiles carry something). The front tile never carries anything over one block, so that it does not cover the building. That is fewer buildings per block, on purpose. A lot belongs to the chunk of its back tile, where the building is.
- A block raises **2 shops** at most (`market_stall`, `MAX_SHOPS_PER_BLOCK`): the two lots of the block with the lowest anchor hash are the only ones that can choose it, so the limit holds whichever chunk asks. Market blocks mix houses with the stalls.
- With `layout.innerLots`, a residential block then fills its inner tiles of the same colour with a second row of houses that `connect_roads` joins to the street; the square keeps only its outline.
- Before placing anything, the bare earth of the blocks and their verge becomes grass, so that no lot is left empty because of its surface.

The profiles set the wfc weight of houses to `0` in every zone: a house only exists in a village, raised by a lot. The `wilderness` profile rules outside every village, keeps buildings at `0` and multiplies rocks, bushes, campfires, runes, groves and palm groves, so that the field between villages is not left empty.

## Streets

`iso::paths::pave_with` turns into road every earth column `WorldSettlements::paving_over` marks and lays the stairs of its climbs. As the layout is a function of the seed, a street crosses from one chunk to another without cuts. Then `connect_roads` joins whatever has `roadAccess`, starting with every road already paved inside the network: a village house, which already touches its street, draws nothing, and a stray building in the field draws its branch to the nearest street of the chunk.

## Network between villages

`WorldSettlements::roads_over` (the engine's) connects the whole world: each site of the grid joins its east and south neighbours. A village offers the end of its four exits (`Settlement::gates`: west, east, north, south), and a site without a village puts a crossing at a point of its cell. Each road leaves its end straight, bends once at a point that comes from the seed and enters the neighbouring end straight, with a width of 1. Everything is a pure function of the seed and the coordinates, so two neighbouring chunks pave the same columns at their seam. When paving, the network skips bare earth (`ground`) and water: the earth patches are small, and the road stops at one edge and goes on at the other. The stairs are laid by `place_stairs` as in the streets, without parallel doubles.

## Vegetation

Inside a village the trees do not come from the biome: the biome pass skips every column covered by a settlement, and `iso::entities::greenery::plant_greens` sows the vegetation once the buildings stand. The common rules live in the `greens` block of `settlements.json` and the density per zone in each zone's `greens`.

**The yard.** Each building (every blueprint with `roadAccess`) rolls `patio.chance` (0.85) and hangs between `patio.min` and `patio.max` (2 to 4) plants from its **back side**, following its axis up to `patio.reach` (2) columns. Height on screen goes down as `x + y` grows, so the facade looks towards the columns of lower `x` and lower `y` and the back is `+x`, `+y`: the yard stays behind the house, never between it and the camera. A share `patio.groveChance` (0.18) of those plants is a 2 × 2 grove. The species always comes from the biome underneath.

**The scatter.** The rest of the free ground is filled by `iso::grid::PoissonScatter`: the world is cut into blocks, each block offers a candidate column and a priority derived from its own coordinates, and a candidate stays when no stronger one falls inside the radius. The radius is `tight` (2) right against a wall, `spacing` (6) from `far` (9) columns off every building, and interpolates between both; the zone's density divides it. The columns of the front clearing (`front`, 2 columns on a decreasing diagonal from each building cell) are rejected, so nothing grows in front of a door.

Each column decides on its own, without a list of active samples and without looking at its neighbours, so the scatter is the same whichever chunk looks at it. The price is that samples are local maxima of priority and come out somewhat sparser than a packed Poisson; density is made up for in the content, not in the code.

## Limits

- The `maxPerChunk` limits are per chunk and lots do not consult them, so a village straddling two chunks may repeat a unique building.
- `connect_roads` does not know about zones, and a street that crosses a drop of more than one block does not bridge it.
- A village on a slope spreads its buildings over levels, because the WFC requires a uniform elevation per footprint.
