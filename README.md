# 🗺️ Yorch Adventure

> Un mundo isométrico en voxeles de arcilla, generado proceduralmente, donde aterrizas en un planeta, recolectas recursos, comercias en las aldeas y mejoras tus herramientas.

---

<p align="center">
  <img src="./lib/reference/yorch-adventure-banner.jpg" alt="Yorch Adventure — Yorch explora una costa tropical, un bosque y una aldea isométrica" width="900" />
</p>

---

## 🎮 Sobre el juego

**Yorch Adventure** (nombre en clave *Armada*) es un juego de exploración y supervivencia isométrico escrito en Rust sobre [Macroquad], y corre nativo (macOS) y en la web (WASM). El terreno se genera desde una semilla y se transmite por trozos (*chunks*) a medida que avanzas, con sombras dinámicas que giran con el ciclo día/atardecer/noche, luces puntuales, reflejos en el agua, partículas y sonido posicional.

El protagonista camina, corre, salta (doble salto con voltereta), nada, trepa y puede ponerse un jetpack para volar. Recolecta madera, piedra y plantas con las herramientas que lleva, vende en el puesto de mercado de las aldeas y compra mejoras con las monedas ganadas. El bucle completo (herramientas, tienda, naves y nuevos planetas) está en el [diseño del juego](lib/docs/GDD.md).

<p align="center">
  <img src="./lib/reference/reference.png" alt="Captura reciente del juego: el mono protagonista en el punto de aparición, con el terreno isométrico a su alrededor" width="800" />
  <br>
  <em>Captura fresca del punto de aparición (escena <code>pr-spawn</code>), regenerada automáticamente en cada cambio de <code>lib/</code> en <code>iso-rust</code>.</em>
</p>

### 🔖 Versión

| Componente | Versión |
|------------|---------|
| **Juego (iso-core)** | **0.138.0** |
| Dominio sin gráficos (`iso`) | 0.2.0 |
| Gráficos / ventana | Macroquad 0.4.16 |
| Lenguaje | Rust 1.99.1 (edición 2024) |

---

## ✨ Características

