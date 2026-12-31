# Pipeline de assets

Cómo se genera un asset de Armada, desde las piezas clay hasta el píxel en pantalla. Todo lo
que se cita aquí está en el repositorio: los modelos y las piezas en `artifacts/`, la
rasterización y el empaquetado del atlas en `lib/scripts/`.

El flujo oficial es **la ruta clay**: el asset se arma en código con piezas reutilizables del kit y se
renderiza a sprite como mallas en Blender. No llama a ningún modelo de imagen y no cuesta nada. Lo único que no pasa
por esa ruta son dos sprites fijos —el patrón de nubes y el téxel blanco de las sombras— y
viven en `assets/` como cualquier otro sprite.

## Dónde vive cada cosa

- **`lib/assets/` es la fuente de todo asset**: sprites, normales, `parts.json`, `data.json`,
  hojas de animación, iconos de ítems, los prefabs y la tipografía (`assets/fonts/`). Se edita aquí (o
  con los generadores de `artifacts/`) y nunca a mano en `content/`.
- **`lib/data/` son los catálogos del juego, escritos a mano**: `entities.json`, `biomes.json`, `items.json`,
  `economy.json`, `combat.json`, `building.json`, `settlements.json` y `wfc.json`. El motor los incluye con `include_str!`.
- **`lib/content/` solo tiene empaquetados y salidas**, todo regenerable y commiteado (el despliegue no regenera
  nada): `images/` (atlas, normales, hojas, `cloud-shadow.png`), `json/` (`assets.manifest.json` y
  `entity-parts.json`), `volumes/`, `ui/` (`export-ui.cjs`), `sounds/` (`tools/sound-export`) y `fonts/`
  (copia de `assets/fonts/`). No se edita: se vuelve a generar.

```
artifacts/vox/clay/vox_prefabs.py              las piezas del kit (formas)   → lib/assets/prefabs/*.glb (mallas, para verlas)
artifacts/vox/clay/vox_models.py, vox_buildings.py  las entidades armadas    → parts.json + data.json
artifacts/vox/clay/vox_turrets.py  las torres que apuntan: cuerpo y máquina en 16 giros → assets/turret/
artifacts/vox/clay/terrain_clay.py             hierba, tierra, arena, nieve, hielo, caminos → lib/assets/<suelo>/block*/sprite.png
artifacts/vox/clay/grass_clay.py               adornos Clay sobre la hierba  → lib/assets/grass/block_*/sprite.png
        │
        ▼
artifacts/vox/clay/mesh_render.py + mesh_lib.py (Blender)   formas → mallas clay → sprite sobre el lienzo de plantilla
        │
        ▼
lib/assets/<tipo>/<nombre>/{sprite.png, normal.png, data.json}
        │
        ▼
lib/scripts/build-atlas.sh            rasterize.py → pack_atlas → atlas.png + assets.manifest.json
        │
        ▼
cargo build                           el manifiesto va dentro del binario (include_str!)
```

**Un asset es una carpeta.** `lib/assets/<tipo>/<nombre>/` guarda todo lo suyo: `sprite.png` (el color,
sin luz), `normal.png` (su mapa de normales), `data.json` (`id`, `name` —lo que el maker enseña— y
`tiles`, la huella, p. ej. `"2x1x2"`) y, si es una entidad armada, `parts.json` (las piezas de las que se
armó, con la forma y el giro de cada una).

**Desde 0.87.0 las piezas del kit son mallas, no vóxeles.** Cada forma de una pieza (caja redondeada,
elipsoide, cilindro, girada o inclinada) se hace sólido clay directamente en Blender (`mesh_lib.py`); las
entidades, sus reflejos, el debris, los iconos y los adornos de hierba se renderizan así (`mesh_render.py`,
32 muestras con denoise). Las sombras de volumen (`vox_shadow.py`) se muestrean de las mismas formas.
Para una pieza curva usa `rod` (cilindro de pie o tumbado), `ball` (elipsoide) o `shape`/`rot`/`posed`. Nunca armes una forma con filas de cubitos o puntos seguidos: una rama, un tallo o una hoja de hierba es `stick` (palo entre dos puntos, con cualquier inclinación) o `bent` (varios palos que se meten uno en otro siguiendo una curva); un arco, un aro o un disco es `arc`, `ring` o `disc` (un cilindro entero); una hoja o fronda es `leaf_arc` (elipsoides aplanados en curva) y una piedra girada es `posed` con `rot_z` (así se arma el brocal redondo del pozo). Los cascos de barco salen de `hull`/`strake` en `vox_buildings.py`: tablas curvas solapadas.
**Desde 0.88.0 no queda ningún `.vox`** (ni lector ni escritor): el terreno, las escaleras, el cangrejo,
el conejo, las herramientas y los modelos de /space también salen de mallas (sección 2, «Sin vóxeles»).
El juego busca el sprite por `/assets/<tipo>/<nombre>.png`
(la carpeta y `sprite.png` son cosa del empaquetador: `rasterize.py` y `pack_atlas.rs`), así que
`entities.json` y el manifiesto no cambian. `artifacts/vox/clay/asset_tree.py` dice dónde va cada
archivo; los generadores lo usan. Las hojas de animación (jugador, conejo,
cangrejo, gallinas) no son carpetas de sprite: solo su rejilla `<hoja>.json` junto al tipo. Los iconos viven en
`lib/assets/item/<id>/` (`bare.png`, su render desnudo, y `data.json`, con la pieza de la que sale). Las piezas del
kit se exportan a `lib/assets/prefabs/` (como `.glb`) para verlas. Las carpetas sin `sprite.png`
no son sprites: `rasterize.py` las ignora. El test `no_voxel_model_is_left_anywhere` falla si vuelve un `.vox`.

