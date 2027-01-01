# Rust file structure

This document is the structure policy of the engine's Rust workspace. It complements the [architecture](ARCHITECTURE.md): that one explains how
the game works and its limits; this one defines where each
file lives and how it is tested.

Everything in the workspace is written in English: Markdown, code and
documentation comments (`///`).

## Comments in the code

The code carries no comments inside: neither explanatory `//` nor narrative
blocks between lines. Only one-line rustdoc (`///`) above a constant, function,
method, type, field or variant. Implementation details and decisions live in the
`mod.md` of their domain, not next to the code.

## The engine

The isometric engine is another repo, `iso-engine`, linked as a git submodule in `engine/`. It holds what
would serve any isometric game (grid, projection, terrain, shadows, water, drawing order…), with
its own checks. `iso` re-exports it, so the game still imports `iso::grid` or `iso::terrain`.

- A change to the engine goes first in a PR of `iso-engine`; then an Armada PR moves the submodule to that commit.
- What names a concrete biome, item, sprite or animal belongs to the game and does not enter the engine.
- A value the game wants different is passed through the engine's configuration (`…Config`); the code is not copied.

## Two crates, two responsibilities

The `lib/` workspace holds two crates that are different on purpose:

```text
lib/
  crates/iso/       # crate `iso`: portable domain, without Macroquad
  src/              # crate `iso-core`: Macroquad client, binary and adapters
```

- `crates/iso/src/` holds game rules, serialisable data, geometry,
  generation, simulation and port contracts. It imports neither Macroquad nor any concrete
  browser, GPU, file or audio.
- `src/` implements the client: composition, resources, drawing, input,
  concrete persistence and adapters for the interfaces `iso` defines.
  It may depend on `iso`, never the other way around.
- `src/bin/` holds maintenance tools run with Cargo; it is
  not a second domain layer.

`src/` and `crates/iso/src/` living side by side is not duplication. A piece is
removed only when two files implement the same responsibility and a single source
of truth can be kept without crossing that dependency boundary.

## Domains and modules

Organise by responsibility, not by technical kind or by screen. The domain that
owns something holds its types, rules and tests: for example
`world`, `player`, `settlements` or `biomes` in `crates/iso/src/`; and a view such as
`terrain`, `lighting` or `player` in the client.

- Create a folder when a responsibility has more than one file or an
  API of its own. Do not create empty folders or modules for future work.
- A production file has a name specific to its responsibility
  (`chunk_manager.rs`, `reflection_view.rs`), not generic names such as
  `utils.rs`, `common.rs`, `helpers.rs` or `implementation.rs`.
- Keep shared types in the domain that owns their contract. Extract
  a common module only with at least two real consumers and a clear
  owner.
- Concrete adapters stay in the client; the traits and exchange types
  the domain needs stay in `iso`.
- Do not introduce inverse dependencies, cycles or Macroquad imports in
  `crates/iso`.

## The `mod.rs` and `lib.rs` rule

`mod.rs` is the public border of a folder, not a drawer of logic. It must:

- declare the submodules that belong to the domain;
- re-export explicitly the API the folder offers its neighbours;
- hold no items of its own.

`crates/iso/src/lib.rs` is the barrel of the `iso` crate; `src/main.rs`
is the entry of the binary and only declares the client's modules and composes `app::run`. The
`app` domain ([`src/app/`](../src/app/mod.md), with its `mod.md`) holds the start-up glue —the window (`bootstrap.rs`, with its `bootstrap.test.rs`) and the layout of the macOS bundle (`bundle.rs`)—; the rest of the composition and behaviour lives in its own domains. None of them should accumulate domain or rendering rules.

External consumers import the API from the barrel (`iso::terrain`,
`crate::lighting`); internal files may use sibling paths when that
avoids a cycle and does not expose details as public API.

## Colocated tests

Every Rust production file that implements behaviour must have a
test next to it called `<name>.test.rs`, loaded from the source file:

```rust
#[cfg(test)]
#[path = "chunk_manager.test.rs"]
mod tests;
```

The test covers the file's contract, edge cases and regressions, not its
internal structure. Tests that cross modules, crates or external formats
go in `crates/iso/tests/`; they do not replace the unit test of the owning file.

The test is written **before** the implementation (test first): first the
test that defines the expected behaviour, then the code that passes it. A
change that adds or changes behaviour without its `<name>.test.rs` in the same
change is incomplete.

Allowed exceptions —they must be small and justified in
the PR description—:

- barrels (`mod.rs`, `lib.rs`) that only declare/re-export modules;
- entry points (`main.rs`, `build.rs`) and the I/O wrapper of the tools in
  `src/bin/`: these do have their `<name>.test.rs` next to them with the pure logic
  (`pack_atlas.test.rs`, `remeasure_atlas.test.rs`). Cargo discovers every `.rs` in
  `src/bin/` as a binary, so the `.test.rs` files there only work with `autobins = false`
  and the `[[bin]]` entries declared by hand in `Cargo.toml`;
- files that only declare data, traits or types without behaviour of their own;
- code that depends on the GPU, a window or I/O and cannot be isolated yet: first
  extract and test the pure logic; leave the temporary manual check
  documented.

Loose `.rs` files without a neighbouring test are not accepted for convenience. If the
exception stops applying, add the test before extending the file.

## Review before adding or moving files

1. Choose the crate by the direction of the dependency: portable domain in
   `crates/iso`, Macroquad implementation or composition in `src`.
2. Look for an existing owner and extend it before creating a parallel one.
3. Create or update the domain's `mod.rs` and its minimal public API.
4. Add the colocated test in the same change, or document the exception.
5. Update `ARCHITECTURE.md` if the change alters limits, flow or a domain
   of the workspace.

This way file names, barrels and tests keep describing the
same architectural border instead of becoming redundant layers.
