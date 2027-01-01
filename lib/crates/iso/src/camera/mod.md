# Camera

This domain models the camera as game state: focus, movement, projection to the screen and the choice of visible chunks. It decides which region to look at without depending on a window, an input device or a graphics API.

The maths must be deterministic and work with the crate's spatial types. Visibility describes a query about the world, not a rendering command.

It does not create cameras of an external library, draw or apply GPU transforms. The client adapts these results to its visual backend.

**Engine.** All of it lives in the isometric engine, `iso_engine_core::camera` ([mod.md](../../../../../engine/crates/iso-engine-core/src/camera/mod.md)), and this module re-exports it: the geometry, the visibility of chunks and `CameraFocus`, the level the camera looks at, with the engine's own `FocusConfig`.

What the game adds is when the camera goes up with the feet instead of waiting for the landing: `PlayerMotionType::lifts_camera`, in [`iso::player`](../player/mod.md), true in a climb and in a flight.
