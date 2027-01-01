---
name: armada-shaders
description: "Use it when touching Armada Engine's GLSL shaders (lighting, water, post-process): how to bring techniques from the shader-skills library (gokayfem/shader-skills) into Macroquad's scene shader without breaking its rules."
---

# Shaders in Armada with shader-skills

Source of techniques: <https://github.com/gokayfem/shader-skills> (`skills/shader-art-coding/glsl/*.glsl`:
`shading`, `color`, `tonemap`, `post`, `noise`, `water`…). It is **adapted**, not pasted: ignore WebGPU,
Shadertoy (`mainImage`), raymarching and the bundler; only the 2D/colour functions are of use here.

## Where the shader lives
- Scene: in the engine, `engine/crates/iso-engine/src/scene/shader.rs` (`light_by` is the lighting of every
  sprite); its values are the fields of `SceneConfig`, which the game can set in `Game::new`. A change there
  goes in a pull request of `iso-engine`. A single material, GLSL ES `#version 100`, without `in/out`, without `texture()`.
- Phase grade (tint, saturation, `lift`, sun, relief): `rendering/grade.rs`. The tint lives in the
  scene material; the fire lights are added after the tint.
- Shadows baked on the CPU (`iso::lighting`); they are not touched from the shader.

## Translating a function from shader-skills
1. Move it to GLSL ES 1.00: `float`/`vec3` without `in`, loops with a constant bound, no exotic `inout`.
2. The normals already come from the atlas (`Normals`), in the model's axes (z up); `Sun.xyz` points at the sun.
3. Beware of GLSL ES reserved words (`packed`, `sample`, `input`…): the shader fails silently
   with a `warning:` on stderr.
4. Budget: the shader runs per fragment on phones/iOS; no new loops nor extra textures.
5. Colour: the sprite is encoded (approx. sRGB); light adds up in linear and goes back with `pow(1/2.2)`.

## Map of techniques already applied
| shader-skills | Armada |
| --- | --- |
| `fresnelSchlick` | `water_sheen` in `shader.rs`: the sun's white glint on deep water according to the tilt of the swell (`WaterLook::tilt`); the sky reflection in patches was tried and Alex rejected it |

Pending ones that fit: `blackbody` for the colour of the fire lights.

Tried and removed (Alex, 2026-12-08): hemisphere light (`hemisphereLight`) and wrapped sun (`wrapDiffuse`) in `light_by`, because they raised the intensity of the light. The tonemap `tonemapNeutral` (`roll_off` in `grade.rs`) was removed too (2026-12-10).

## How to check
Scene `lib/scenes/pr-shader-lighting.json` (day, sunset, night; `--scene`, see the skill
`armada-visual-check`). Capture before and after the change with the same JSON.
Do not propose camera shake, white flash or hitstop (rejected by Alex).
