# Code and documentation practices

The project's code and documentation practices, its quality gates and the workspace rules
for any agent (or person) working on it.

## Code and documentation practices

- Keep the public API of each module small; export the types and operations that are needed from `lib.rs`. Use new types for units or coordinates that are not interchangeable. Validate external input with `Result` and errors that carry context; keep `assert!` for internal invariants and tests.
- Prefer pure functions for projection, material classification, costs, camera maths and input translation. Inject randomness, clock and storage when a domain rule needs them. Avoid global mutable state and any implicit dependency on `HashMap` order.
- Use `i32` or typed integers for the grid and ticks; `f64` for domain maths that needs precision; `f32` at the graphics boundary. Document conversions, ranges and rounding. `unsafe` is forbidden in `iso`.
- Every module has a `mod.md` that explains its purpose, invariants, units and allowed dependencies. Public types document their fields and relevant errors; examples illustrate contracts, they do not repeat the implementation.
- Everything is written in English: code, comments, Markdown, commits and pull requests. `ARCHITECTURE.md` sticks to how the game works and to its technical decisions; the detail of each module lives in its `mod.md`, updated in the same change as the code. Performance figures are observed references, not automatic thresholds.
- A change of behaviour includes a test of the limit that justifies it. Regression tests describe the expected result; they do not imitate the tested function line by line. Extract shared helpers only when there are two real uses.
- Mark a capability as implemented only when it has code and tests.

## Workspace rules

### graphify

- **graphify** (`.agents/skills/graphify/SKILL.md`; identical copy in `.claude/skills/graphify/SKILL.md`) — any input to the knowledge graph. Trigger: `/graphify`
  When the user types `/graphify`, use the installed graphify skill or its instructions before doing anything else.

### No clippy `allow`

- **No `#[allow(clippy::…)]` or `#![allow(clippy::…)]`**: a clippy lint is not silenced; the code is fixed or regrouped (related parameters → a domain struct). `cargo clippy --workspace --all-targets --locked -- -D warnings` is the gate; if a lint truly does not apply, the user decides the exception, never the code.

## Tests and quality gates

**Domain:** unit tests next to the code as `<file>.test.rs` for local invariants; each production file includes them only under `#[cfg(test)]`. The integration tests in `crates/iso/tests/` check relations between modules and external contracts. Test edges and properties for coordinates, saves and generation. The contract fixture (`crates/iso/tests/contracts.json`) pins coordinates, projection, movement, paths and clock. The exact results of terrain and entities are tested with fixtures of their own.

**Client:** test transformations and composition with small data, without opening a GPU when possible. Use visual tests and manual runs, natively and on WASM, for depth, elevation, asset loading, camera, controls and saves. Keep reference screenshots of specific scenes, and record window, resolution and conditions when comparing performance.

**Commands from `lib/`:**

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked --target wasm32-unknown-unknown --bin iso-core
```

When the contract fixture changes, run the crate's suite (`cargo test -p iso`). Coverage of the Rust domain is there to find gaps, with special attention to error branches, limits and saves; no global percentage should encourage redundant tests. To measure it, Rust's `llvm-tools-preview` component is enough: `RUSTFLAGS="-Cinstrument-coverage" cargo test --workspace --locked` with `LLVM_PROFILE_FILE` set to a `.profraw` pattern, and then `llvm-profdata merge` + `llvm-cov report` (or `cargo llvm-cov`, which automates it). Before closing a phase of client work, start the native binary and the WASM served over HTTP and check the real interaction.
