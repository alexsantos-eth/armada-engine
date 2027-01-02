# Shop (client)

The shop a merchant opens, in the client. The rules (prices, shelf, deals) live in [`iso::economy`](../../crates/iso/src/economy/mod.md); this folder turns them into rows the player picks, remembers what the open shop has on screen and places its pieces for each screen size. `ui::draw_shop` paints them with the kit ([`ui`](../ui/mod.md)); the glue with the game is in `src/game/shop.rs`. In "Upgrade" each row carries its materials (`needs`, of type `Price`) and they are painted with the same component as building and levels: icon and "have/need" (the row only dims, without red text). Everything here is pure and tested; the texts go without accents (Macroquad's default font does not draw them).

**How it plays.** Over each market stall (`market_stall`) on screen floats an icon without text (a coin on a cream disc over the market, a hammer over the smithy; `mark.rs`) that bobs up and down, but only while the player is within reach of that stall (and then it beats). With the stall within reach the action button becomes "Trade" and the harvest action (`E` on PC, touching the round button on a phone) opens the shop; the player stays still while it is open, and it closes by itself when there is no longer a merchant within reach.

- Two kinds of merchant (`iso::economy::MerchantKind`). The **market** (`market_stall`, `lumber_yard`, `quarry_yard`, `herbalist` and `foundry`) only sells and buys materials: tabs **Sell** and **Buy** (the materials of its stock, `Shop::shelf`, at the marked price). The **workshops** (`smithy`, `sawmill` and `net_loft`, the village's `workshops` zone) are where tools are bought and upgraded; each one deals only in some families (`economy.json` `focus`: the smithy in pickaxes and mallets, the sawmill in axes, the net loft in nets) and all of them offer the basics. Two tabs: "Tools" (the day's shelf) and "Upgrade" (`Tab::Upgrade`): one row per tool the player carries that the workshop can turn into the next of its family, with the materials and the coins; it dims with the reason in red when something is missing, and on dealing it swaps the old one for the new (`RowAction::Upgrade`). A workshop's tabs take the place of a market's: `Shop::resolve` translates what the player presses.
- Basic tools (`EconomyCatalog::is_basic`) leave the shelf when the player already has one.
- Tabs **Sell** (what the player carries and villages pay for, one row per item adding up slots: picking it sells every unit) and **Buy** (materials at the market; at the smithy, the day's shelf of tools, cheapest first; a dimmed row, in its disabled style, is the one that cannot be bought: when the coins are not enough it says nothing; a tool can be bought again, and the row says how many the belt has).
- Keyboard: arrows or `W`/`S` go up and down, arrows or `A`/`D` change tab, `Enter` or `Space` deal the row, `Esc` closes. Pointer and touch: touching a tab opens it, touching a row picks it and touching the picked one deals it (two touches, so as not to sell by accident), touching the X or outside the panel closes.
- Each deal sounds (`ItemCollect`), vibrates and leaves a **toast** at the top with the icon of the item or tool, what happened and the coins that moved ("Sold Wood +28", "Bought Vine trap -36"); trying to buy what is already owned brings a red toast, and what cannot be afforded says nothing. The wallet (a rounded rectangular label with the coin and the count, without words) shows in the corner when it has coins. With the shop open the world behind blurs (`rendering::backdrop`).

The open shop is not saved: only the wallet (`systems.economy`) and what changed in the inventory.

## Public API

### `session.rs`

- [`Shop`](session.rs) — An open shop: tab, row under the cursor and last message. `open`, `press`, `clamp`, `say` and `advance`.
- [`Tab`](session.rs), [`ShopKey`](session.rs), [`ShopEvent`](session.rs) — The tabs, the keys it understands (whether from the keyboard, the pointer or a scene) and what they ask of the game.

### `rows.rs`

- [`rows`](rows.rs) — The rows of a tab from what the player carries, their wallet and the market.
  - Signature: `pub(crate) fn rows(tab: Tab, stock: &ShopStock<'_>) -> Vec<ShopRow> {`
- [`trade`](rows.rs) — Carries out what `row` stands for and says what happened.
  - Signature: `pub(crate) fn trade( row: &ShopRow, carried: &mut Carried, wallet: &mut Wallet, market: &Market, economy: &EconomyCatalog, items: &ItemCatalog, ) -> Result<String, &'static str> {`
- A tool's row (`tool_detail`) tells its tier, how many are carried and its perk (`shop.perk.*`): "Tier 2 - Area strike".
- [`ShopRow`](rows.rs), [`RowAction`](rows.rs), [`ShopStock`](rows.rs) — A line of the shop, what it does and where everything is read from.

### `mark.rs`

- [`MarketMark`](mark.rs) — One market on screen this frame: where its icon rests.
- [`mark_pose`](mark.rs) — The icon's pose `clock_ms` into the game; `phase` (any number) keeps two markets from bobbing together.
- [`hand_piece`](mark.rs), `SHIP_PIECE` — The piece of what is gathered by hand: the minimap's ship (`ship_mark`) over the wreck and the hand (`harvest_mark`) on the rest; the guide uses the same ship.
- [`mark_side`](mark.rs), [`mark_rect`](mark.rs) — The side by the tile's width and the square that takes the touch.

### `layout.rs`

- [`ShopLayout::new`](layout.rs) — Centred panel, tabs, close button, visible rows (up to 6, tall enough for a name and two lines below, scrolling after the cursor) and foot.
  - Signature: `pub(crate) fn new(width: f32, height: f32, count: usize, cursor: usize) -> Self {`
- [`ShopLayout::hit`](layout.rs) — What the point `(x, y)` is over; rows past the end of a short list are not rows.
