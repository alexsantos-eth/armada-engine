# Touch

Playing with the fingers, with a single **floating analogue joystick** and one hand. The joystick is the engine's ([`iso_engine::touch`](../../../engine/crates/iso-engine-core/src/touch/mod.md)): where it appears, how the push becomes a walk, the taps, the finger at rest and the two fingers of the camera are its work. This domain sets it up for the player (`config.rs`).

What each gesture does here is decided by who reads the `TouchFrame`:

- **Pushing** it walks, in proportion to the push, and runs at its edge: [`MacroquadInput`](../services/mod.md) adds it to the keyboard. In `/space` it steers the ship ([`space::SpaceInput`](../space/mod.md)).
- **Holding it still** (`resting`) gathers, like the `E` key.
- **Touching anywhere else** while it is pushed (`tapped`) jumps, and another touch in the air is the double jump. While that finger is down (`tap_held`) the jump goes up; on lifting it, the rise is cut, like Space on the keyboard. There is no jump button, no action button and no run lock.
- **Two fingers** with the stick still move the look camera (`camera_gesture`, read by the engine's `PointerLook` in [`game`](../game/mod.md)).

What belongs to the interface (backpack, compass, clock, the guide's X, the buttons of a construction, the editor's menus) is handed over each frame with `set_blocks` in `game::frame`: a finger that lands there neither jumps nor places the joystick.

The sticks are ready from the start on a device made for fingers, which the engine tells (`iso_engine::device::is_touch_first`; always `false` outside WASM). On any platform, the first touch shows the controls for the rest of the process. On desktop with a mouse they never appear.

The joystick is painted **always on top of the overlay**: it is game input. `ui::draw_clay_stick` draws it with the kit (clay base and knob, a red knob when running, and the tool for what is within reach over the knob, swinging while gathering); without the kit, the engine's `StickStyle` paints plain circles. At rest it is not drawn.

## Public API

- [`TOUCH`](config.rs) — The engine's `TouchConfig` with the player's speeds; everything else is the engine's default. The guide's glove ([`src/guide`](../guide/mod.md)) uses its sizes too, to show a stick just like the real one.
- [`touch_controls`](config.rs) — The `TouchControls` of the game, visible from the start or not.