Los sprites que no salen de un generador (el agua, la sombra blanca y el patrón de nubes) son fijos: el PNG que hay en `assets/` es la fuente y se cambia reemplazándolo. Los demás se regeneran con `artifacts/vox/clay/vox_models.py --render` / `vox_buildings.py --render` o con su generador.

## 1. El lienzo de plantilla

Todo asset se dibuja sobre el mismo lienzo, que depende sólo de su huella `along x across x high`
(casillas a lo largo, a lo ancho y bloques de alto):

- ancho = `512 * (along + across)`
- alto = `256 * (along + across) + 341 * high`

Un bloque de terreno 1x1x1 mide 1024 × 853: el techo es el rombo `(512,0) (1024,256) (512,512)
(0,256)` y las caras bajan 341. El motor mide la caja de tinta sobre ese lienzo
(`pack_atlas`), así que **un asset que no respete el lienzo sale desplazado o con otro tamaño**.
El atlas guarda 320 px por casilla; la resolución del fichero fuente da igual mientras conserve
la proporción del lienzo. (Excepción: las reflexiones del agua, que no rellenan un bloque sino
una banda bajo la línea de agua — ver sección 4.)

La huella se declara en un `<nombre>.json` junto al fichero: `{"tiles": "2x1x2"}`. Obligatorio
cuando la huella no es 1x1x1 (o cuando la huella declara `reflection`).

**Huellas de n×m casillas.** Una entidad puede ocupar un rectángulo: `shape.length` casillas a lo largo
de `axis` por `shape.width` filas a lo ancho (hacia `+y` con el eje `x`, hacia `+x` con el eje `y`),
con la casilla ancla en una esquina. `collision` y `placement.surfaces` traen un valor por casilla a
lo largo del eje (se repite en cada fila) o uno por casilla de toda la huella, fila a fila desde la
del ancla (la casa con jardín: `[1, 1, 1, 1]`). El `tiles` del
sprite es `<casillas en y>x<casillas en x>x<alto>` (`3x2x2` = 2 en x, 3 en y); el lienzo y el
modelo se dibujan desde la esquina lejana (`x+nx-1, y+ny-1`), y el motor corta el dibujo en una
franja por columna de pantalla que cubre la huella (`nx + ny - 1`), cada una con la clave de
profundidad de la casilla más lejana de esa columna. Hoy ninguna huella pasa de 2 casillas por lado
(el límite de 256 vóxeles por eje era del `.vox`, que ya no existe).

## 2. La ruta clay (el flujo oficial)

Una entidad no se dibuja: **se arma con piezas reutilizables del kit** (un bloque de hoja, un
tramo de tronco, una fruta) y el modelo armado se renderiza a sprite. Todas las entidades
comparten las mismas piezas, la misma paleta y la misma luz, y por eso se ven de la misma
familia. La especificación completa (medidas, estilo, paleta, kit y cómo crear piezas) está en
la skill `armada-voxel-assets`; aquí va el resumen operativo.

### Piezas

`artifacts/vox/clay/vox_prefabs.py` define las piezas (y las exporta a `lib/assets/prefabs/*.glb`): bloque de hoja, tronco, rama,
fruta, flor… La unidad de medida sigue llamándose vóxel: son 4 unidades de plantilla (una casilla, 128 vóxeles; un bloque de alto,
85), las piezas encajan en un módulo de 28 vóxeles y dejan 1 vóxel de aire por lado, y todas
las piezas usan la misma paleta (un color por material, plano, sin luz horneada).

### Modelo

`artifacts/vox/clay/vox_models.py` arma las entidades con las piezas (los trece árboles, el arbusto, los
tres bosquecillos en sus dos orientaciones, las tres piedras pequeñas `rock_small*` y las dos
piedras medianas `rock_medium` y `rock_medium_2`); sus sprites quedan en `lib/assets/<tipo>/<nombre>/`. El modelo ocupa
**el volumen entero de su huella** (128 × 128 × 170 para un árbol 1x1x2), con el pie en el
centro del suelo de la casilla ancla.

### Cómo se arma, en JSON (`parts.json`)

Cada pieza lleva `collect`: si se queda flotando como ítem al recolectar la entidad. Por defecto lo es toda pieza que algún ítem de `items.json` declara en `pieces`; para dejar una de adorno, `put(..., collect=False)` en el modelo (los hongos pequeños de `mushrooms`) y `vox_models.py --parts` + `vox_parts_pack.py`.

Cada modelo de `vox_models.py` y `vox_buildings.py` escribe en su carpeta un
`parts.json` (en la carpeta del asset) con **las piezas del kit de las que se armó**: por pieza,
su nombre (`trunk`, `leaf_block`…), el vóxel donde está plantada (`at`: el medio de su huella, sobre su
punto más bajo, en vóxeles desde el pie de la casilla ancla) y sus cajas (`c` centro y `h` medios
tamaños, en vóxeles desde `at`, y `color`). `vox_prefabs.piece()` marca cada instancia y `parts_of`
las agrupa una vez colocadas con `moved`, `turned` y `spun`; una caja suelta del modelo cuenta como una
pieza llamada `box`. `python3 vox_models.py --parts` escribe solo estos JSON.

