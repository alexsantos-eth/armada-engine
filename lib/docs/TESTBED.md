# Probar el juego sin tocar el teclado (`scene.json`)

El juego puede correr desde un archivo en vez de desde una persona: se describe un mundo y una
lista de pasos, se ejecuta un comando, y salen capturas PNG y un informe JSON. Está pensado para
que un agente pueda colocar entidades, cambiar el terreno, mover al jugador y mirar el resultado
sin que nadie esté delante.

```bash
scripts/run-scene.sh scenes/scene.json
```

El proceso abre su ventana, construye la escena, toma lo que le pidan y **sale solo**. Imprime en
la terminal cada captura que escribe y una línea de resumen al acabar.

## Un ejemplo completo

```json
{
  "world": "blank",
  "window": [960, 600],
  "zoom": 0.8,
  "phase": "day",
  "centre": [16, 16],
  "player": [16, 16],
  "edits": [
    { "surface": { "at": [17, 16], "material": "sand" } },
    { "raise":   { "at": [18, 16], "times": 2 } },
    { "place":   { "at": [14, 16], "blueprint": "runestone_tall" } }
  ],
  "steps": [
    "settle",
    { "shot": "antes.png" },
    { "walk": { "dir": [1, 0], "frames": 20 } },
    "jump",
    { "wait": { "frames": 15 } },
    { "phase": "sunset" },
    "settle",
    { "shot": "despues.png" }
  ],
  "out": "capturas",
  "maxFrames": 600
}
```

## La cabecera

| Campo | Qué hace |
| --- | --- |
| `world` | `"procedural"` (el mundo del juego, por defecto) o `"blank"` (un chunk plano de hierba, como `/maker`). |
| `seed` | La semilla del mundo procedural; sin ella, la del juego. |
| `centre` | La celda alrededor de la que abre el mundo. En `blank` se aplana el chunk que la contiene. |
| `window` | Tamaño de la ventana en píxeles, `[ancho, alto]`. Por defecto 960 × 600. |
| `zoom` | Menos de 1 aleja la cámara y cabe más mundo; más de 1 la acerca. |
| `phase` | Fija la luz a `dawn`, `morning`, `day`, `afternoon`, `sunset`, `dusk` o `night` durante toda la corrida. |
| `player` | La celda en la que aparece el jugador, con la cámara ya encuadrada. |
| `noGadgets` | `true` deja al jugador sin brújula ni reloj (sin guía los lleva); para fotografiar cómo se construyen. |
| `carry` | Items con que empieza el jugador, `[{ "item": "wood", "amount": 14 }]`; para encuadrar una tienda con algo que vender. |
| `hidePlayer` | `true` deja al jugador (el mono), su sombra y su reflejo fuera de las capturas; sigue andando y la cámara lo sigue. |
| `hideWisp` | `true` quita la llama flotante y su luz de las capturas. |
| `tools` | Ids de herramientas que recibe el jugador además de las iniciales, `["bone_axe"]`. |
| `wallet` | Las monedas con que empieza el jugador. |
| `downloading` | Mantiene la pantalla de carga (mochila, mensaje y barra) sobre el mundo, con ese avance (0 a 1). |
| `modes` | `true` mantiene la elección de modo («Supervivencia», «Creativo» y, sin `touch`, «Configuración») sobre el mundo desenfocado, como al terminar la carga. |
| `paused` | `"anonymous"` o `"linked"` mantiene el menú al que vuelve el juego al acabar la guía (con «Continuar», la cuenta y, de invitado, el disco), con el guardado online en ese estado. |
| `signIn` | `true` mantiene abierto el diálogo que ofrece entrar con Google, sobre el mundo desenfocado. |
| `settings` | `true` mantiene abierta la configuración de las teclas de la pantalla de inicio, con un hueco esperando tecla. |
| `intro` | Congela la toma de apertura (el mundo que sale de la imagen del planeta de la carga mientras la cámara se acerca desde un zoom muy lejano) a esos milisegundos, sin HUD ni controles; dura 2000 ms. |
| `lite` | `true` dibuja con el arte a mitad de tamaño que carga un móvil (atlas y hojas de `content/images/lite/`). |
| `touch` | `true` enciende los controles táctiles, como en un móvil (el stick flotante en vez del botón de acción). |
| `space` | Hace que la corrida **empiece en el espacio**, como el minijuego de `/space`, y no en el mundo (ver «Escenas de espacio»). |
| `maker` | Abre los menús del editor `/maker` sobre la corrida, en el estado que diga: `menu` (`closed`, `tools`, `picker`, `settings`, `world`), `tool` (`raise`, `lower`, `surface`, `tint`, `top`, `place`, `erase`), `blueprint`, `search`, `category`, `page`, `typing` (con `touch`, saca el teclado en pantalla) y `overlay`. Sin `tool`, el editor queda sin herramienta, como al abrirlo. |
| `edits` | Lo que se construye antes del primer paso (ver abajo). |
| `steps` | Los pasos de la corrida. Sin pasos: esperar la luz y tomar `scene.png`. |
| `out` | Carpeta de salida, relativa al propio archivo de escena. Por defecto `shots`. |
| `maxFrames` | Tope de fotogramas; por defecto 600 (treinta segundos al paso fijo). |

