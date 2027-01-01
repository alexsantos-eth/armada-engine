# Economy

This domain is the basic economy of the GDD (Phase 2): the player's coins, what villages pay for what is gathered and what they charge for tools, and which entities trade. It is the content of `data/economy.json` (`schemaVersion` 1), validated against the items and the entities on load: an undeclared item or tool, a price of 0, a merchant that does not exist or is a character (`npc`), a repeated price, a `planetSpread` above 90 or an empty catalog are load errors.

- **Coins (`Wallet`).** The player carries them, not the planet: they survive the journey. They are saved as their own versioned part `systems.economy` (`ECONOMY_PART`), next to `world`, `inventory` and `drops`; a save without the part starts with 0 coins.
- **Prices (`Market`).** The planet moves every price by a fixed percentage (`100 ± planetSpread`, drawn from the seed with `derive_seed`): the same item is worth more or less depending on the world, both when selling and when buying. Prices are whole coins and never go below one.
- **Daily shelf.** Out of the tools `goods` declares, each day of the world clock (`clock_time(tick).day`) the market puts `catalogSize` of each family (`ToolKind`) on the shelf, chosen by sorting them by `derive_seed(seed of the day, tool)`. It is a function of the seed and the day, never of a stream with state, so two clients see the same shelf. It is shown from cheapest to dearest.
- **The basics (`basics`).** The starting tools (`flint_axe`, `stone_pickaxe`, `fiber_net`) are in every workshop every day, on top of the day's `catalogSize` (`EconomyCatalog::is_basic`). The player lands with nothing: the pieces of their ship, or what they pick up by hand, pay for both on any planet (a test checks it).
- **Merchants.** Two kinds (`MerchantKind`): `merchants` lists the markets (`market_stall` and the four material shops: `lumber_yard`, `quarry_yard`, `herbalist` and `foundry`, zone `market`), which buy what is gathered and sell materials; `smiths` lists the tool workshops (today `smithy`, `sawmill` and `net_loft`, zone `workshops`), which only sell and upgrade tools. A blueprint cannot be on both lists.
- **Workshop focus (`focus`).** Each workshop may deal only in some tool families: the smithy in pickaxes and mallets, the sawmill in axes, the net loft in nets (`EconomyCatalog::workshop_focus`; empty = all). Its shelf holds the offers of those families plus the basics, and it only upgrades tools of theirs. A `focus` for something not in `smiths` is a load error (`FocusOutsideWorkshops`).
- **Upgrading (`upgrade_tool`).** A tool with `upgrade` in `items.json` (`to`, `coins`, `needs`) turns into the next of its family: it spends the coins and materials, takes one unit of the old one and gives the new one (`MissingMaterials`, `TooPoor`, `NotOffered`).
- **Stock per shop (`shelves`).** A market may have its own stock: the lumber yard wood, planks and rope, the quarry stone, brick and ore, the herbalist plants and bones, the foundry iron, embers and gems (`EconomyCatalog::shelf`). One without it sells `stock`. They all buy the same. A stock for something not in `merchants` (`ShelfOutsideMarkets`) or an empty one (`EmptyShelf`) is a load error.
- **Shop materials.** `plank`, `brick`, `rope` and `iron_bar` come from no entity: they are bought, and the quarry, the foundry and the iron tools ask for them.
- **Materials for sale.** `stock` are the items a market without its own stock sells, always available, at their buying price on the planet multiplied by `buyMarkup` (a percentage, 100 at least): `Market::buy_price`. The daily shelf of tools belongs to the smithy. `pick_merchant` picks the nearest one within `TRADE_REACH` columns and `TRADE_LEVEL_REACH` blocks of the feet; in a tie the lower id wins.
- **Trade.** Selling (`sell_item`) takes up to the amount asked for out of the inventory (what is carried, if less) and pays the market's price; buying a tool (`buy_tool`, at the smithy) charges the shelf price and gives it to the belt; buying a material (`buy_item`, at the market) charges one unit and puts it in the backpack (`NotForSale`, `NoRoom`). What villages do not buy cannot be sold, nor can what is not on the shelf today be bought, or without enough coins (a tool can be bought again: the belt counts it) (`TradeError`).

The domain draws nothing and knows no keys: the shop lives in the client (`src/shop`).

## Format of `economy.json`

