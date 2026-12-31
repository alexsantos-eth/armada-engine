# sound-export

Static renderer for the game's sounds. It takes the `.strudel` files (written
and tuned at <https://strudel.cc>) from **`lib/music/`** — the single source of
truth — renders them offline with **superdough** (the same audio engine that powers the
Strudel REPL), and writes committed WAV files to `lib/content/sounds/`, which
the Rust/Macroquad client loads with `macroquad::audio`. No browser, no live
Strudel at runtime, and the game ships only plain WAVs.

## Usage

```sh
cd lib
scripts/render-sounds.sh                      # re-renders every sound into lib/content/sounds/
scripts/render-sounds.sh item-drop item-collect  # only these, without re-rolling the others' noise
# which is: npx @alexsantos-eth/armada-sound-export --src music --out content/sounds [name ...]
```

The renderer is published to npm as `@alexsantos-eth/armada-sound-export` (source: this folder), so the
repo carries no `node_modules`. The list of sounds and their length in cycles is `lib/music/sounds.json`
(`{ "cps", "sampleRate", "sounds": { name: cycles } }`); adding a sound means adding its `.strudel`
and a line there. To publish a new version: bump `version` here, then `npm publish` from this folder.

Sounds mix superdough's built-in synths (`sine`/`triangle`/`square`/`sawtooth`/noise) with
recorded samples from the banks in `src/banks.mjs` (see "Sample banks"). The first render of a
sample downloads it from GitHub into `~/.cache/armada-sound-export/banks`; after that the render is
offline. Behind a proxy, run node with `NODE_USE_ENV_PROXY=1`. Expect **different** output bytes each run — the
white/brown noise in the walk/run/skid/jetpack/… patterns is (by design) not
seeded, so re-exporting re-rolls the noise. Audition the result before
committing.

## What gets rendered, and why

| File           | Kind   | Cycles @ CPS 1 | Why |
|----------------|--------|----------------|-----|
| `jump`, `air-jump`, `land`, `skid`, `climb`, `harvest-hit`, `harvest-fell`, `item-drop`, `item-collect`, `rabbit-hop`, `crab-step`, `bird-call-1..3`, `crickets`, `bump`, `inventory-full`, `jetpack-on`, `jetpack-off`, `save`, `shop-buy`, `shop-sell`, `throw`, `dart-shot`, `boulder-shot`, `boulder-burst`, `wisp-leap`, `wisp-strike`, `flame-breath`, `bolt`, `boon`, `raider-burst`, `tower-ready`, `nova`, `raider-hit`, `raider-fall`, `spark-collect`, `player-hurt`, `player-fall`, `level-up`, `upgrade`, `raid-horn`, `raid-cleared`, `tower-build`, `gate-swing`, `tower-fall` | one-shot | 1 | The engine plays events whose onset is inside the first cycle; everything sounds in the first octave. |
| `walk-*`, `run-*` (`dirt`, `grass`, `sand`, `stone`), `jetpack` | loop | 1 | Exactly one cycle, so Macroquad can loop the file seamlessly (`looped: true`). |
| `walk-ice`, `run-ice` | loop | 1 | Same, for footsteps on ice. |
| `wind` | ambient loop | 4 | A longer bed so the repeat is not heard. The client sets its volume every frame (biome, gusts). |
| `waves` | ambient loop | 8 | Two swells of surf; the client fades it with the distance to the water. |
| `flies` | ambient loop | 2 | The buzz around fly spots. |
| `geyser` | ambient loop | 2 | Same; the geyser's volume follows its burst in the client, so the file is only the steam. |

Sample rate is 48000 Hz, stereo 16-bit PCM. A render fails loudly (non-zero
exit) if a pattern does not evaluate or comes out quieter than −60 dBFS peak,
so a broken `.strudel` can never ship silent.

## Failure modes worth knowing

- **Worklet-based effects are not available offline.** `.lfo()`, `.djf()`,
  wavetable synths and any effect implemented as an AudioWorklet will fail;
  built-in synths, envelopes (`attack`/`decay`/`sustain`/`release`), filters
  (`lpf`/`hpf`) and plain-node effects render fine. This game's sounds only
  use the latter set.
- superdough's `stop()`-after-`stop()` edge case, node-web-audio-api on Windows and
  `@kabelsalat/web`'s missing ESM `exports` field are patched in place at startup by
  `src/patch-deps.mjs` (idempotent; no `patch-package`). The first two fixes are vendored
  from [`wyote4094/rendel`](https://github.com/wyote4094/rendel) (MIT,
  Copyright (c) 2026 wyote4094), from which the offline renderer in
  `src/offline.mjs` is adapted.

## Legal note

Strudel and superdough are AGPL-3.0. This tool only *generates* WAV files; the
game ships and plays the WAVs, not Strudel. Rendering a `.strudel` file does
not make the game a derivative work of Strudel any more than any other offline
audio renderer does. This note is informational, not legal advice.

## Sample banks

The Strudel REPL preloads several banks (`dirt-samples`, `tidal-drum-machines`, `piano`, `vcsl`,
`mridangam`, `EmuSP12`, GM soundfonts, `uzu-drumkit`). Only banks whose licence lets us ship
audio derived from them are enabled here, listed in `BANKS` in `src/banks.mjs`:

| Bank | Licence | Enabled |
|------|---------|---------|
| `vcsl` (Versioned Community Sample Library: bells, glockenspiel, woodblock, claves, cowbell, bass drum, ocean drum, shakers, kalimba, marimba…) | CC0 | yes |
| `piano` (Salamander Grand Piano) | CC BY 3.0 (needs credit to Alexander Holm) | no |
| `mridangam` | CC BY-SA 4.0 | no (share-alike) |
| `dirt-samples` (crickets, wind, crow, jazz…), `tidal-drum-machines`, `EmuSP12` | no licence file, mixed or unclear origin | no |

To use another bank, add its sample map to `BANKS` after checking its licence, and note it in the
table. In a `.strudel` file the bank's names work like in the REPL: `s("cowbell:3")`,
`note("e5").s("glockenspiel")`. Some entries in an upstream map point to files that do not exist
(e.g. `tom_mallet`); the render logs a decode error and skips that voice, so watch for
`error: Failed to execute 'decodeAudioData'`.
