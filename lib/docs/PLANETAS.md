# Plan: planetas explorables con diversidad biológica procedural

> Estado: **solo plan**. No hay código ni assets nuevos detrás de este documento. Nada de aquí se
> empieza hasta que se pida; la primera fase (más prefabs combinables) es la única con la que se
> arrancaría.

## Objetivo

Que el juego tenga planetas explorables y que cada uno tenga su propia diversidad biológica, sin
tener que diseñar a mano un set de assets nuevo por planeta y **sin perder la calidad gráfica
actual** (acabado clay de Blender, luz del shader, sombras, contorno).

Hoy el mundo ya se ve bien, pero toda la variedad viene de un catálogo fijo: `lib/data/biomes.json`
(`temperate_forest`, `taiga`, `autumn_forest`, `savanna`) reparte árboles ya hechos
(`tree`, `tree_2`, `tree_6`…) con pesos. Para otro planeta habría que dibujar otro catálogo. La
idea es que **cada planeta sea una receta sobre lo que ya existe**.

## Principio

> Lo procedural decide **qué combinar**. La calidad la siguen dando las piezas y el render.

Nada se genera sin revisar dentro del juego: el generador produce un lote en el pipeline de
Blender, una persona elige lo que vale, y al juego solo entran sprites ya renderizados y curados
(atlas normal). Así se evita lo que a veces pasa en tiempo real con una mezcla rara.

## Cómo lo hace No Man's Sky (y qué nos llevamos)

- **Criaturas y plantas por piezas.** Los artistas modelan a mano partes intercambiables (cabezas,
  patas, colas, hojas) sobre esqueletos base. Una semilla elige qué piezas se combinan y con qué
  proporciones, y unas reglas evitan combinaciones absurdas.
- **Paletas por planeta.** Cada planeta toma su gama de colores de una lista de paletas curadas;
  por eso dos planetas con la misma flora se ven muy distintos.
- **Terreno por capas de ruido.** El relieve sale de ruido (montañas, mesetas, cuevas) y el bioma
  decide qué piezas y colores usar.
- **Todo desde una semilla.** El planeta no se guarda: se regenera igual a partir de su número.

**Diferencia con nosotros:** ellos combinan en el momento. Nosotros hornearemos el lote antes y nos
quedaremos con lo bueno, que encaja mejor con un estilo clay donde cada sprite está revisado.

## Lo que ya tenemos (punto de partida)

- **Piezas del kit:** formas de `artifacts/vox/clay/vox_prefabs.py` (exportadas a `lib/assets/prefabs/*.glb`)
  (módulo de 28 vóxeles, 1 de aire por lado, paleta plana sin luz). Familias que ya existen en
  varios colores:
  - Hojas: `leaf_block`, `leaf_block_small`, `leaf_slab`, `leaf_cap`, `leaf_dome`, `leaf_drop`,
    `leaf_beam`, `leaf_column`, `leaf_tuft` en `green`, `dark`, `autumn`, `blossom`, `dry`.
  - Troncos y ramas: `trunk`, `trunk_thin`, `trunk_thick`, `trunk_root`, `branch`, `branch_long`
    en `brown`, `birch`, `timber`, `char`, `dead`; además `palm_trunk`, `frond*`, `stump`, `log`.
  - Roca y mineral: `stone_block/half/small`, `flat_stone*`, `standing_stone*`, `menhir`, `rock_l/s`,
    `pebble_*`, `sinter*`, `ore_*`, `vein_*`.
  - Sotobosque: `grass_tuft*`, `flower_big_*`, `wildflower_*`, `toadstool_*`, `mushroom`, `reed`,
    `thistle*`, `sprout*`, `moss_patch`, `fruit`.
- **Ensamblado:** `artifacts/vox/clay/vox_models.py` arma cada entidad con esas piezas (hoy a mano,
  una por una) y escribe `parts.json` + `data.json` en `lib/assets/<tipo>/<nombre>/`.