```json
{
  "schemaVersion": 1,
  "currency": "Monedas",
  "merchants": ["market_stall"],
  "smiths": ["smithy", "sawmill"],
  "focus": { "smithy": ["pickaxe", "hammer"], "sawmill": ["axe"] },
  "stock": ["wood", "stone"],
  "shelves": { "market_stall": ["wood"] },
  "buyMarkup": 200,
  "planetSpread": 20,
  "catalogSize": 3,
  "basics": ["flint_axe", "stone_pickaxe", "fiber_net"],
  "prices": [{ "item": "wood", "coins": 2 }],
  "goods": [{ "tool": "bone_axe", "coins": 30 }]
}
```

- `prices`: base coins per unit sold; every item in the catalog must have its own (a test of the real content checks it). `goods`: tools for sale with their base price; none is a starting one.
- The texts go without accents: Macroquad's default font does not draw them.

## Public API

### `catalog.rs`

- [`parse_economy`](catalog.rs) — Parses and validates the economy against the item and entity content it names.
  - Signature: `pub fn parse_economy( json: &str, items: &ItemCatalog, entities: &EntityCatalog, ) -> Result<EconomyCatalog, EconomyError> {`
- [`EconomyCatalog`](catalog.rs) — The validated content: `currency`, `is_merchant`, `base_price`, `goods` and `catalog_size`.
- [`EconomyError`](catalog.rs) — Everything the content can declare wrong.
- [`Good`](catalog.rs) — A tool a merchant may stock, with its base price in coins.
- [`EconomyCatalog::workshop_focus`](catalog.rs) — The tool families a workshop deals in; empty when it deals in all of them.
  - Signature: `pub fn workshop_focus(&self, blueprint: &str) -> &[ToolKind] {`
- [`upgrade_tool`](trade.rs) — Turns one carried `tool` into the next of its family for the coins and materials it asks, and returns its id.
  - Signature: `pub fn upgrade_tool( toolbelt: &mut Toolbelt, inventory: &mut Inventory, wallet: &mut Wallet, items: &ItemCatalog, tool: &str, ) -> Result<String, TradeError> {`
