# Poblados y zonas semánticas

El mundo no esparce edificios: los agrupa en poblados, y cada poblado es una **cuadrícula de manzanas cortada por calles**. `iso::settlements` es una capa pura que corre antes del WFC: no coloca nada ni toca el terreno, solo responde qué zona cubre una columna, dónde están las calles y dónde va cada casa. El contenido vive en `data/settlements.json` (`schemaVersion` 2) y lo valida `iso::settlements::parse_settlements` contra el catálogo de entidades y las familias de `wfc.json`. El resumen del contrato está en [ARCHITECTURE.md](ARCHITECTURE.md#poblados-y-zonas-semánticas) y el catálogo de la API en el `mod.md` de `iso::settlements`.

## Sitios

Los candidatos forman una rejilla de `spacing` columnas (46). Cada sitio hospeda un poblado con probabilidad `chance` (0,9), y el poblado se desplaza dentro de su celda sin salirse de ella. La validación exige un `spacing` mayor que el poblado más ancho posible con sus márgenes, así que una columna pertenece como mucho a un poblado y resolverla es mirar solo el sitio de su propia celda.

Todo es función pura de la semilla y de las coordenadas absolutas: no se guarda, se recomputa al cargar, y un chunk sale igual solo que junto a sus vecinos. El campo se tiende sobre el terreno (`WorldSettlements::on_ground`, con el mismo `TerrainGenerator` del mundo): una manzana cuyas esquinas o centro no son tierra firme (hierba o tierra) se recorta, y un sitio cuya manzana central no lo es no hospeda poblado.

## Trazado

Cada poblado tira su tamaño (`layout.blocks`, de 3 × 3 a 5 × 5 manzanas de `layout.block` = 5 columnas, con calles de `layout.street` = 1). Una franja `edge` de `layout.edge` columnas rodea la rejilla y cada lado abre una calle que sigue `layout.exit` columnas hacia el campo, de modo que el poblado se visita de frente y nunca encierra al jugador entre paredes de casas.

Cada manzana recibe una zona por su **rol** (`zones[].role`):

- `center`: la manzana del medio, la plaza con el mead hall o el templo.
- `residential` y `park`: el resto, repartido según `share`. Las manzanas del lado de la cámara (fila y columna 0, las de `x`/`y` bajas) son parque con probabilidad `frontPark`.
- Cada esquina de una rejilla de 3 × 3 o más se recorta con probabilidad `trim`, de modo que el contorno no sale cuadrado. Las calles rodean toda manzana que queda en pie.
- `layout.shapes` rompe la monotonía: una manzana pierde una esquina de medio lado (`notch`), una fila entera (`shrink`), se traga la calle hacia su vecina de `+x` o `+y` para formar una manzana doble (`merge`) o se parte en dos con un callejón (`split`). Lo que pierde pasa a calle, y la plaza central siempre queda cuadrada.

**Nada tapa una calle.** La cámara mira desde `x`/`y` bajas, así que lo que está en el `-x`/`-y` de una calle se dibuja delante de ella. Toda casilla de manzana cuyo vecino `+x` o `+y` es calle pasa a la zona `verge` (`ZoneRole::Verge`), que solo admite decoración baja (arbustos, rocas, runas, fogatas; altura 1), sin lotes ni árboles. Es también donde más faroles colgantes (`hanging_lantern`) salen, para alumbrar la orilla de las calles; llevan su propio techo `maxPerChunk` (10), fuera de la familia `lights`.

## Zonas del contenido

| Zona | Rol | `share` | `greens` | Qué levanta |
| --- | --- | --- | --- | --- |
| `center` | center | — | 0,6 | mead hall, templo, santuario, puestos, círculo de runas, herrería, atalaya |
| `residential` | residential | 3,0 | 1,6 | mezcla de casas, herrería, casa del sanador, puestos |
| `row` | residential, `uniform` | 1,2 | 1,4 | hileras de un solo tipo de casa |
| `market` | residential | 0,8 | 1,0 | puesto de mercado, maderería, cantera, herbolario y fundición, mezclados con casas |
| `workshops` | residential, `uniform` | 0,7 | 1,2 | herrerías o casas del sanador |
| `green` | park | 1,2 | 2,5 | bosquetes, arbustos, runas |
| `edge` | edge | — | 0,9 | atalayas, cobertizos, cabañas sueltas |
| `street` | street | — | 0 | nada (calle) |
| `verge` | verge | — | 0 | decoración baja |

Una zona `uniform` elige una sola vez por manzana, así que hay manzanas que son una hilera de talleres o de casas del mismo tipo; la del mercado elige en cada lote, para que las tiendas de una misma manzana sean distintas.

## Lotes

`iso::entities::lots::raise_lots` levanta un edificio en cada lote justo después del pase de biomas y antes del WFC, elegido por los pesos `lots` de su zona; si el preferido no cabe, cede al siguiente.

- Un parque levanta un lote en cada casilla de su zona de un mismo color del damero (bosquetes, runas o fogatas), así que sale tupido.
- `musts` (hoy `market_stall` y `smithy`) son los edificios que todo poblado con sitio levanta al menos una vez, en el lote llano más cercano al centro; el jugador aparece junto a un poblado que los tiene todos.
- El resto de manzanas, plaza incluida, levanta entre `layout.lots.min` y `layout.lots.max` lotes (2 a 4) de **2×2 casillas** (`Lot.span` = 2), sobre una retícula de dos desde la esquina baja de la manzana, fuera del verge, tocando una calle. El edificio (un modelo de 1×1, de 2×1 o los de 2×2) se pone al fondo del lote (la esquina de mayor `x + y`) y las casillas que deja libres se visten con los pesos `plot` de `settlements.json` (cercas, camas de flores, setas, troncos, rocas, arbustos y algún árbol; el 85 % de las casillas lleva algo). La casilla del frente nunca lleva nada de más de un bloque, para que no tape el edificio. Es menos edificios por manzana, a propósito. Un lote pertenece al chunk de su casilla de fondo, donde está el edificio.
- Una manzana levanta como mucho **2 tiendas** (`market_stall`, `MAX_SHOPS_PER_BLOCK`): los dos lotes de la manzana con menor hash de ancla son los únicos que pueden elegirla, así que el tope vale igual con cualquier chunk que pregunte. Las manzanas de mercado mezclan casas con los puestos.
- Con `layout.innerLots`, una manzana de barrio llena después sus casillas interiores del mismo color con una segunda fila de casas que `connect_roads` une a la calle; la plaza se queda solo con el contorno.
- Antes de colocar nada, la tierra desnuda de las manzanas y su verge pasa a hierba para que ningún lote se quede vacío por la superficie.

Los perfiles ponen a `0` el peso wfc de las casas en todas las zonas: una casa solo existe en un poblado, levantada por un lote. El perfil `wilderness` rige fuera de todo poblado, mantiene los edificios a `0` y multiplica rocas, arbustos, fogatas, runas, bosquetes y palmares, de modo que el campo entre poblados no queda vacío.

## Calles

`iso::paths::pave` convierte en camino toda columna de tierra que `WorldSettlements::streets_over` marca y pone las gradas de sus cuestas. Como el trazado es función de la semilla, una calle cruza de un chunk a otro sin cortes. Después `connect_roads` une lo que tenga `roadAccess`, arrancando con todo camino ya pavimentado dentro de la red: una casa del poblado, que ya toca su calle, no traza nada, y un edificio suelto del campo traza su ramal hasta la calle más cercana del chunk.

## Red entre poblados

`WorldSettlements::roads_over` (`settlements/network.rs`) conecta todo el mundo: cada sitio de la rejilla se une a sus vecinos del este y del sur. Un poblado entrega el final de sus cuatro salidas (`Settlement::gates`: oeste, este, norte, sur) y un sitio sin poblado pone un cruce en un punto de su celda. Cada camino sale recto del extremo, se dobla una vez en un punto que sale de la semilla y entra recto en el extremo vecino, de ancho 1. Todo es función pura de la semilla y de las coordenadas, así que dos chunks vecinos pavimentan las mismas columnas en su costura. Al pavimentar, la red se salta la tierra desnuda (`ground`) y el agua: los parches de tierra son pequeños, el camino se corta en un borde y sigue en el otro. Las gradas las pone `place_stairs` como en las calles, sin dobles paralelas.

## Vegetación

Dentro de un poblado los árboles no vienen del bioma: el pase de biomas se salta toda columna cubierta por un asentamiento y `iso::entities::greenery::plant_greens` siembra la vegetación después de que los edificios están en pie. Las reglas comunes viven en el bloque `greens` de `settlements.json` y la densidad por zona en el `greens` de cada zona.

**El patio.** Cada edificio (todo blueprint con `roadAccess`) tira `patio.chance` (0,85) y cuelga entre `patio.min` y `patio.max` (2 a 4) plantas de su **parte trasera**, siguiendo su eje hasta `patio.reach` (2) columnas. La altura en pantalla baja al crecer `x + y`, así que la fachada mira hacia las columnas de menor `x` y menor `y` y la trasera es `+x`, `+y`: el patio queda detrás de la casa, nunca entre ella y la cámara. Una proporción `patio.groveChance` (0,18) de esas plantas es un bosquete de 2 × 2. La especie sale siempre del bioma de debajo.

**El esparcido.** El resto del suelo libre lo llena `iso::grid::PoissonScatter`: el mundo se corta en bloques, cada bloque ofrece una columna candidata y una prioridad derivadas de sus propias coordenadas, y una candidata se mantiene si ninguna más fuerte cae dentro del radio. El radio vale `tight` (2) pegado a una pared, `spacing` (6) a partir de `far` (9) columnas de todo edificio e interpola entre ambos; la densidad de la zona lo divide. Las columnas del despeje delantero (`front`, 2 columnas en diagonal decreciente desde cada celda de edificio) se rechazan, así que nada crece delante de una puerta.

Cada columna se decide sola, sin lista de muestras activas y sin mirar a los vecinos, por lo que el esparcido es el mismo mire el chunk a quien mire. El precio es que las muestras son máximos locales de prioridad y salen algo más ralas que un Poisson empaquetado; la densidad se compensa en el contenido, no en el código.

## Límites

- Los techos `maxPerChunk` son por chunk y los lotes no los consultan, así que un poblado a caballo de dos chunks puede repetir un edificio único.
- `connect_roads` no conoce las zonas, y una calle que cruza un desnivel de más de un bloque no lo salva.
- Un poblado en pendiente reparte sus edificios por niveles, porque el WFC exige elevación uniforme por huella.
