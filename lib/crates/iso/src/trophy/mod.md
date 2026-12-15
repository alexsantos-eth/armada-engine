# Trofeo

Un ítem especial que gira, pensado para probar una hoja de giro horneada (24 cuadros del modelo clay con su mapa de normales) en una sola entidad. El dominio solo decide dónde está y qué cuadro toca; el cliente lo dibuja.

## Catálogo de API pública

### `spin.rs`

- `trophy_cell(spawn)`: la columna donde está, a `TROPHY_OFFSET` de la columna donde aparece el jugador.
- `spin_frame(elapsed_ms, frames)`: el cuadro de la hoja a `elapsed_ms` del giro; una vuelta dura `TURN_MS`.
