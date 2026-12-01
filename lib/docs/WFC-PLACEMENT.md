# Colocación de entidades por Wave Function Collapse

`iso::entities::wfc` coloca las entidades que ningún bioma reclama (edificios, cobertizos de barcas, arbustos, runas, decoración del suelo, luces y emisores) con coherencia local y determinismo total. Los árboles los gobierna `iso::biomes`; el solver gobierna todo lo demás y comprueba el solapamiento contra lo ya colocado en el mismo `SpatialIndex`.

## Garantías

- **Determinismo por semilla.** Misma semilla y mismas coordenadas dan el mismo mundo, sea cual sea el orden en que se descubren los chunks. El solver usa una corriente derivada con `derive_seed` y rompe los empates con `lattice_at`; ni el azar global ni el orden de un `HashMap` entran en una decisión.
- **Chunk autocontenido.** Las restricciones salen del terreno (superficie y elevación) y de las reglas del contenido, nunca de las entidades de los chunks vecinos. Un chunk sale igual solo que junto a sus vecinos, y no hay propagación de fronteras entre chunks.
- **Sin contradicciones.** La vacancia siempre es una posibilidad de toda columna y nunca se elimina, así que el mosaico no necesita retroceso ni reinicios.

## Modelo de decisión

1. Cada columna del chunk abre con el conjunto de blueprints cuya huella y superficie la admiten (huella completa dentro del chunk, elevación uniforme en las celdas secas), más la vacancia.
2. Al asignar una celda, sus celdas de huella quedan reclamadas: desaparecen las posibilidades de las demás celdas cuya huella toca la reclamada, y las del mismo blueprint a menos de una celda de Chebyshev (hueco de 1 entre mismos tipos).
3. Se observa la celda sin decidir de menor entropía; la elección pesa cada blueprint por su peso, más `emptyWeight` para la vacancia. Los empates los rompe `lattice_at`.
4. Las entidades de varias casillas (muelles, edificios largos) entran como anclas con su huella completa, y las celdas intermedias quedan reclamadas para el mosaico.

Una zona de poblado multiplica el peso de cada blueprint en sus columnas (un `0` lo saca de las posibilidades) y el perfil `wilderness` rige fuera de todo poblado; ver [SETTLEMENT-ZONES.md](SETTLEMENT-ZONES.md). Los edificios de un poblado no los reparte el solver: los levanta `iso::entities::lots` sobre lotes fijos y el solver solo rellena.

## Contenido: `data/wfc.json` (`schemaVersion` 2)

```jsonc
{
  "schemaVersion": 2,
  "emptyWeight": 380.0,
  "weights": { "mead_hall_x": 1.2, "boathouse_x": 1.0, "bush": 4.0 },
  "families": { "mead_hall": ["mead_hall_x", "mead_hall_y"], "boathouse": ["boathouse_x", "boathouse_y"] },
  "maxPerChunk": { "mead_hall": 1, "stave_temple": 1, "watchtower": 2, "market_stall": 6 }
}
```

- `weights`: un peso finito y positivo por blueprint que ningún bioma reclama. Los blueprints que los biomas reclaman no reciben peso.
- `emptyWeight`: cuánto pesa dejar la casilla vacía; fija la densidad general.
- `families`: grupos de blueprints que comparten techo (por ejemplo `mead_hall` junta `mead_hall_x` y `mead_hall_y`). Una familia no puede repetir el id de un blueprint.
- `maxPerChunk`: techo por chunk, por blueprint o por familia; finito y mayor que cero.
- `clusters` (opcional): reglas de agrupación por nombre. Cada una lista `members` (blueprints que crecen en los mismos grupos), `scale` (celdas por ciclo del ruido: el tamaño del grupo), `threshold` (valor de ruido a partir del cual la celda está dentro de un grupo, en `[0, 1]`), `inside` y `outside` (multiplicadores del peso dentro de un grupo y entre grupos). Los miembros comparten un campo de ruido, así que arbustos y hierba salen en grupos pequeños mezclados en vez de repartidos por igual.

`parse_wfc` valida el contenido contra el catálogo de entidades y los biomas con las mismas puertas que `biomes.json`: pesos finitos y positivos, blueprints citados existentes, claves conocidas y un peso para cada blueprint no reclamado, de modo que nada quede fuera del mundo en silencio. La superficie y la elevación viven en el catálogo de entidades y no se duplican aquí.

## Integración

- `ChunkManager::set_wfc(WfcCatalog)` se llama en el arranque, antes del primer descubrimiento, igual que `set_biomes` y `set_settlements`. No toca el streaming ni el guardado.
- `place_entities_with_content(columns, catalog, rules, PlacementContent { biomes, wfc, seed })` junta los pases sobre el mismo `SpatialIndex`: biomas primero, lotes de poblado después y wfc al final. Sin catálogo wfc (`wfc: None`) queda el pase de biomas con la tirada de densidad, que es lo que ejercitan los tests del dominio.
- Terreno, superficies y elevación no cambian, y el guardado tampoco: una entidad guardada es un blueprint y una posición.

## Coste

Un chunk de 32 × 32 tiene 1024 celdas y cada una guarda un conjunto de posibilidades acotado por el catálogo. Una pasada por chunk en el descubrimiento es barata; antes de optimizar nada se mide con `src/perf`.

## Fuera del diseño

- La vecindad declarativa en el contenido (hoy solo el hueco de 1 entre mismos tipos y los techos por familia).
- El cruce de chunks: un techo `maxPerChunk` no sabe de poblados que caen a caballo de dos chunks.