- **Render:** `mesh_render.py` (mallas clay en Blender) → `sprite.png` + `normal.png`; `build-atlas.sh` lo
  empaqueta. La luz la pone el shader de la escena, no el sprite.
- **Catálogos:** `lib/data/biomes.json` (qué árboles/plantas por bioma, con pesos) y `entities.json`.
- **Recolección:** `parts.json` + `vox_parts_pack.py` + `vox_debris.py` hacen que cada entidad
  estalle en sus piezas; una entidad generada tiene que seguir cumpliendo ese contrato.

Esto es justo la base que hace falta: piezas bien hechas, una paleta única, y un ensamblador.
Lo que falta es (a) más variedad de piezas y (b) pasar del ensamblado manual a uno **con reglas y
semilla**.

## Capas del plan (de la más barata a la más cara)

### 1. Paleta y luz por planeta

El acabado clay sale de Blender y la luz del juego (`rendering::scene_material`, fases del día en
`PhaseGrade`). Cambiar la rampa de color y la luz da otro planeta **sin tocar una sola forma**:
hojas moradas, agua ámbar, sol rojizo.

- Una **paleta de planeta** mapea los materiales del kit (hoja, tronco, roca, tierra, hierba,
  agua, cielo) a otros colores. Se aplica al renderizar (las formas llevan colores de paleta, así
  que un cambio de paleta no obliga a remodelar) o como tinte en el shader para lo barato.
- Un **grade de planeta** sustituye o modula el de las fases del día: tono del sol, ambiente,
  niebla, color del cielo.
- Las paletas son **curadas** (una lista pequeña revisada a mano, no colores al azar), como en NMS.
- Decisión pendiente: horneada (más calidad, más atlas por planeta) o por tinte en el shader (cero
  atlas extra, menos control). Probablemente tinte para variaciones suaves y horneada para los
  cambios grandes.

### 2. Flora y rocas armadas con piezas, con reglas y semilla

Un **generador de especies** que sustituya al armado manual de `vox_models.py` para la flora:

- **Esqueleto** de la planta (tronco + ramas) y **rellenos** (copa de hojas, frutos, flores)
  combinados con parámetros: altura, grosor, curvatura, simetría, número y ángulo de ramas, qué
  familia de hoja, si lleva fruto o flor.
- **Reglas de compatibilidad** (qué copa va con qué tronco, límites de altura por huella 1x1x2,
  que el modelo quepa en el volumen de su casilla, que no deje piezas flotando) para evitar
  absurdos, igual que NMS.
- **Semilla**: una especie es `(familia, semilla)` y siempre sale igual; el lote de un planeta es
  una lista de semillas.
- Lo mismo para **rocas y cristales**: apilado y desplazamiento de `stone_*`, `rock_*`, `ore_*`,
  `sinter_*`, con inclinación y cuarteado.
- La salida es la misma que hoy: sprite + `parts.json` + `data.json` (huella), de modo que el
  render, el atlas y la recolección por piezas no cambian.

### 3. Mutaciones por bioma

Modificadores que se aplican sobre una especie ya armada, elegidos por las reglas del bioma del
planeta:

- escala y estiramiento (más alto, más achatado, copa ancha);
- partes que **brillan de noche** (reutilizar el sistema de luces puntuales y los materiales
  emisivos de lo que ya hay en la hoguera/lámparas);
- espinas, cuernos, bulbos, raíces expuestas;
- reglas por planeta de **qué combinaciones existen** (un planeta sin árboles altos, otro solo con
  flora baja y hongos grandes).

`lib/data/biomes.json` ya reparte entidades por peso; la mutación se añadiría como datos del bioma
(familias permitidas, rango de parámetros, paleta, densidad), no como código nuevo en el motor.

### 4. Hornear sin conexión y curar

El flujo de producción de un planeta:

1. Elegir/definir la receta del planeta (paleta, grade, familias, mutaciones, reglas).
2. Generar un **lote** (p. ej. 40–80 candidatos) con semillas numeradas.
3. Renderizarlos con el pipeline de Blender (clay, `mesh_render.py`) y montar una **hoja de
   contacto** para verlos juntos y a la luz del juego (la skill `armada-visual-check` ya sirve
   para verlos en escena).