## Las ediciones

Son las siete herramientas del editor `/maker`, con las mismas reglas: lo que el editor
rechazaría también lo rechaza una escena.

```json
{ "raise":   { "at": [x, y], "times": 2 } }
{ "lower":   { "at": [x, y] } }
{ "surface": { "at": [x, y], "material": "grass|sand|ground|path|stairs|water" } }
{ "tint":    { "at": [x, y], "zone": 1 } }
{ "top":     { "at": [x, y], "variant": 2 } }
{ "place":   { "at": [x, y], "blueprint": "runestone_tall", "turned": false } }
{ "erase":   { "at": [x, y] } }
```

`blueprint` es el `id` tal como aparece en `data/entities.json`. `turned: true` coge el
hermano del otro eje (`mead_hall_x` → `mead_hall_y`); un blueprint sin eje en el nombre no gira, y
la escena lo dice.

## Los pasos

```json
"settle"                                       // espera a que la luz esté al día
"jump"                                         // un fotograma de la tecla de salto
"jetpack"                                      // pone o quita la mochila
{ "gather": { "frames": 40 } }                 // mantiene la tecla de recolectar, quieto
                                               // (un "shot" justo después la sigue manteniendo,
                                               //  para capturar el golpe a medias)
{ "wait": { "frames": 20 } }                   // 20 fotogramas sin tocar nada
{ "walk": { "dir": [1, 0], "frames": 40, "run": true } }
{ "teleport": [x, y] }                         // mueve al jugador, con la cámara ya puesta
{ "phase": "night" }                           // cambia la fase de la luz
{ "edit": { "raise": { "at": [4, 4] } } }      // una edición a mitad de corrida
{ "trade": "open" }                            // la tienda del comerciante al alcance: "open", "sell",
                                               // "buy", "up", "down", "confirm" o "close"
{ "raid": { "start": { "wave": 5 } } }          // empieza ya la horda 5 (el primer paso `raid` enciende las hordas)
{ "raid": { "build": { "kind": "dart_tower", "at": [8, 14], "level": 2 } } }  // coloca una defensa gratis
{ "raid": { "shelf": 0 } }                     // abre un estante de la lista de construir: 0 las defensas, luego los grupos de building.json
{ "raid": "more" }                             // pasa a la página siguiente del estante
{ "raid": { "row": 0 } }                       // toca la fila 0 de la página: empieza a colocarla
{ "raid": "turn" }                             // cambia el estilo de lo que se coloca
{ "raid": { "hold": true } }                   // mantiene pulsado el botón de construir (cercas y suelos siguen al andar); false lo suelta
{ "raid": { "put": { "entry": "hut", "look": 1, "at": [8, 14] } } }  // pone gratis una entrada de building.json
{ "raid": "place" }                            // la confirma: el jugador se aparta y se levanta en su casilla (cuesta material)
{ "raid": "cancel" }                           // deja de colocarla
                                               // (con `maker` y `tool: "place"`, estos cuatro pasos valen para la entidad en la mano)
{ "raid": { "upgrade": { "upgrade": "orbit", "ranks": 3 } } }  // da rangos de una mejora
{ "raid": { "boon": { "kind": "bomb", "at": [10, 13] } } }  // deja un potenciador: "fruit", "magnet" o "bomb"
{ "raid": { "ail": { "kind": "daze", "ticks": 200 } } }  // deja un estado al jugador, solo ese: "burn", "venom" o "daze"
{ "raid": { "give": { "item": "wood", "amount": 20 } } }  // mete material en la mochila
{ "raid": { "learn": 60 } }                    // da experiencia: puede abrir el menú de mejora, que detiene la horda
{ "raid": { "pick": 0 } }                      // elige la tarjeta 0 de ese menú
{ "pack": "open" }                             // el panel de la mochila: "open", "items", "tools", "build", "close"
{ "minimap": "open" }                          // muestra u oculta el minimapa: "open", "close"
{ "clock": "open" }                            // muestra u oculta el reloj del día: "open", "close"
{ "fly": { "yaw": 0.5, "pitch": 0, "boost": true, "frames": 30 } }  // en el espacio: gira, cabecea e impulsa
"land"                                         // en el espacio: pulsa la acción (aterrizar o saltar)
{ "shot": "nombre.png" }                       // escribe el fotograma
```

