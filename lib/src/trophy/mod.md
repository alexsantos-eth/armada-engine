# Trofeo

Dibuja el trofeo giratorio de `iso::trophy`. `Trophy` lleva su columna y el tiempo que lleva girando, y responde con el cuadro de la hoja que toca y con dónde cae su dibujo en pantalla. El encolado (`Game::collect_trophy`, en `src/game/scene.rs`) necesita el atlas y las sombras, así que vive con el resto de la escena; se comprueba con la escena `pr-trophy`.

## Catálogo de API pública

### `trophy_view.rs`

- `Trophy::at(spawn)`: el trofeo junto a la columna donde aparece el jugador.
- `Trophy::advance(ms)` / `Trophy::frame(columns)`: el giro y el cuadro de la hoja.
- `Trophy::stand(elevation, projection, ink)`: sus pies, su sitio en la rejilla y el rectángulo de su dibujo.