- [`Market::open`](catalog.rs) — The market of the planet grown from `seed` on `day` (the world clock's day count).
  - Signature: `pub fn open(economy: &EconomyCatalog, seed: u64, day: u64) -> Self {`
- [`Market::sell_price`](catalog.rs) — The coins one unit of `item` fetches here, if villages buy it.
  - Signature: `pub fn sell_price(&self, economy: &EconomyCatalog, item: &str) -> Option<u32> {`
- [`Market::offers`](catalog.rs), [`Market::offer`](catalog.rs), [`Market::percent`](catalog.rs), [`Market::day`](catalog.rs) — The shelf (cheapest first), one offer per tool, the planet's percentage and the day.
- [`Offer`](catalog.rs), [`Market`](catalog.rs) — A tool on the shelf with its price, and the market.
- [`ECONOMY_SCHEMA_VERSION`](catalog.rs), [`MAX_PLANET_SPREAD`](catalog.rs) — The schema version and the largest variation of prices between planets (90%).

#### Functions and methods

- [`EconomyCatalog::currency`](catalog.rs) — What the money is called, plural, as the shop writes it.
  - Signature: `pub fn currency(&self) -> &str {`
- [`EconomyCatalog::is_merchant`](catalog.rs) — Whether an entity of this blueprint trades.
  - Signature: `pub fn is_merchant(&self, blueprint: &str) -> bool {`
- [`EconomyCatalog::merchant_kind`](catalog.rs) — What an entity of this blueprint trades, if it trades: materials at a market, tools at a smithy.
  - Signature: `pub fn merchant_kind(&self, blueprint: &str) -> Option<MerchantKind> {`
- [`EconomyCatalog::stock`](catalog.rs) — The materials a market without a shelf of its own sells, in file order.
  - Signature: `pub fn stock(&self) -> &[String] {`
- [`EconomyCatalog::shelf`](catalog.rs) — The materials the market of this blueprint sells: its own shelf, or the common stock without one.
  - Signature: `pub fn shelf(&self, blueprint: &str) -> &[String] {`
- [`EconomyCatalog::is_stocked`](catalog.rs) — Whether some market sells `item`.
  - Signature: `pub fn is_stocked(&self, item: &str) -> bool {`
- [`EconomyCatalog::base_price`](catalog.rs) — The base coins one unit of `item` fetches, if villages buy it.
  - Signature: `pub fn base_price(&self, item: &str) -> Option<u32> {`
- [`EconomyCatalog::goods`](catalog.rs) — The tools merchants may stock, in file order.
  - Signature: `pub fn goods(&self) -> &[Good] {`
- [`EconomyCatalog::catalog_size`](catalog.rs) — How many tools a merchant has on offer at once, besides the basic ones.
  - Signature: `pub const fn catalog_size(&self) -> usize {`
- [`Market::buy_price`](catalog.rs) — The coins one unit of `item` costs at a market, if any stocks it: the price villages pay, marked up.
  - Signature: `pub fn buy_price(&self, economy: &EconomyCatalog, item: &str) -> Option<u32> {`

### `goal.rs`

- [`next_goal`](goal.rs) — The cheapest smithy tool the player does not carry yet, on `market`'s planet; `None` once all are owned.
  - Signature: `pub fn next_goal(economy: &EconomyCatalog, market: &Market, carried: &Carried) -> Option<Goal> {`
- [`sale_worth`](goal.rs) — The coins selling the whole backpack at a market would give; the guide uses it to know whether the price of an axe has been gathered.
  - Signature: `pub fn sale_worth(economy: &EconomyCatalog, market: &Market, inventory: &Inventory) -> u64 {`
- [`Goal`](goal.rs) — The next upgrade worth saving for: a tool the player lacks, with what it costs on this planet.
  - Declaration: `pub struct Goal { pub tool: String, pub coins: u32 }`
- [`Market::good_price`](catalog.rs) — The coins `tool` costs on this planet whether or not it is on today's shelf, if a smithy ever sells it.
  - Signature: `pub fn good_price(&self, economy: &EconomyCatalog, tool: &str) -> Option<u32> {`

### `trade.rs`

- [`Wallet`](trade.rs) — The coins a player has. Money is carried by the player, not by a planet: it survives travel.
- [`sell_item`](trade.rs) — Sells up to `amount` units of `item` at this market and returns the coins earned.
  - Signature: `pub fn sell_item( inventory: &mut Inventory, wallet: &mut Wallet, market: &Market, economy: &EconomyCatalog, item: &str, amount: u32, ) -> Result<u64, TradeError> {`
- [`buy_tool`](trade.rs) — Buys one `tool` off today's shelf into the belt and returns its price.
  - Signature: `pub fn buy_tool( toolbelt: &mut Toolbelt, wallet: &mut Wallet, market: &Market, items: &ItemCatalog, tool: &str, ) -> Result<u32, TradeError> {`
- [`buy_item`](trade.rs) — Buys one unit of the material `item` at a market and returns its price.
- [`TradeError`](trade.rs) — Why there was no deal: `NothingToSell`, `NotOffered`, `TooPoor`.

#### Functions and methods

- [`Wallet::with`](trade.rs) — A wallet holding `coins`.
  - Signature: `pub const fn with(coins: u64) -> Self {`
- [`Wallet::coins`](trade.rs) — The coins in it.
  - Signature: `pub const fn coins(&self) -> u64 {`
- [`Wallet::earn`](trade.rs) — Adds coins, stopping at the largest count there is.
  - Signature: `pub fn earn(&mut self, coins: u64) {`
- [`Wallet::spend`](trade.rs) — Takes `coins` out if there are that many.
  - Signature: `pub fn spend(&mut self, coins: u64) -> bool {`

### `merchant.rs`

- [`pick_merchant`](merchant.rs) — The merchant among `entities` nearest to `feet` within [`TRADE_REACH`]; ties go to the smaller id.
- [`within_reach`](merchant.rs) — Columns from `feet` to the nearest cell of `entity`, if the player can do something at it from there.
  - Signature: `pub fn pick_merchant<'a>( feet: Feet, entities: impl IntoIterator<Item = &'a Entity>, economy: &EconomyCatalog, ) -> Option<Merchant> {`
- [`Merchant`](merchant.rs) — A merchant within reach: id, anchor, blueprint and distance.
- [`TRADE_REACH`](merchant.rs), [`TRADE_LEVEL_REACH`](merchant.rs) — 3 columns and 2 blocks.

### `part.rs`

- [`with_wallet`](part.rs) — `systems` with the wallet written into it; other parts are kept as they are.
  - Signature: `pub fn with_wallet(mut systems: serde_json::Value, wallet: &Wallet) -> serde_json::Value {`
- [`saved_wallet`](part.rs) — The wallet a save's `systems` records, or `None` when the save predates the part or has another version.
  - Signature: `pub fn saved_wallet(systems: &serde_json::Value) -> Option<Wallet> {`
- [`ECONOMY_PART`](part.rs), [`ECONOMY_PART_VERSION`](part.rs) — The key of the part and its version.