`python3 artifacts/vox/clay/vox_parts_pack.py` junta los de las entidades con regla de recolección en
`items.json` en `lib/content/json/entity-parts.json` (por pieza: nombre, dónde está, su sprite `debris/p_<hash>`, el hash de sus cajas, y `collect` si al talar queda flotando como ítem), que el juego lee (`iso::debris::parse_parts`) para
hacer estallar la entidad en sus piezas al recolectarla. Se busca por el sprite (`tree/block_2`). `python3 artifacts/vox/clay/vox_debris.py` renderiza con Blender (clay, 32 muestras, unos 7 s cada una) un sprite por pieza distinta que falte en `lib/assets/debris/` (con nombres, esos aunque existan), con el origen de la pieza en el pie de la casilla; una pieza más ancha que una casilla va en un lienzo 2x2 y movida 64 vóxeles (`shift` en el JSON). Las piezas `collect` se renderizan igual, sin contorno, y `python3 lib/scripts/ink-debris.py` les dibuja el mismo contorno de tinta de los iconos (`build-ui-icons.py`) desde su propio `p_<hash>/sprite.png` hacia `lib/assets/debris/i_<hash>/`, para distinguir lo recolectable del escombro. Después `build-atlas.sh` y recompilar. Al
añadir una entidad recolectable hay que regenerar todo; el test
`the_packed_entities_read_and_cover_every_harvestable_sprite` falla si falta alguna.

`artifacts/vox/clay/vox_buildings.py` hace lo mismo con lo construido (las cinco piedras rúnicas,
las tres casas y los edificios, los de dos casillas en sus dos orientaciones) con las piezas de
piedra y de construcción: muros y tejados sobre el mismo módulo de 28.

`artifacts/vox/clay/vox_icons.py` renderiza los iconos **desnudos** de cada ítem y herramienta a `lib/assets/item/<id>/bare.png`: el icono de un ítem es su modelo de malla propio en `ITEMS` (troncos, guijarros, hojas, hongo…, con piezas curvas: `stick`, `blob`, `rod`, `ball`), ampliado hasta llenar la casilla; un ítem sin modelo usa la pieza `collect` que el juego suelta por él (`FACE` fija otra). El de una herramienta es su modelo (`vox_tools.py`: palo redondo, cabezas curvas con `arc`) girado entero, sin escalones. Ese mismo modelo es el que lleva el jugador en la mano: `player_model.py` lo arma con la geometría de `mesh_lib.py`, así que tras cambiar una herramienta hay que volver a dibujar su hoja `chop_<id>` (unos 3 min cada una). El **contorno de tinta** (`#1a120d`, el `--ac-ink` del kit) no se hornea en esos renders: `lib/scripts/build-ui-icons.py` lo dibuja al recortar, igual para todos (ítems y herramientas), con ancho y ondulación como constantes (`OUTLINE`, `WOBBLE`), así que cambiar la línea nunca obliga a volver a renderizar. Tras cambiar un icono o el contorno: `python3 lib/scripts/build-ui-icons.py` y `node lib/scripts/export-ui.cjs`.

El **guante de la guía** es el único icono animado: `artifacts/vox/clay/vox_glove.py` posa la misma mano en ocho fotogramas de un toque (`lib/assets/hand/glove/tap_<n>.png`) y `python3 lib/scripts/build-ui-icons.py glove` los entinta en la hoja `lib/content/ui/items/glove.png`, con la yema siempre en el mismo punto de la celda (`GLOVE_HOT`, repetido en `src/ui/glove_draw.rs`).

`artifacts/vox/clay/terrain_clay.py` genera todo el terreno de suelo: hierba
(`grass/block.png` y `block_2..4.png`), tierra (`ground/block.png`, `block_2..3.png`), arena
(`sand/block.png`, `block_2..3.png`) y los 16 caminos (`path/block_0..15.png`, uno por máscara
de conexión). La hierba que linda con tierra usa además los 15 bloques `groundedge/block_1..15.png`
(clase `GroundEdge`): un Wang de esquinas, donde cada esquina de la casilla toca tierra o no y el
lecho de tierra sigue el campo bilineal de esas cuatro esquinas, con un temblor periódico por casilla;
dos casillas que comparten un lado comparten sus dos esquinas, así que sus lechos casan
(`ground_edge_mask` en `iso::terrain`, `TerrainFrames::ground_edge` en el cliente). Los caminos que lindan con tierra no tienen variante propia: encima de su bloque se dibuja un parche
de tierra transparente (`groundedgelayer/block_1..15.png`, clase `GroundEdgeLayer`, mismo campo de esquinas
pero con el lecho un poco más corto para no entrar en el del camino), y el cliente lo pone con
`TerrainFrames::ground_edge_layer`. El parche asoma un pelo sobre el borde de la casilla y lleva terrones de tierra
sobre los tufos de hierba que cruzan el borde, para que no quede ninguna costura verde. Son terreno como las gradas: masa de borde a borde de la casilla, render clay
encima del de cubos duros. La hierba gotea sobre la tierra y lleva tufos (césped en z = 79); la
tierra, terrones y guijarros (z = 81); la arena, una costra más clara, ondas bajas y alguna
concha (z = 81); el camino es la hierba con un lecho de tierra hundido a z = 78 que llega al
centro de cada borde unido con 66 de ancho. Nada pasa de z = 85.

**Empalman sin corte**: el patrón es periódico (lo que sale por un borde entra por el opuesto) y
lo que cruza los bordes sale de una semilla por material, común a todas sus variantes; solo el
interior cambia. El terreno alterna las variantes casilla a casilla donde no hay adorno
(`PLAIN_LOOKS` en `src/terrain/terrain_view_appearance.rs`). El clay se modela sobre un margen
de las vecinas y se recorta a la casilla con una caja booleana (`mesh_lib.boolean`): el techo con
margen por los cuatro lados, los lados con margen solo detrás, y se componen por la máscara del
rombo de la superficie.

La tierra tiene además cuatro **looks propios** que salen del mismo script con los mismos bordes
(`GROUND_TOPS`): `ground/block_dark.png` (manchas de tierra más honda), `block_stones.png` (losas medio hundidas y
grava), `block_damp.png` (hondonada húmeda con agua y una mata de junco) y `block_dry.png`
(matas de hierba seca). Como cada uno es un bloque entero, su caja de tinta es la del bloque
llano; el terreno los reparte casilla a casilla (`GROUND_TOPS` en
`src/terrain/terrain_view_appearance.rs`, ~30 % de la tierra), no por manchas de ruido como la
hierba: la tierra sale en parches pequeños y las manchas dejaban algunos sin ninguna variante. Colores nuevos: `SOIL_DEEP`, `SOIL_WET` (`CRACK` quedó sin uso al quitar la tierra agrietada).