`dir` va en los ejes del mundo, no en los de la pantalla: `[1, 0]` es `+x` (arriba a la derecha) y
`[0, 1]` es `+y` (arriba a la izquierda). Se normaliza, así que `[3, 4]` vale.

**`settle` es la pieza importante.** El horneado de sombras gasta solo 2 ms por fotograma y
además entra con un fundido, así que una captura tomada demasiado pronto sale sin sombras. En vez
de adivinar una espera, `settle` repite fotograma hasta que todos los chunks en pantalla están
generados y su luz horneada y fundida del todo. Si `maxFrames` se agota antes, la corrida para y
el informe lo dice.

Un `shot` termina su fotograma, así que lo que venga después (un `teleport`, otra fase) no
contamina la imagen que acaba de salir.

## Escenas de espacio

Con el campo `space` la corrida **vuela** en vez de andar: abre el minijuego (`SpaceSession`), coloca la nave y ejecuta los mismos pasos de siempre (`wait`, `settle`, `shot`…) con el mismo paso fijo por fotograma, así que dos corridas dan la misma imagen. `touch: true` enciende los controles táctiles (el botón de acción sale más grande y sin tecla), y `window` y `seed` valen igual (la semilla es la de la galaxia).

```json
{
  "window": [1280, 800],
  "space": { "system": 0, "t": 12.0, "approach": true, "planet": 0 },
  "steps": [
    { "wait": { "frames": 8 } },
    { "shot": "planeta.png" },
    { "fly": { "yaw": 0.4, "boost": true, "frames": 30 } },
    "land",
    "settle",
    { "shot": "mundo.png" }
  ]
}
```

| Campo de `space` | Qué hace |
| --- | --- |
| `system` | El sistema solar, contando desde 0 (el natal por defecto). El HUD lo llama «Sistema N+1». |
| `t` | Segundos desde que empezó el vuelo: dónde están los planetas en sus órbitas (0 por defecto). |
| `ship` | Dónde está la nave, `[x, y, z]` en unidades del mundo. Sin ella, en la aparición del sistema. |
| `facing` | El rumbo, `[guiñada, cabeceo]` en radianes. Gana sobre el que elija la colocación. |
| `approach` | `true` pone la nave dentro del radio de aproximación del planeta `planet` (índice, 0 por defecto), pasándole al lado y con el aviso «Aterrizar» ya puesto. |
| `gate` | `true` pone la nave a tiro del portal de salto («Saltar»). |
| `belt` | El índice de un cinturón de meteoros: la nave aparece en medio, volando a lo largo. |

Gana el primero que esté puesto de `approach`, `gate`, `belt` y `ship`. Un planeta o cinturón que no existe no rompe la escena: la nave se queda en la aparición y el informe lo anota.

Los pasos del vuelo son `fly` (mantiene guiñada y cabeceo de −1 a 1, y `boost`, durante `frames` fotogramas) y `land`, que pulsa la acción un fotograma: sobre un planeta aproximado **aterriza**, y la corrida **sigue en el mundo** de ese planeta con el resto de pasos (`settle` y `shot` ya miran el mundo; `phase`, `edits`, `player`, `carry` y `zoom` de la cabecera se aplican entonces). Junto al portal, `land` salta al sistema siguiente y se queda en el espacio. Si no había nada a tiro el informe dice «land did nothing». Los pasos de andar (`walk`, `jump`…) no hacen nada en el espacio.

El informe de una corrida que acaba en el espacio lleva `"phase": "space"` y un objeto `space` con el sistema, la posición de la nave, el casco, el verbo del botón de acción y el tiempo:

```json
"space": { "system": 0, "ship": [334.6, 0.0, 636.9], "hull": 5, "prompt": "Aterrizar", "time": 14.55 }
```

## El informe

Junto a las capturas queda un `report.json`:

```json
{
  "frames": 54,
  "stepsTaken": 5,
  "steps": 5,
  "shots": ["antes.png", "despues.png"],
  "phase": "sunset",
  "player": { "x": 17.3, "y": 16.5, "elevation": 0.0, "cell": [17, 16] },
  "entities": [{ "blueprint": "runestone_tall", "cell": [14, 16], "elevation": 0 }],
  "notes": [],
  "sounds": ["Jump", "Land", "HarvestHit", "HarvestFell", "ItemDrop", "ItemCollect"],
  "ambience": { "Geyser": 0.41, "Wind": 0.22 }
}
```

`sounds` son los sonidos sueltos que hizo sonar la corrida, en orden y por el nombre de su evento
(`SoundEvent`); los bucles de andar, correr y jetpack no aparecen. `ambience` son los fondos que
sonaban al acabar (viento, géiser) con su volumen, ya atenuado por la distancia; uno
en silencio no aparece. Así se comprueba que una acción o un lugar suenan sin escucharlos.

