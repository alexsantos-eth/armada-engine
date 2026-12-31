# Terrain

El terreno (columnas, materiales, ruido, generación, máscaras de conexión, gradas y apariencia) vive en el motor isométrico: `iso_engine_core::terrain` ([mod.md](../../../../../engine/crates/iso-engine-core/src/terrain/mod.md), en inglés). Este módulo lo reexporta entero, así que el juego lo sigue usando como `iso::terrain`.

## Catálogo de API pública

- [`WORLD_SEED`](mod.rs) — La semilla del mundo que arranca el juego: hoy es la semilla por defecto del motor (`DEFAULT_SEED`).