`artifacts/vox/clay/grass_clay.py` arma las variantes del techo de hierba encima de ese bloque
(se rehace después de él): lo que se arma con piezas del kit es el adorno (flores, hojas caídas,
guijarros, setas), de pie en z = 0 de un volumen 1x1x1, y su render se compone encima del bloque
con un desplazamiento de −(341 − 24) px del lienzo: un bloque menos los 6 vóxeles que el césped
queda bajo el tope.
Sus sprites sustituyen a las variantes del bloque.

### Sprite

`artifacts/vox/clay/mesh_render.py` renderiza las formas de un modelo (un JSON con sus cajas, en unidades
del kit) como mallas clay con Blender (Cycles) sobre el lienzo de plantilla; `vox_models.py`,
`vox_buildings.py`, `vox_debris.py` y `vox_icons.py` escriben ese JSON y lo llaman por cada sprite:

```sh
python3 artifacts/vox/clay/vox_models.py --render tree_7      # arma, renderiza y escribe la carpeta
python3 artifacts/vox/clay/mesh_render.py shapes.json sprite.png [--samples N] [--below]
```

Vale Blender o el módulo de pip (`pip install bpy`). En macOS basta con tener
`/Applications/Blender.app`. `mesh_lib.py` hace las mallas y la escena; `vox_render.py` solo guarda
la escena común (cámara, cielo, material clay y el pase de normales). Cámara ortográfica a 45° y 30°
(el 2:1 de las casillas) con el modelo aplastado a √(2/3) de su alto, porque un bloque del juego
mide 341 sobre 512; sin sombra en el suelo, que la dibuja el juego.

**Sin luz y con mapa de normales.** El sprite sale sin sol —solo un cielo blanco uniforme, o sea
el color de paleta con la oclusión ambiental entre piezas— y junto a él `normal.png` (`<sprite>.normal.png` si el PNG no está en una carpeta de asset), la
misma vista con la normal de cada píxel como color (`rgb = normal * 0.5 + 0.5`, en los ejes del
modelo: x hacia abajo a la derecha en pantalla, −y hacia abajo a la izquierda, z arriba, tras el
aplastado) y el alfa del sprite. El juego pone la luz: el shader de la escena
(`rendering::scene_material`) ilumina cada píxel con `AMBIENT + sol * max(n·sol, 0)`, donde el sol
es el de la fase (el mismo que da la dirección de las sombras: `rendering::grade::PhaseGrade::sun`)
y la ecuación está calibrada para que al mediodía salga lo que salía horneado (techo 1, cara
derecha 0,93, izquierda 0,64); además las hogueras cercanas aclaran las caras que las miran y
oscurecen las de atrás. También
llevan mapa el terreno (`terrain_clay.py`, `grass_clay.py`, `vox_stairs.py` componen el mapa igual
que el color), los escombros y las piezas con contorno (`ink-debris.py` copia el mapa de la pieza),
y las hojas del jugador (`player_model.py`), el conejo, el cangrejo y las gallinas
(`chicken_render.py`): esas hojas se dibujan sin luz y dejan al lado `<hoja>.normal.png`.
`pack-normals.py` ensancha la textura de cada hoja que tiene mapa (color a la izquierda, normales a
la derecha; el vértice lleva `normal.x = SHEET_NORMALS` y el shader lee en `uv + 0.5`). Lo que no
tiene mapa se dibuja como está (`normal.x = UNLIT`). `rasterize.py` lleva cada `.normal.png` a la resolución del atlas y `pack-normals.py` los
empaqueta en cada página del atlas (`atlas.png`, `atlas-1.png`…), debajo del color de esa página y a
mitad de tamaño (cuesta una cuarta parte de memoria; el alfa 0 de un píxel dice «sin mapa»). Una página
tiene 4096 px de ancho y 2730 filas de color; el color ocupa los dos tercios de arriba y el normal del
texel (x, y) está en (x / 2, 2730 + y / 2), de modo que el shader lo lee con `(u / 2, 2/3 + v / 2)` en
cualquier página. Ninguna página pasa de 4096 px por lado, el límite de textura de las GPU móviles
más modestas. Al cargar, si la GPU admite una textura de al menos 8192 px (`GL_MAX_TEXTURE_SIZE`),
las páginas se pegan en una sola textura (`iso::assets::atlas_grid`: 2 × 2 para cuatro) y todo el atlas
se dibuja en un lote, como cuando era una imagen; si no, cada página es su textura. El shader recibe
cuánto ocupa una página en la textura (`PageUV`) para hallar las normales en cualquier caso. El manifiesto direcciona el atlas como una sola imagen alta (el `y` de un frame
dice en qué página está; nunca cruza dos).
`VOX_SAMPLES=N` fija las muestras de Cycles sin tocar el comando (por omisión 32: con el
denoiser, 96 no cambia ni 1/255).

Acabado clay: cada forma es una malla redondeada con una ligera irregularidad de arcilla amasada y
un material mate con algo de brillo y de luz que cala; las piezas no se funden entre sí (cada una
sigue siendo un trozo suelto, el que sale como escombro). Cada sprite tarda de 10 a 60 s en CPU.

### Sin vóxeles (0.88.0)

Lo que en 0.87.0 aún pasaba por `.vox` también es malla:

- **Terreno** (`terrain_clay.py`): la masa del bloque son losas duras (`mesh_lib.solid`, sin
  redondeo), los relieves de cara (goteos de hierba, costras) sobresalen `RELIEF` (0,8) y se
  recortan en los planos de la casilla; los lechos hundidos (caminos, charcos) son `Sink`: un
  contorno suave de su máscara (`mesh_lib.outlines`) que se resta con booleano y se rellena con sus
  capas. Después `melt` (Remesh + Smooth, recolorea por la cara más cercana), `paint` (colores por
  caja redondeada y parches), el recorte booleano a la casilla y la irregularidad clay.
- **Gradas** (`vox_stairs.py`): la masa fundida con `melt` y las piedras del adorno como objeto aparte,
  para que sigan redondas.
- **Cangrejo y conejo** (`crab.py`, `rabbit.py`): `models()` da las formas de cada pose y se
  renderizan como objetos de `mesh_lib`; ya no hay `states/`.
- **Herramientas en mano**: `player_model.py` las arma desde `vox_tools.py` (solo librería).
- **/space** (`artifacts/vox/space/`): `space_models.py` arma nave, meteoritos, planeta, nubes,
  estrella y portal con formas del kit; `space_mesh.py` los convierte en malla con Blender (un
  material por color, triangulado y diezmado a su presupuesto) y escribe los `.mesh` (AMSH) de
  `lib/content/space/`. La nave es la misma `vox_prefabs.ship()` de la nave estrellada del spawn.

`vox_lib.py` queda solo con la matemática de las formas (distancia firmada y caja).

### Motor

Como cualquier PNG: `scripts/build-atlas.sh` (sección 4), y recompilar: el binario lleva el
manifiesto dentro, y con un atlas nuevo y un binario viejo los sprites salen recortados.

## 3. Los sprites: `assets/`

Todos los sprites son PNG y la huella se declara en un `.json` al lado cuando no es 1x1x1. Todo vive en una sola carpeta:

- `lib/assets/` — el terreno (hierba, tierra, arena, caminos, agua), los sprites
  creados por la ruta clay (árboles, arbusto, bosquecillos, el bloque de hierba y sus
  variantes con adornos, las piedras rúnicas, las casas y los edificios,
  `artifacts/vox/clay/vox_buildings.py`; el terreno de suelo —hierba, tierra, arena y caminos— sale de
  `artifacts/vox/clay/terrain_clay.py`) y los dos sprites fijos que no pasan por la ruta clay: el
  patrón de nubes (`assets/cloud/cloud-shadow.png`) y el téxel blanco que el agua y las sombras
  necesitan (`assets/shadow/white.png`).

Las cuatro gradas (`assets/stairs/block_{px,py,nx,ny}.png`) salen de
`artifacts/vox/clay/vox_stairs.py`. Son terreno, no entidad: la masa son prismas rectos de
borde a borde de la casilla (sin redondeo ni aire a los lados) y encima van piezas del kit; el
sprite compone el render clay sobre el render de cubos duros de la masa sola, para que la
silueta sea la casilla entera y los bloques empalmen.

Un asset se arma en código con `artifacts/vox/clay/vox_models.py` (`vox_buildings.py` si es algo construido, `artifacts/vox/clay/grass_clay.py` si es un adorno del techo de hierba), se renderiza a un PNG en su carpeta y se regenera el atlas (`scripts/build-atlas.sh`). El generador es la fuente y el PNG, su salida.

## 4. Entrada al motor

```sh
scripts/build-atlas.sh
```

1. `scripts/rasterize.py` reescala cada PNG a 320 px por tile y corta las hojas del jugador
   celda a celda; las pre-renderizadas con `artifacts/vox/player/player_render.py` o
   `artifacts/vox/player/player_model.py` viven junto a su rejilla, en `lib/assets/player-16/<hoja>.png` (con `<hoja>.normal.png`).
2. `pack_atlas` recorta cada sprite a su tinta, los coloca en estanterías en
   `content/images/atlas.png`, `atlas-1.png`… (páginas de 4096 px de ancho, cada una dentro del límite de textura de la GPU móvil) y escribe
   `content/json/assets.manifest.json` con el frame y el `InkBox` de cada uno. La huella
   siempre viene del `.json` al lado (o es 1x1x1 por defecto); la tinta se mide de la silueta
   opaca sobre el lienzo declarado — el canvas del asset para los ordinarios, el borde de la
   obra para las reflexiones (`reflection`).
3. `scripts/lite-atlas.py` vuelve a empaquetar todo a mitad de tamaño para los móviles (ver abajo).
4. `content/images/cloud-shadow.png` (el patrón de las nubes) se copia tal cual al empaquetar;
   es un PNG commiteado, no se genera en el empaquetado, porque el empaquetador recorta el
   borde transparente de cada sprite y un patrón recortado dejaría de repetir.

#### El arte de los móviles y qué pasa cuando crece

Un móvil dibuja una casilla a unos 176 px y el atlas guarda 320, así que carga una copia a mitad de tamaño:
`content/images/lite/` (atlas y hojas) con los marcos en `content/json/assets.lite.json`. Ocupa la
cuarta parte de la memoria de la GPU y el atlas cabe en una sola página de 4096 px, es decir, un lote en
cualquier GPU. La elige `iso::assets::wants_lite_atlas`: puntero táctil, o un escritorio cuya GPU no puede
juntar las páginas del atlas completo en una textura. Una escena la pide con `"lite": true`.

Los bloques de suelo pierden en la copia el bisel de un texel de su contorno, que a mitad de tamaño dibujaba
una línea en cada unión.

Cuando el arte crezca:

- `build-atlas.sh` dice cuánto ocupa la página ligera y avisa al pasar del 95 %.
- Si no cabe en una, abre otra y manda a ella lo que menos se dibuja (`SELDOM` en `lite-atlas.py`: escombros,
  torretas y defensas). Donde la textura máxima es de 8192 px o más, las páginas se juntan y sigue habiendo un
  lote; solo las GPU de 4096 px cambian de textura, y solo cuando se dibuja algo de la segunda página.