`entities` lista lo que hay en pie en los chunks que dibujó el último fotograma, ordenado por
celda, de modo que dos corridas de la misma escena responden igual. `notes` recoge lo que salió
distinto de lo pedido; una edición que no entró dice por qué:

```
an edit on [-118, -72] changed nothing: the cell is Ground at elevation 1
```

Con eso se corrige la escena sin abrir el juego: ahí hacía falta hierba.

## Escenas guardadas

En `lib/scenes/` viven las escenas que sirven para comprobar algo más de una vez:

- `scene.json` — el ejemplo del formato, sobre un chunk plano.
- `village-greens.json` — un poblado completo con su vegetación: zona central limpia, patios detrás de las casas y el cinturón de arboleda. Centrada en `(267, 204)` con la semilla del juego, `zoom` 0,45 para que entren varios chunks. Es la escena con la que se miran los cambios de `iso::settlements` y de `iso::entities::greenery`.
- `pr-space-cruise.json`, `pr-space-planet.json`, `pr-space-belt.json`, `pr-space-gate.json`, `pr-space-touch.json` y `pr-space-land.json` — el minijuego espacial: crucero, planeta con «Aterrizar», cinturón de meteoros con impulso, portal con «Saltar», el HUD táctil y la llegada al mundo tras aterrizar. Se corren con `xvfb-run -s "-screen 0 1200x800x24" scripts/run-scene.sh scenes/pr-space-planet.json`.
- `pr-spawn.json` y `pr-village.json` — las que corre el workflow de capturas en cada PR (ver más abajo).

```sh
cd lib
scripts/run-scene.sh scenes/village-greens.json   # deja scenes/shots/village-greens.png
```

Las capturas y el `report.json` caen en `scenes/shots/`, que no se commitea.

## Determinismo

Mientras hay guion, el fotograma cuenta siempre como un paso fijo de la simulación, no como lo
que midiera la ventana. El jugador, el oleaje, el polvo y las nubes avanzan igual en cada corrida
por rápido o lento que dibuje la máquina, así que dos corridas de la misma escena dan la misma
imagen.

## Correrlo sin pantalla

La corrida necesita una ventana con GL, pero no necesita a nadie mirándola: en Linux basta un
servidor X virtual.

```bash
xvfb-run -s "-screen 0 1200x800x24" ./target/debug/iso-core --scene escenas/scene.json
```

Así es como se comprueba desde un contenedor sin pantalla. En macOS se corre con
`scripts/run-scene.sh` y la ventana tiene que estar abierta y sin minimizar.

## Límites conocidos

- En una escena de espacio la cabecera del mundo (`world`, `centre`, `edits`…) no se usa hasta que `land` abre el mundo; `zoom` y `phase` tampoco afectan al vuelo.
- Es solo nativo: la build web no tiene argumentos con los que nombrar una escena.
- Una corrida guionizada no lee ni escribe la partida guardada, y tampoco pinta el overlay.
- En `blank` se aplana un único chunk (32 × 32 celdas); una celda fuera de él no existe y la
  edición lo dice.
- Con un `zoom` muy bajo puede entrar en pantalla más mundo del que el radio de chunks carga; el
  `settle` esperaría hasta agotar `maxFrames`, y el informe lo deja anotado.

## Capturas en cada pull request

`.github/workflows/pr-screenshots.yml` corre escenas en cada PR contra `iso-rust` que toque
`lib/`: compila el binario nativo en release, corre las escenas con Xvfb y deja las capturas en un
comentario del PR (que se actualiza en cada push) y en un artefacto de la corrida.

Qué escenas corren (solo las del código que el PR cambia; `select-pr-scenes.sh`):

- toda `lib/scenes/*.json` que el PR añada o cambie (también las `pr-*`). Es la forma de mostrar
  la feature: una escena que la encuadre (con `edits`, `place`, `teleport` o una `seed`) entra sola
  en el comentario;
- las escenas que `.github/pr-screenshots-map.txt` asocia a cada archivo cambiado (`lib/src/ui/clock*`
  → `pr-day-dial`, `lib/src/npc/*` → las de NPC…). Al añadir una feature con escena, añade su regla;
- si un archivo de `lib/` no encaja en ninguna regla, la línea `default` (`pr-spawn`);
- docs, tests, scripts, empaquetado y locales están en `ignore`: un PR solo con eso no compila ni
  comenta nada.

Las imágenes se suben a la rama huérfana `pr-screenshots` (`pr-<n>/<sha>/…`), que solo guarda
PNGs y nunca se mergea; al cerrar el PR se borra su carpeta, pero los comentarios antiguos siguen
viéndose porque enlazan el commit que las publicó. Una escena que falla o agota su tiempo
(`SCENE_TIMEOUT`, 300 s) aparece en la tabla del comentario sin parar el resto. Los scripts están en
`.github/scripts/`.