4. **Se elige a mano** qué semillas valen y se descartan las demás.
5. Solo las elegidas entran: sprite + normal + `data.json` + `parts.json` en `lib/assets/`, y se
   regeneran atlas y `entity-parts.json`.

La semilla elegida queda registrada en el catálogo del planeta, así que el resultado es
reproducible y cualquiera puede regenerar el lote.

## Primera fase: ampliar los prefabs combinables

Antes del generador hace falta más material combinable; es la parte más útil por sí sola, porque
también mejora el mundo actual sin planetas. Cada variante se añade a `vox_prefabs.py` (al final
de la paleta si lleva color nuevo: los índices existentes no se mueven) y respeta el módulo de 28.

Piezas propuestas:

- **Hojas:** con agujeros (la luz pasa), con muescas, deshilachadas/rotas, con borde dentado,
  hojas colgantes, hojas en abanico y en espiral, copas de plumero.
- **Troncos:** deformes, torcidos, con bulto o nudo, con hueco, partidos, que se ramifican en Y,
  con raíces aéreas, tronco de dos hebras.
- **Ramas:** curvas, en codo, con rebrote, con espina.
- **Frutos y flores:** racimos, vainas, bulbos, flores de más pétalos, flor colgante.
- **Rocas y cristales:** columnas de basalto, lascas inclinadas, geodas, cristales en grupo,
  arcos pequeños.
- **Sotobosque:** setas gigantes, helechos, lianas, bejucos que cuelgan, coral seco.

Criterios de aceptación de cada pieza:

- encaja en el módulo y se ve bien **en las cinco paletas** del kit de hojas/troncos;
- combina con al menos 3 piezas ya existentes sin dejar huecos feos;
- se ve limpia con el render clay y con el contorno de recolección;
- una prueba en escena (`lib/scenes/<nombre>.json`) la enseña en el PR.

## Fases y orden

1. **Prefabs nuevos** (esta es la que se haría primero): ampliar el kit con las piezas de arriba y
   rehacer 2–3 árboles actuales con ellas para comprobar que se combinan bien.
2. **Paleta/grade por planeta:** prototipo con un segundo planeta solo cambiando color y luz.
3. **Generador de flora por reglas y semilla:** una familia (p. ej. árboles) de punta a punta,
   hasta el atlas.
4. **Mutaciones por bioma y rocas/cristales.**
5. **Terreno por capas de ruido** por planeta (el mundo hoy sale de WFC y biomas; ver
   `WFC-PLACEMENT.md`): encaja después, cuando la flora ya varíe.
6. **Proceso de lotes y curado** convertido en un comando repetible.

Una prueba corta antes de comprometerse: dos planetas distintos hechos solo con los kits actuales
(paleta + reglas de combinación), para ver cuánta diversidad sale sin piezas nuevas.

## Riesgos y preguntas abiertas

- **Memoria del atlas:** cada especie horneada es un sprite; muchos planetas con muchos sprites
  inflan el atlas (ver `armada-mobile-memory` / límites en móvil). Hay que decidir cuántas
  especies por planeta y si se cargan por planeta.
- **Recolección por piezas:** cada pieza nueva que sea `collect` necesita su sprite de escombro
  e icono (`vox_debris.py`, `ink-debris.py`); el test de entidades empaquetadas falla si falta.
- **Paleta horneada vs. tinte:** definir el límite entre ambas (capa 1).
- **Huella y colisión:** una especie generada tiene que declarar su huella (`tiles`) y no
  sobresalir de ella.
- **Fauna:** este plan cubre flora, rocas y color. Criaturas por piezas (como NMS) es un trabajo
  aparte, sobre los modelos animados de conejo, cangrejo y gallina.
- **Determinismo:** la semilla debe dar el mismo resultado en Python (generación) y en lo que el
  motor lea del catálogo; guardar la semilla en los datos, no depender de un RNG del motor.
