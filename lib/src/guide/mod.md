# On-screen guide

It teaches the first steps of [`iso::guide`](../../crates/iso/src/guide/mod.md) without covering the world: a small note at the foot (`draw_guide`, in [`src/ui`](../ui/mod.md)) and a mark that points to where to go. How a lesson is taught, how the hand and the keys move and where a mark stays on screen come from [`iso_engine::guide`](https://github.com/alexsantos-eth/iso-engine/blob/main/crates/iso-engine/src/guide/mod.md); what is taught, when, and with which art is here.

- **The facts** (`guide_facts`) come from the wallet, from whether they carry a clock, a pickaxe, a compass and the stone, logs and grass the latter costs (`quarried`, `lumbered`, `grassed`) and what the clock costs (`clock_lumbered`, `clock_grassed`), the tools of the belt, the backpack, the defences, the horde due and whether the ship's buttons have been seen (`OwnedHands::ship_seen`). `update_guide` passes them to the guide on each frame without a menu; when the step changes it sounds and the note comes up again.
- **The mark.** The steps of the ship, the shop and the smithy lead to something in the world (`goal_of`). When it is on screen, its icon always floats above it (`guides_to`); otherwise, `collect_guide_mark` puts it at the edge, in its direction (`edge_point`). It is searched for among the loaded chunks every `LOOK_MS`.
- **The steps of the compass and the clock guide with clicks** (`gadget_click`): the glove points, one after another, at the backpack, the Build tab, the Gadgets category and the compass (or Back and the page when needed), and the note repeats the click even with the backpack open (`guide_clicks`). Before the compass, and before the clock (`ClockWood`, `ClockFiber`), the guide asks for the logs (`Wood`) and the grass (`Fiber`) it costs, after the stone. On making a gadget the list goes back to the categories and the backpack closes. On reaching the horde step with the defence ready, `Raids::summon` is called.
- **The dart tower** is guided the same way (`GuideStep::Build`: backpack, Build, Defences, tower). **The clock does not appear** in the build list until the guide reaches it (`guide_hides`, `hide_gadget_about`), even when the materials are already carried. **The last step** (`OpenClock`) points at the clock button until the dial opens and again until it closes; only then does the guide end.
- **Gathering before selling** (`Collect`): while it lasts, neither do shop icons come out nor do the stalls open. In `Sell` only the market is seen and opened, and in `Tool` only the smithy (`guide_allows`: `update_shop` does not see the others and `scene.rs` does not paint their mark). It ends when what they carry, sold, plus their coins pay for an axe (`sale_worth`); then `Sell` does point at the stall.
- **Upgrades explain themselves:** the levelling-up dialog carries a note (`explains_upgrades`, text of `Lesson::Upgrades`) until the first upgrade is chosen.
- **It does not get in the way.** The note hides with a menu open, when placing a construction and during a horde. Its X dismisses it for good (`close_guide`).
- **Who sees it.** `opening`: only those who land for the first time; a save older than the guide, the editor and scenes open without it.

## The lessons

The **lessons** ([`iso::guide::Lesson`](../../crates/iso/src/guide/mod.md)) teach the controls over the live game, without opening any screen. With touch controls, a clay glove makes the gesture in its place; on desktop the keys and the mouse are seen being pressed, and the glove clicks on what has a button. The note says it in words.

- **They are learnt by doing them.** `update_coach` looks on each frame at what the player does (`does`), also what has not been taught yet: whoever already knows something never sees it. Walking, running and looking ask for the gesture to be held for a moment (`Lesson::practice_ms`).
- **Each in its time** (`teachable`). Gathering comes out next to something that can be gathered, selling next to a merchant, placing when what is being built fits (`Placing::held`), seeing upgrades with their buttons in view, and map and clock when they are carried. While there is a lesson, the guide's steps wait.
- **The X** skips only the lesson in view. Old saves receive them too. What is learnt counts for both modes: whoever learnt with the finger does not repeat it with keys.

### The glove

- **It touches the real button** (`gesture_of`): the rectangles are those of the HUD, the backpack and the buildings, not copies. On desktop it only comes out for what is done with a click: map, clock, backpack, its build tab, placing, upgrades and the action button (which it holds down, `Keep`, when gathering).
- **It steps aside** (`GLOVE`, the engine's `HandConfig` with the stick of `touch::TOUCH`) as soon as the player's finger takes the stick, except for jumps, where only the touching hand is left, on the other side of the screen. The hand is left or right and comes from below or above depending on where it fits.

### The keys (desktop)

- **They are the player's own.** What is printed comes from [`controls::label`](../controls/mod.md), in the text too (`%{key}` in `guide.keys.*`): when a key changes in the settings, the guide shows the new one. An action without a key is not taught.
- **They press themselves** (the engine's `KeysConfig`; `keys_of` says with which keys) until the player presses one of them; then they follow the player's. The pressed one sinks and turns golden.
- **Where.** Over the note, at the foot. Looking shows a mouse that drags with the right button and turns the wheel.
- **Building** is taught with the backpack closed too, because its key opens it on that tab already. The note only goes up when placing if it would cover the corner's buttons (`lesson_lift`).

## Catalog

- [`GuideView`](view.rs), [`opening`](view.rs) — The guide with what only the screen needs, and which one a game opens with.
- [`Goal`](view.rs), [`goal_of`](view.rs) — What a step leads to.
- [`Coach`](coach.rs) — The engine's coach with the lessons of this game.
- [`update_coach`](coach.rs), [`lesson_shown`](coach.rs), [`skip_lesson`](coach.rs), [`teach`](coach.rs), [`glove`](coach.rs) — The lessons in a frame, skipping one, teaching a single one (scenes) and what the glove paints (`impl Game`).
- [`GLOVE`](coach.rs) — How the glove moves. Its gestures return the engine's `HandShow`: the hands, the rings where they land and the stick.
- [`keys`](coach.rs), [`lesson_text`](coach.rs), [`lesson_lift`](coach.rs) — What is painted of the keyboard and the mouse, the words of a lesson and how far its note goes up (`impl Game`).
- [`keys_of`](keys.rs), [`action_of`](keys.rs), [`has_keys`](keys.rs) — The keys that show a lesson, the action it teaches and whether the player has any for it.
- [`update_guide`](view.rs), [`guide_chip`](view.rs), [`guide_close`](view.rs), [`close_guide`](view.rs), [`guides_to`](view.rs), [`collect_guide_mark`](view.rs) — What it does in a frame (`impl Game`). On completing it, `update_guide` goes back to the main menu with "Continue" (`ModeChoice::paused`, see [`game`](../game/mod.md)), and the "guide complete" notice is one more toast; every toast moves the rest of the interface aside while it shows.

**The ship's arrow:** its mark at the edge never goes below `EDGE_BOTTOM`, so that the note at the foot does not cover it; and the levels dialog of the ship (or of what is built), opened at any step, gets the leaving glove (`upgrade_click`) after `LEAVE_MS`. `view.rs` marks the ship with `shop::SHIP_PIECE` (`ship_mark`), the same icon as the minimap.

- **Upgrading towers** (`Upgrade`, after `Build`): the glove points at the upgrade button over the tower and then at the X of its levels (`upgrade_click`); it ends on closing the dialog. While the guide lasts what is built does not show destroy (`guide_locks_raze`), and the ship never does. In `OpenClock` it only guides to opening the clock; the step ends when the player closes it.
- **Leaving a shop** (`close_shop`): see the rule below.
- **Leaving the backpack**: with the backpack open at a step that does not guide by clicks, the glove points at its X (`close_pack`).
- The signals to leave a menu (`close_shop`, `close_pack`, `close_levels`) come out once the menu has been open for `LEAVE_MS` (1.5 s) so that the player sees it; when the menu had been open longer, they come out as soon as the condition is met.
- **Only what the step needs**: in steps by clicks the build list only shows the category and the row the step asks for (`guide_focus`); in shops the tab that is not due is hidden (`guide_hidden_tab`: Buy when selling, Upgrade for the axe and the pickaxe), and the axe or pickaxe step only offers that tool (`guide_shows_row`). The shop's X comes out when nothing is left to sell (`shop_done`).
- **The shop does not close with something left to do** (`shop_ask`, `guide_locks_shop`): when selling, while there is not enough for the axe, and at the axe or the pickaxe, while it can be bought, closing does nothing and the glove points at the row to touch (`sell_row`, `buy_axe`, `buy_pickaxe`). As soon as it is met (rich, axe or pickaxe bought, nothing to sell) the glove of the X comes out at once (`close_shop_done`); in any other case it waits for `LEAVE_MS`.
- **The selling goal is the axe** (`guide_goal`): while the player carries no axe, `rich` and `gathered` measure the price of the cheapest axe (not that of the cheapest tool, which could be the net).
