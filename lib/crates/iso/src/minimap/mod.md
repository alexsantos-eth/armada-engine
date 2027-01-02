# Minimap

What gets a mark on the minimap. The map itself (reading the columns around the player, painting them, when to do it again and where each mark goes) belongs to the engine ([`minimap`](../../../../../engine/crates/iso-engine-core/src/minimap/mod.md)), and this module passes it on.

`MarkKind` names the buildings that are marked: markets, smithies, the ship and the towers the player built. `MarkKind::of_structure` says which structures have a mark: each tower and totem its own (darts, catapult, flame, resin and amber). The colours are in `src/ui/minimap.rs`.

## Public API

### `marks.rs`

- [`MarkKind`](marks.rs) — What a mark stands for: market, smithy, ship or one of the five towers.
