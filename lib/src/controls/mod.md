# Controls

This client domain decides **which button does what**. The rest of the game does not ask for keys: it asks for actions (`controls::pressed(Action::Jump)`, `controls::down(Action::Run)`) and this module turns them into whatever the player has mapped. A loose key in another module is a mistake; the only exception is typing text in the editor's search (`maker`), which reads letters, Backspace, Enter and Esc as they are.

**Devices.** Today there is only the keyboard. `Button` is what can be pressed, with a variant per device (`Key`); a gamepad comes in as another variant with its `id`, its `label` and its reading in `live.rs`, and its own section in the saved file (next to `keyboard`). Whoever uses the actions does not change.

**Actions.** There are two kinds:

- The **listed** ones (`LISTED`), which the player maps: each has two slots, the main key and another. By default they are the usual ones.
- The **fixed** ones (`Back` with `Esc`, the numbers `Pick` and `Tool`, the editor's shortcuts and the data keys `T`, `H` and `P`), which do not show in the settings. When the player gives its key to a listed action, the fixed one yields it for as long as it is taken.

In menus (shop, upgrades, levels) the movement actions navigate and `Confirm` or `Jump` accept, so they follow the mapping.

**Repeats.** A key is never in two listed actions: on giving it to one, whoever had it keeps the one that comes out (`Bindings::bind`). When none comes out, because the slot was empty, the other action loses it and shows a dash.

**Saving.** Changes are saved at once in `iso_controls.json`, next to the save but apart from it (`save::store_note`; on the web, `localStorage`), so they hold for every world and also when the game is not saved. `load` reads them on start, except in a scripted scene, which always runs with the default keys. An unreadable file or one of another version is ignored; a missing action opens with its default keys, when still free.

`Ctrl+S` saves the game besides the `Save` action, unless the player uses `Ctrl` for something else.

**The settings** (`menu.rs`, painted by [`ui`](../ui/mod.md) in `controls_draw.rs`) open with "Settings" on the start screen ([`game::mode_choice`](../game/mod.md)), only without touch controls. Pressing a slot leaves it waiting: the next key stays in it, `Esc` cancels it and Backspace empties it. It goes in two columns when they fit and, if not, in one, with pages when height is short.

To add an action: its variant and its keys in `action.rs`, its `id` and its place in `LISTED` when it can be mapped, and its name in `controls.action.<id>` of both text catalogs.

## Public API

- [`Action`](action.rs) — What the player can ask for. `id` (saved name, only the listed ones), `name` (text in the settings) and `defaults` (its two starting keys).
- [`Button`](button.rs) — Something that can be pressed. `of_key` (whether that key can be mapped), `id`/`from_id` (how it is saved) and `label` (what is printed on it, translated when it is a word).
- [`pressed`](live.rs), [`down`](live.rs) — Whether the action was pressed in this frame or is held.
- [`any_pressed`](live.rs) — Whether the player pressed anything at all this frame.
- [`saves`](live.rs) — Whether the player asked to save this frame, with the mapped button or with Ctrl+S.
- [`label`](live.rs) — What is printed on the key of an action; the HUD's action button badge and the desktop guide ([`guide`](../guide/mod.md)) use it.
- [`current`](live.rs), [`load`](live.rs) — A copy of the mapping in use, and reading it on start.
- [`ControlsMenu`](menu.rs) — The open settings: page and slot waiting (`waiting`); `update` reads a frame, saves what changes and says whether it closes; `held` is the one for scenes.
- [`ControlsLayout`](menu.rs) — Where everything of the settings goes.

## Implementation details

- `Bindings` (`bindings.rs`) — The mapping, pure: `buttons`, `any`, `holds`, `bind`, `clear` and `to_json`/`from_json` (`schemaVersion` 1).
- `ControlsMenu::settle` — The menu's pure rule from a `Gesture` (where it was pressed, where it was released and which key). A touch counts when it is released where it began.
- `live::CURRENT` — The run's mapping, per thread, like the language of `iso::i18n`.
