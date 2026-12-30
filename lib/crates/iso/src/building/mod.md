# Building

Lo que el jugador puede construir además de las defensas: suelos, plantas, talleres, decoración y casas. Es el contenido de `data/building.json` (`schemaVersion` 1), validado contra los items y las entidades al cargar. Un test exige que todo lo que coloca el editor (`/maker`) esté en la lista o sea una defensa; se quedan fuera los animales, la nave, las vetas de mineral y las moscas.

- **Estantes (`BuildGroup`).** La lista va en grupos: `paths` (suelos), `plants`, `workshops` (tienda, herrería…), `decor` y `houses`. Un grupo puede pedir un edificio cerca (`needs`): la decoración, una tienda (`market_stall`); las casas, una herrería (`smithy`). `has_needs` lo busca a `NEEDS_REACH` columnas, y valen tanto los del mundo como los que levantó el jugador.
- **Entradas (`BuildEntry`).** Una entrada pone una entidad, con uno o varios estilos (`Raised::Looks`: las dieciséis formas de árbol frondoso son una sola fila), cambia el suelo de una columna (`Raised::Surface`) o fabrica una herramienta del jugador al momento (`Raised::Tool`: la brújula y el reloj del estante `gadgets`, que no se colocan). Todas cuestan material.
- **Dónde cabe.** `fits_by_hand` usa la regla del editor (`placement_by_hand`) con todos los chunks que toca la huella; `takes_surface` solo acepta suelo seco, sin nada encima y de otro material. `anchor_under` ancla algo de cualquier tamaño con el jugador en medio y lo sujeta hasta que él se aleja; `way_out` da la casilla de al lado más cercana a la que puede salir (mejor en llano y hacia la cámara, para que lo construido no lo tape) e `is_off` dice si ya dejó libres todas sus casillas.
- **Destruir.** `teach_dismantling` enseña al catálogo de items qué devuelve cada estilo al destruirlo: lo mismo que una defensa (`combat::refund_of`). Solo se destruye lo que levantó el jugador (`Entity::is_built`); lo que ya se recolectaba (árboles, rocas) conserva su regla.

Los nombres están en los textos: `building.<id>` y `building.group.<id>.{name,about}`; lo que falta cerca, en `build.needs.<blueprint>`.

## Formato de `building.json`

```json
{
  "schemaVersion": 1,
  "groups": [
    { "id": "paths", "entries": [
      { "id": "road", "surface": "path", "cost": [{ "item": "stone", "amount": 2 }] }
    ] },
    { "id": "houses", "needs": "smithy", "entries": [
      { "id": "hut", "looks": ["hut", "hut_2"], "cost": [{ "item": "wood", "amount": 30 }] }
    ] }
  ]
}
```

## Catálogo de API pública

### `catalog.rs`

- [`parse_building`](catalog.rs) — Parsea y valida la lista contra los items y las entidades que nombra ([`BuildingError`](catalog.rs)).
- [`BuildingCatalog`](catalog.rs) — El contenido validado: `groups`, `entry` y `teach_dismantling`.
- [`BuildGroup`](catalog.rs), [`BuildEntry`](catalog.rs), [`Raised`](catalog.rs) — Un estante, una entrada (`look`, `looks`) y lo que pone.

### `plan.rs`

- [`has_needs`](plan.rs), [`NEEDS_REACH`](plan.rs) — Si lo que pide un estante está cerca.
- [`anchor_under`](plan.rs), [`is_off`](plan.rs), [`way_out`](plan.rs), [`ANCHOR_HOLDS`](plan.rs) — Dónde se ancla bajo el jugador, si él ya salió de ella y por dónde sale.
- [`in_the_way`](plan.rs) — Los ids de lo que ya está en las casillas que cubriría una entidad, para teñirlo de rojo.
- [`fits_by_hand`](plan.rs), [`takes_surface`](plan.rs) — Si cabe una entidad (y a qué nivel) o si se puede cambiar el suelo.
