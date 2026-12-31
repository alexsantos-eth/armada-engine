# CI obligatorio

`.github/workflows/ci.yml` corre en cada PR contra `iso-rust` (y en cada push a `iso-rust`) las
mismas comprobaciones que la skill `armada-commit`:

| Job | Comando (desde `lib/`) |
| --- | --- |
| `rustfmt` | `cargo fmt --all -- --check` |
| `clippy (native)` | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| `clippy (wasm32)` | `cargo clippy --workspace --target wasm32-unknown-unknown --locked -- -D warnings` |
| `tests` | `xvfb-run -a cargo test --workspace --locked -- <filtros>` (Mesa llvmpipe da el OpenGL de los checks de `rendering::gpu_check`; `ARMADA_GPU_REQUIRED=1` los hace obligatorios). En un PR corren solo los tests de los módulos que cambia; ver «Qué tests corren» |
| `wasm build` | `cargo build --release --locked --target wasm32-unknown-unknown --bin iso-core` |
| `CI` | Falla si cualquiera de los anteriores falla, se cancela o se salta. |

No arranca el juego ni saca capturas (eso es `pr-screenshots.yml`), así que tarda unos minutos.
El toolchain sale de `lib/rust-toolchain.toml` y la caché de `Swatinem/rust-cache`.

Los tests no se ejecutan en WebAssembly: `wasm32-unknown-unknown` no tiene un runner sin
`wasm-bindgen`, y Macroquad no lo usa. En su lugar, clippy y la build release comprueban que el
código que solo compila para la web (`#[cfg(target_arch = "wasm32")]`) sigue compilando y enlazando
igual que en el despliegue.

El motor (`engine/`) es un submódulo: los checkouts que compilan llevan `submodules: true`. Sus tests, su
cobertura y sus docs los valida el CI de su propio repo; aquí no cuentan para `COVERAGE_MIN`.

## Qué tests corren

`tests` y `Coverage` no corren todo en cada PR:

- **Dependencias optimizadas:** `[profile.dev.package."*"]` de `lib/Cargo.toml` compila las librerías externas con `opt-level = 2` también en las pruebas. Las escenas de `gpu_check` pasan casi todo su tiempo leyendo PNG: sin esto cada una tarda unas seis veces más y el check `tests` llega a su límite de 30 minutos.
- **PR contra `iso-rust`:** solo los tests de los módulos cuyos `.rs` (o `.test.rs`) cambia. El script `.github/scripts/select-tests.sh` convierte `lib/src/a/b.rs` en el filtro `a::b::` (un `mod.rs` vale por su carpeta). Si toca código del cliente (`lib/src/`), añade también `rendering::gpu_check`, el único test que juega escenas enteras.
- **Etiqueta `full-test`:** con ella el PR corre todos los tests (poner o quitar la etiqueta relanza el CI).
- **Todo push a `iso-rust` (cada merge):** todos los tests y el piso de cobertura.
- **Corren todos también** si el PR mueve el motor (`engine`, el submódulo) o toca `main.rs`, `lib.rs`, `build.rs`, `lib/data/`, `lib/assets/`, `lib/content/`, los tests de integración de `iso` o estos workflows. Docs, escenas, scripts y subidas de versión (`Cargo.toml`/`Cargo.lock`) no disparan tests.
- **Cobertura en un PR sin etiqueta:** mide solo esos tests: la tabla de archivos cambiados sigue saliendo, pero no hay cifra del workspace ni piso. El piso (`COVERAGE_MIN`) solo se exige con `full-test` y en `iso-rust`.

Probar la selección en local: `printf '%s\n' lib/src/game/frame.rs | .github/scripts/select-tests.sh -`.

## Formato de commits y título (`Format`)

`.github/workflows/pr-format.yml` corre en cada PR contra `iso-rust` (también al editar el título)
y falla si el título del PR o el asunto de algún commit no es
`<feat|fix|docs|refactor|perf|chore>(<scope>): <descripción>`; los commits de merge se
saltan. Las reglas viven en `.github/scripts/check-pr-format.sh` (se puede correr en local) y el
flujo de ramas y PRs en la skill `armada-pull-request`. Es un check aparte de `CI`: para que
bloquee el merge, añade también `Format` a los checks obligatorios de la regla de rama.

## Hacerlo obligatorio