- El límite es de cuatro páginas ligeras (juntas en 8192 px): un test de `iso::assets::lite` falla si se
  pasa, y ahí toca cargar por bioma o por momento del juego en vez de todo al arrancar.
- Las hojas de animación pesan más que el atlas y cada una es su textura: una herramienta, un ayudante o un
  enemigo nuevo suma memoria aunque el atlas no se mueva.

El atlas y `content/` están commiteados: el despliegue no regenera nada. Si cambias un sprite o un
modelo, regenera el atlas, commitea `atlas.png` + manifiesto y recompila (`cargo build`): el
binario lleva el manifiesto dentro, y con un atlas nuevo y un binario viejo los sprites salen
recortados.

### El reflejo en el agua

Cada entidad colocada que sale de un modelo lleva en su carpeta `reflection.png` y `reflection.normal.png`: la vista de
su parte de abajo, que es lo que muestra el agua. Salen de `python3 artifacts/vox/clay/vox_reflections.py`
(`mesh_render.py --below`: el modelo vuelto del revés sobre su base y visto por la misma cámara, sobre el lienzo del
propio asset). `rasterize.py` los empaqueta como un asset aparte, `<tipo>/<nombre>-reflection`, con la huella del
original, y `pack_atlas` baja su caja de tinta una altura de asset para que cuelgue de la línea de agua. El juego
dibuja ese sprite (`reflect_entity`) y, si una entidad no lo tiene (jugador, animales, NPCs), vuelve a voltear el sprite.
Al cambiar un modelo, vuelve a correr `vox_reflections.py <tipo>/<nombre> --force`.

### Una entidad nueva, de principio a fin

1. Pieza nueva del kit, solo si hace falta: `vox_prefabs.py` (color al final de `PALETTE`), que escribe `lib/assets/prefabs/`.
2. Modelo: función + entrada en `MODELS` de `vox_models.py` o `vox_buildings.py`
   (`"nombre": (función, (x, y, bloques), "<tipo>/block_<nombre>.png")`); huellas `NxM` con N>1 llevan dos modelos, uno por eje.
3. `python3 artifacts/vox/clay/vox_models.py --render <nombre>`: crea `lib/assets/<tipo>/block_<nombre>/` con
   `parts.json`, `data.json`, `sprite.png` y `normal.png` (este último entra solo en las páginas del atlas con `build-atlas.sh`).
4. Blueprint en `lib/data/entities.json` (`id`, `asset.sprite`, `shape`, `placement`).
5. Dónde crece: un bioma de `biomes.json` o un peso en `wfc.json` (obligatorio si ningún bioma la reclama); poblados en `settlements.json`.
6. Si se recolecta: `harvest` e ítems en `items.json`, luego `vox_parts_pack.py`, `vox_debris.py`, `ink-debris.py` y, para un ítem nuevo, `vox_icons.py --render` + `build-ui-icons.py`.
7. `vox_shadow.py`, `build-atlas.sh` y recompilar `iso-core`.
8. Escena en `lib/scenes/` para las capturas del PR, `cargo test --workspace --locked`, contadores a mano
   (`entities_catalog_test.rs`, `manifest.test.rs`, `wfc_catalog_test.rs`) y subir `version` en `lib/Cargo.toml`.

## 5. Verificación

- `cargo test --workspace --locked`: los contadores de `manifest.test.rs`,
  `entities_catalog_test.rs` y `wfc_catalog_test.rs` hay que moverlos a mano al añadir assets.
  `terrain_view_appearance.rs` comprueba que cada techo de hierba mide lo mismo que el bloque
  llano — la composición de `artifacts/vox/clay/grass_clay.py` lo respeta por construcción (los adornos se quedan
  dentro de la silueta del bloque).
- La skill `armada-visual-check` (una escena `blank` con la entidad a una casilla del jugador,
  de día) es la comprobación visual real: que la sprite esté plantada en su casilla, que la
  sombra del juego salga de su pie y que el tamaño case con vecinas.

## 6. El pipeline del jugador

Las hojas del jugador son render 3D del modelo, no dibujo ni voxel:

- El modelo vive en `artifacts/vox/player/model.npz` (extraido de `artifacts/vox/player/model.glb` con `build_player_model.py`, que corre dentro de Blender o con el módulo `bpy` y sin argumentos lee y escribe junto a sí mismo), con un color y una ponderación de seis huesos por vértice
  (cuerpo, cabeza, dos brazos, dos piernas).
- `artifacts/vox/player/player_model.py` lo dibuja con numpy y Pillow (sin Blender), hueso a hueso en su sitio:
  compone el render de cada celda de cada hoja (walk, idle, jump, climb, flip, swim, jetpack, gather, chop, throw, throw_walk, cast) en
  `lib/assets/player-16/<hoja>.png` y `<hoja>.normal.png`, posiciones exactas de la rejilla. La hoja del jetpack
  dibuja la mochila de `monkey.jetpack()` sobre el cuerpo de pie y conserva solo lo que el cuerpo no tapa.
- Los módulos de poses (`player_walk.py`, `player_idle.py`, …) y `monkey.py` son la librería de poses y
  geometría: `player_model.py` y `player_render.py` los importan. No dibujan nada por sí mismos.
- `scripts/rasterize.py` corta las celdas de cada hoja en `sheets/player-16_<hoja>/<fila>-<col>.png`
  dentro del directorio de trabajo del empaquetador, leyendo la rejilla de los `.json` de
  `assets/player-16/` (`cell`, `frames`, `facings`, `poses`).
- `pack_atlas` mete cada celda en `content/images/player-16_<hoja>.png` (textura propia por hoja, no el
  atlas compartido), con la rejilla descrita en el manifiesto, esquema 2: `facing * columns + pose`.