- 🌍 **Mundo procedural** por semilla: biomas (bosque, playa, tundra, nieve, desierto…), colocación con WFC, caminos, escaleras y aldeas con zonas.
- 🌅 **Ciclo día/atardecer/noche** con sombras horneadas y de volumen, relieve por mapas de normales, luces de fogata y de faroles, rayos de luz y profundidad de campo.
- 🏃 **Movimiento completo:** caminar, correr, saltar, doble salto con voltereta, nadar, trepar y jetpack.
- 🪓 **Recolección** de árboles, rocas y plantas con herramientas, con drops, imán al recoger e inventario en una barra de slots.
- 🛒 **Economía:** monedas, tienda en el puesto de mercado y estante diario.
- 🐰 **Fauna y aldeanos:** cangrejos, conejos, gallinas y habitantes de las aldeas.
- 🚀 **Minijuego espacial** 3D en tercera persona (ruta `/space`) para viajar entre planetas.
- 🧰 **Editor** de mundos en la ruta `/maker`.
- 📱 **Controles táctiles** con un único joystick flotante, pensados para jugar a una mano.
- 🎵 **Sonido** generado desde patrones de [Strudel](https://strudel.cc), con volumen según la distancia.
- 🎨 **Arte clay**: piezas de un kit de prefabs armadas en código y renderizadas como mallas en Blender.

---

## 🕹️ Controles

| Acción | Teclado | Táctil |
|--------|---------|--------|
| Moverse | `WASD` o flechas | Joystick flotante (donde apoyes el pulgar) |
| Correr | `Mayús` | Empujar el joystick a tope |
| Saltar | `Espacio` | Tocar la pantalla mientras te mueves |
| Doble salto / voltereta | `Espacio` en el aire | Otro toque mientras sigues moviéndote |
| Jetpack | `J` (poner/quitar); con él, mantener `Espacio` en el aire | Interruptor del HUD |
| Recolectar | Mantener `E` junto al objeto | Mantener el joystick quieto |
| Guardar partida | `F5` o `Ctrl+S` | — |
| Alternar terreno / rejilla | `T` | — |
| Ver rendimiento | `P` | — |
| Mostrar/ocultar el panel | `H` | — |

En el editor `/maker`, `1`–`7` eligen herramienta, `R` gira la entidad y `Ctrl+Z` deshace.

---

## 🛠️ Cómo ejecutar

### Requisitos

- [Rust](https://rustup.rs/): `lib/rust-toolchain.toml` fija la versión.
- En Linux, `libasound2-dev` (ALSA), incluso para los tests.

### Nativo

```bash
git clone https://github.com/alexsantos-eth/armada-engine.git
cd armada-engine/lib

scripts/run-native.sh                           # cargo run --locked
scripts/run-native.sh run --release --locked    # release
scripts/run-native.sh run --locked -- --maker   # editor de mundos
```

La ventana abre a **960×600 px**. El mundo sale de la semilla predeterminada; no hay nada que configurar.

### Web (WASM)

`lib/scripts/build-web.sh` compila el cliente a WASM y Netlify lo despliega (`netlify.toml`, base `lib`).

### Probar sin teclado

Una escena JSON describe el mundo, lo que se construye, al jugador y una lista de pasos; el juego la ejecuta, guarda capturas PNG y un `report.json`, y sale:

```bash
cd lib
xvfb-run -s "-screen 0 1200x800x24" scripts/run-scene.sh scenes/pr-village.json   # en Linux sin pantalla
```

Guía completa en [`lib/docs/TESTBED.md`](lib/docs/TESTBED.md).

### Calidad

```bash
cd lib
scripts/run-native.sh test --workspace --locked
scripts/run-native.sh clippy --workspace --all-targets --locked -- -D warnings
```

Cada PR contra `iso-rust` pasa `CI` (fmt, clippy nativo y wasm32, tests, build WASM) y `Format` (título y commits `<feat|fix|docs|refactor|perf>(scope): descripción`). Detalle en [`lib/docs/CI.md`](lib/docs/CI.md).

---

## 🧱 Estructura del proyecto

```
armada-engine/
├── README.md                 # este showcase
├── netlify.toml              # despliegue web
├── lib/                      # el juego (Rust + Macroquad)
│   ├── Cargo.toml            # workspace; paquete iso-core
│   ├── src/                  # cliente: game, player, terrain, lighting, gui, space…
│   ├── crates/iso/           # dominio sin dependencias gráficas
│   ├── assets/               # fuente de todo asset: sprites, normales, parts.json, prefabs, iconos
│   ├── data/                 # catálogos a mano: entities, biomes, items, economy, settlements, wfc
│   ├── content/              # empaquetados y salidas regenerables: atlas, ui, sounds, fonts
│   ├── scenes/               # escenas JSON del testbed y de las capturas de los PR
│   ├── web/                  # shell web y kit de UI clay (HTML/CSS) en web/ui
│   ├── music/                # patrones de sonido (.strudel)
│   ├── scripts/              # run-native, run-scene, build-web, export-ui…
│   ├── docs/                 # arquitectura, GDD, pipeline de assets, testbed, CI…
│   └── reference/            # capturas del README
├── artifacts/vox/            # generadores de piezas voxel y scripts de Blender
└── tools/sound-export/       # render de los patrones Strudel a WAV
```

`lib/content/` nunca se edita a mano: se regenera con los scripts del proyecto.

### 📚 Documentación

| Tema | Documento |
|------|-----------|
| Arquitectura del motor | [`ARCHITECTURE.md`](lib/docs/ARCHITECTURE.md) |
| Diseño del juego | [`GDD.md`](lib/docs/GDD.md) |
| Pipeline de assets | [`ASSET-PIPELINE.md`](lib/docs/ASSET-PIPELINE.md) |
| Kit de UI | [`UI-KIT.md`](lib/docs/UI-KIT.md) |
| Testbed de escenas | [`TESTBED.md`](lib/docs/TESTBED.md) |
| Aldeas y colocación | [`SETTLEMENT-ZONES.md`](lib/docs/SETTLEMENT-ZONES.md), [`WFC-PLACEMENT.md`](lib/docs/WFC-PLACEMENT.md) |
| Espacio y planetas | [`ESPACIO.md`](lib/docs/ESPACIO.md), [`PLANETAS.md`](lib/docs/PLANETAS.md) |
| Prácticas y CI | [`PRACTICES.md`](lib/docs/PRACTICES.md), [`CI.md`](lib/docs/CI.md) |

---

## 📄 Licencia

Proyecto de motor de juego privado. Los assets de arte (sprites, generadores de modelos, renders clay) son parte del kit oficial de *Yorch Adventure*.

---

<p align="center">
  <b>Yorch Adventure</b> — camina, salta, recolecta, vuela. Un mundo de arcilla te espera.
</p>

[Macroquad]: https://macroquad.rs