Un workflow no puede marcarse a sí mismo como obligatorio: eso es una regla de la rama y la pone
alguien con permisos de administrador del repo. Basta con exigir **un** check, `CI`, que resume a
los demás; así se pueden añadir o quitar jobs sin tocar la regla.

El check tiene que haber corrido al menos una vez para que GitHub lo ofrezca en la lista (el PR
que añade este workflow ya lo corre).

### Desde la web

1. *Settings → Rules → Rulesets → New ruleset → New branch ruleset*.
2. Nombre: `iso-rust`; *Enforcement status*: **Active**.
3. *Target branches → Add target → Include by pattern*: `iso-rust`.
4. Activar **Require status checks to pass** → *Add checks* → buscar `CI` y elegir el de
   *GitHub Actions*. Opcional: **Require branches to be up to date before merging**.
5. Activar **Require a pull request before merging** si aún no lo está.
6. *Create*.

(Con *Settings → Branches → Add classic branch protection rule* sale lo mismo: patrón
`iso-rust`, *Require status checks to pass before merging*, check `CI`.)

### Con `gh`

```bash
gh api -X POST repos/alexsantos-eth/armada-engine/rulesets --input - <<'EOF'
{
  "name": "iso-rust",
  "target": "branch",
  "enforcement": "active",
  "conditions": { "ref_name": { "include": ["refs/heads/iso-rust"], "exclude": [] } },
  "rules": [
    { "type": "pull_request", "parameters": {
        "required_approving_review_count": 0, "dismiss_stale_reviews_on_push": false,
        "require_code_owner_review": false, "require_last_push_approval": false,
        "required_review_thread_resolution": false } },
    { "type": "required_status_checks", "parameters": {
        "strict_required_status_checks_policy": false,
        "required_status_checks": [ { "context": "CI", "integration_id": 15368 },
                                    { "context": "Format", "integration_id": 15368 } ] } }
  ]
}
EOF
```

`15368` es la app de GitHub Actions; fija el check a esa fuente para que nadie lo pueda
satisfacer con un estado puesto a mano.

## Si falla

- **rustfmt:** `cargo fmt --all` en `lib/` y commitear el resultado.
- **clippy:** arreglar el aviso; no se silencia con `#[allow]` salvo que haya un motivo escrito al
  lado.
- **wasm:** casi siempre es código nativo (`std::fs`, hilos, `std::time::Instant`) usado fuera de
  un `#[cfg(not(target_arch = "wasm32"))]`.

## Tests (`Tests layout`, `Code Docs` y `Coverage`)

`.github/workflows/tests-quality.yml` corre en cada PR contra `iso-rust` y añade tres checks (añádelos
también a la regla de rama):

- `Tests layout` (`.github/scripts/check-tests-layout.sh`, se puede correr en local): cada `<nombre>.rs`
  de `lib/` tiene su `<nombre>.test.rs` al lado; ningún `.rs` lleva tests acoplados (`#[test]`,
  `mod tests { … }`; solo vale el gancho `#[cfg(test)] #[path = "<nombre>.test.rs"] mod tests;`);
  `mod.rs` solo reexporta. Exentos de la primera regla: `mod.rs` (barril), `lib.rs`, `main.rs`,
  `build.rs` y los tests de integración de `tests/`. La deuda vigente está en
  `.github/tests-layout-allowlist.txt` y solo puede encoger (una entrada obsoleta falla).
- `Code Docs` (`python3 -I .github/scripts/check-code-docs.py [--base origin/iso-rust]`, se puede correr en
  local): en el código de `lib/` (sin `*.test.rs`) un comentario es un `///` de **una sola línea** (máx.
  110 caracteres) justo encima de su constante, función, método, tipo, campo o variante; prohibidos `//`,
  los comentarios al final de línea y `//!`. Toda carpeta de módulo (con `mod.rs`) tiene su `mod.md`, y
  con `--base` (en los PR) un cambio de código, no solo de comentarios, en un `.rs` de la carpeta exige
  tocar también su `mod.md`: ahí vive lo que cuenta el módulo y su catálogo de API.
- `Coverage` (comenta en el PR una tabla con la cobertura de los archivos cambiados, editada en cada push): `cargo llvm-cov` sobre el workspace (sin contar `*.test.rs` ni `tests/`); el porcentaje de
  líneas debe ser mayor que `COVERAGE_MIN` del workflow. La meta es 90; hoy el piso es 92 y se sube al ritmo de los tests.