### Los clips grabados (lanzar, hechizo, zarpazo, golpe y caída)

`artifacts/vox/player/player_clips.json` guarda, por fotograma elegido, lo que giran y se desplazan los huesos de
cinco clips de captura: `throw`, `cast`, `claw`, `hurt` y `fall`. `player_clips.py` lo pasa a los seis huesos del mono:
el mono tiene brazos y piernas de una pieza, así que cada miembro apunta de su raíz a su punta, y `KEPT` dice
qué parte del giro del cuerpo se queda para que siga plantado. De ahí salen las hojas `throw`, `throw_walk` (torso del
lanzamiento sobre las piernas de `walk`) y `cast` del jugador y `strike` y `fall` de los enemigos. Para cambiar una
pose se elige otro fotograma en el JSON; las hojas se rehacen con `player_model.py throw throw_walk cast` y
`enemy_model.py`.

### El cangrejo (NPC de playa)

El cangrejo también va en hojas, por la ruta clay: `artifacts/vox/crab/crab.py` lo arma
con cajas del kit (`vox_prefabs.box`, paleta del kit, sin suelo propio) y, con `--render`
(Blender o el módulo `bpy`), renderiza las mallas de cada pose en las 16 direcciones con el
acabado clay de `mesh_lib`, girando el modelo sobre
su pie con el sol fijo. Salen `lib/assets/crab/{idle,walk}.png` y sus rejillas
`lib/assets/crab/{idle,walk}.json`: `idle` (8 poses, pinzas y respiración) y `walk` (columna 0
de pie y dos zancadas de 4 poses: el cangrejo corretea de lado). `rasterize.py` corta cualquier
`<tipo>/<hoja>.png` que tenga su `<hoja>.json` al lado, y `pack_atlas` da a cada hoja su textura
(`content/images/crab_<hoja>.png`). Se dibuja a la escala de su hoja (no a `PLAYER_SCALE`).
Tarda ~2 min en 4 núcleos.

### El conejo (NPC de pradera)

El conejo sigue la ruta del cangrejo: `artifacts/vox/rabbit/rabbit.py` lo arma con cajas del kit
(pelaje `FUR`, vientre blanco, orejas rosadas) y, con `--render`, renderiza las 16 direcciones con el acabado clay.
`--preview` renderiza solo una dirección de cada pose en `lib/target/rabbit-preview.png` para juzgar
el modelo en segundos. Salen `lib/assets/rabbit/{idle,walk,jump}.png` y sus rejillas
`lib/assets/rabbit/*.json`: `idle` (8 poses, sentado: nariz, orejas, flancos), `walk` (columna 0 sentado y
dos saltitos de 4 poses) y `jump` (las cinco fases del salto grande, en el orden del jugador:
takeoff, rise, apex, fall, landing). A diferencia del cangrejo mira hacia donde va. Tarda ~2 min.

### Los enemigos de las hordas

`artifacts/vox/enemies/enemy_model.py` los saca del **cuerpo del jugador** (`player/model.npz` con sus pesos de
hueso): escala lo que cuelga de cada hueso, repinta pelaje, cara y ojos y les cuelga formas del kit (cuernos,
cresta, colmillos y placas de roca, corona). Usan las poses del jugador: `walk` (columna 0 de pie y 8 de paso)
y las de los clips grabados: `strike` (guardia, amague, zarpazo ×2 y vuelta) y `fall` (encogerse, perder pie,
volar, tocar el suelo y tendido), en 16 direcciones y a 0,8 de su resolución; el juego los
agranda (`RAIDER_SCALE`). `python3 enemy_model.py --cell grunt walk 14 3 out.png` pinta una celda para mirarla;
sin argumentos salen todas las hojas en `lib/assets/raider-<tipo>/`. Después, `scripts/build-atlas.sh`.

`helper_model.py`, a su lado, hace igual a los **ayudantes** de la cabaña (hondero, curandera y albañil): ojos y
orejas del mono, ropa de su oficio, a 0,6 de la resolución del jugador (`lib/assets/helper-<tipo>/`,
`HELPER_SCALE`): `walk` y `strike` en 16 direcciones, y `idle`, `jump`, `climb` y `swim`, con las poses del
jugador, en 8 (`TURNS`). `python3 helper_model.py idle jump` saca solo esas hojas.

### La gallina y la gallina marrón (NPC de poblado)

Las gallinas se dibujan con el renderer de arcilla del jugador (`artifacts/vox/player/player_render.py`,
cajas redondeadas fundidas en una sola masa suave), no con el flujo de Blender: `artifacts/vox/chicken/chicken_render.py`
sustituye las piezas del mono (cuerpo ovoide, cabeza, pico, cresta, papada, alas pegadas, cola, patas amarillas)
y usa las rejillas del jugador, así que sus sidecars son los de `idle` y `walk` del jugador. Salen
`lib/assets/chicken/{idle,walk}.png` (blanca, `NpcKind::Chicken`) y, con `--colour brown`,
`lib/assets/hen/{idle,walk}.png` (marrón, `NpcKind::Hen`), más `lib/assets/{chicken,hen}/*.json`. En `idle` la
cabeza baja a picotear el suelo (8 poses); en `walk` van las del jugador (columna 0 quieta y 8 zancadas).
`--cell <hoja> <fila> <columna> out.png` dibuja una sola celda para mirarla (5 s). Necesita numpy y Pillow; tarda ~10 min por color en 4 núcleos. Se dibuja a la escala del jugador (`SCALE_RANGE` 1,1–1,3 de su hoja).

### Decoración del campo abierto

`lib/assets/field/` guarda las entidades que llenan la hierba fuera de poblados: setas, dos
manchas de hierba alta, charco de turba con cañas, tronco caído (2 casillas), túmulo funerario
(2 casillas, 2 bloques), muro derrumbado, pozo viejo, tumba de escudo y lanza, carro abandonado
(2 casillas), cofre semienterrado y tótem. Salen de `vox_models.py` (las de naturaleza) y
`vox_buildings.py` (ruinas y objetos) con las piezas del campo de `vox_prefabs.py` (`toadstool`,
`grass_tuft`, `reed`, `puddle`, `log_long`, `root_plate`, `turf_block`, `wheel`, `spear`,
`chest`, `totem`…). Se colocan por las familias `meadow`, `barrow`, `ruins` y `cart` de
`wfc.json`, con multiplicador en `settlements.json` → `wilderness.weights` (las zonas de poblado
no las listan, así que nunca salen dentro). Solo la hierba alta lleva `drawUnderPlayer` y colisión 0.

### Decoración del suelo de tierra

`lib/assets/barren/` guarda las entidades que solo crecen en la superficie `ground` (la tierra
desnuda): veta de mineral (hierro y ámbar), montón de huesos, mojón de losas, menhir (2 bloques),
entrada de túmulo (2 casillas, bloquea), forja en ruinas, hoyo de excavación con pico, cardo
seco, cadena oxidada y yelmo sobre cráneo, árbol muerto (2 bloques), tocón
partido, matorral seco, hierba seca (dos), cascotes, lanzas de una batalla, madriguera y poste con
cráneo de buey (2 bloques), en madera muerta (`dead` de los troncos, color `DEADWOOD`). Salen de
`vox_models.py` (huesos, cardo, madera muerta y hierba seca) y
`vox_buildings.py` (el resto) con las piezas del suelo de `vox_prefabs.py` (`bone`, `rib`,
`skull`, `helmet`, `link`, `pickaxe`, `thistle`, `vein`, `flat_stone`, `menhir`, `ash`, `pit`…).
Su blueprint pide `"surfaces": ["ground"]` y se colocan por las familias `thistle`, `remains`,
`outcrop`, `diggings`, `barrow_entrance`, `deadwood` y `debris` de `wfc.json`, con multiplicador
en `settlements.json` → `wilderness.weights`. Con los pesos actuales una casilla de tierra
lleva entidad un 28 % de las veces. Todas
tienen colisión salvo la cadena oxidada y la hierba seca, que llevan `drawUnderPlayer` y
colisión 0.

### Entidades animadas

`lib/assets/animated/` guarda las entidades que el juego anima en tiempo real: antorcha en poste,
brasero de hierro, farola colgante, enjambre de moscas (sobre un charco en hierba, una osamenta en
tierra o peces muertos en arena), géiser (solo tierra), hojarasca que recibe hojas cayendo (hierba)
y velas rituales sobre una losa de altar. El modelo (`vox_buildings.py`) lleva solo lo que está
quieto —el poste con su copa de brasas, el cuenco, el brazo con el gancho, las velas con su mecha,
el cono de sínter con su poza—; las llamas, la farola, las moscas, el vapor, el agua y las hojas
los dibuja el cliente (`src/effects/emitters.rs`) según `"effect"` en el blueprint (`torch`,
`brazier`, `lantern`, `flies`, `geyser`, `leaves`, `candles`). Los anclajes de cada efecto están
escritos junto a cada modelo y repetidos en `emitters.rs`: si se mueve uno, se mueve el otro.
`"light"` (por defecto 1, el de una fogata; hasta 7) dice cuánto ilumina el entorno una entidad que arde
(`torch`, `brazier`, `lantern`, `candles` y `fire`): alcance y brillo de su luz de noche.
Piezas nuevas: `torch_cup`, `bowl`, `rod`, `candle*`, `wax`, `sinter*`, `hot_pool`, `fish_flat`;
colores `WAX`, `SINTER`, `HOT_WATER`. Se colocan por las familias `lights` y `flies` de
`wfc.json` (más `geyser`, `leaf_emitter`, `ritual_candles`), en `wilderness.weights` y en las
zonas de poblado (centro, mercado, talleres, borde y arcén para las luces).

## 7. Coste

Cero. La ruta clay no llama a ningún modelo de imagen. El posprocesado tampoco: ajustar fuerza,
tono o empalme se hace sobre el render o sobre las constantes del pipeline.

## Tundra (nieve)

El bioma `tundra` (`data/biomes.json`, `"snowy": true`) usa tres bloques de nieve (`assets/snow/block*`, clase `Snow` de `terrain_clay.py`) en lugar de la hierba, y sus caminos son los dieciséis `assets/snowpath/block_*` (`SnowPath`): el terreno los reparte casilla a casilla (`SNOW_LOOKS` en `src/terrain/terrain_view_appearance.rs`, `snow_path()` en `terrain_view_blocks.rs`). Sus pinos, arbustos, rocas y ventisca salen de `vox_models.py` (`tundra_*`, `assets/tundra/`) con las variantes `snow` de las hojas y las piezas `rock_s_snow`, `rock_l_snow` y `snow_drift`.

Los lagos helados son terreno: `WorldBiomes::frozen` (ruido `LAKE_SCALE`, `LAKE_SHARE` de las columnas nevadas) convierte la hierba en `TerrainMaterial::Ice` al colocar el chunk (`placement_job.rs`, fuera de los poblados). El hielo se camina, no admite entidades y el jugador conserva `PLAYER_ICE_GRIP` de su agarre al acelerar y frenar, así que patina. Su bloque es `assets/ice/block*` (`IceBlock`).

Nieve ambiental: `AmbientKind::Snow` (`src/effects/ambient.rs`) cae sobre los biomas nevados a cualquier hora. Pasos: `Footing::Snow` (hierba, caminos y gradas de un bioma nevado) con `walk-snow` / `run-snow` (`music/*.strudel`, `tools/sound-export`).
