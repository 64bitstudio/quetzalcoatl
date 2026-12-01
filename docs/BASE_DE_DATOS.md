# Datos persistentes

No hay base de datos ni servidor. Cada aventura del RPG es un archivo JSON local, escrito de forma atómica (se escribe
un temporal y se renombra), y las opciones van aparte.

| Sistema | Carpeta de datos |
|---|---|
| macOS | `~/Library/Application Support/quetzalcoatl/` |
| Linux | `~/.local/share/quetzalcoatl/` |
| Windows | `%APPDATA%\quetzalcoatl\` |

`QZ_SAVE_DIR=<carpeta>` la cambia; las pruebas y capturas la usan para no tocar el progreso real.

## Aventuras (guardado v3, ticket 068; antes v2, ticket 039)

No hay base de datos: cada aventura es un JSON en `<datos del usuario>/quetzalcoatl/rpg-N.json` (N = 1..3), versión 3.

**Cambio que rompe compatibilidad** (regla 9, VoBo dedicado del PO, 2026-12-01): las aventuras v2 (el RPG por zonas)
**no se migran**. Al cargar una ranura v2 se renombra a `rpg-N.v2.bak` (una sola vez; no se borra después) y la
ranura queda libre para una aventura nueva en el mundo abierto. La versión anterior del juego, que sí las abre, está
en la etiqueta git `v-zonas`.

| Campo | Para qué |
|---|---|
| `version` | Siempre 3. Un v2 se respalda como `.v2.bak`; otra versión o un archivo dañado, como `.json.bak`; en ambos casos la ranura queda vacía. |
| `semilla` | Semilla del mundo abierto (cada aventura, un mundo; la cuenca es la misma). |
| `era`, `anio` | Era de la historia (1 = la fundación) y año (1325...). |
| `explorado` | Casillas exploradas del mundo abierto, un bit por casilla, comprimido (pares cantidad/palabra) y en hexadecimal. |
| `cambios` | Cambios del jugador al mundo: `[x, y, altura, suelo]` por casilla. |
| `altares` | Altares del viento despiertos (casillas, 070): destinos del viaje. |
| `minutos` | Minutos de juego del reloj del mundo (069): dan la hora y el día del calendario. |
| `posicion` | Dónde está el héroe en el mundo abierto (píxeles cenitales, 16 por casilla); si se guardó dentro de una mazmorra, el punto al que se vuelve. |
| `zona`, `nombre_zona`, `altar` | Dónde se continúa y se reaparece: `mundo` (el mundo abierto) o una sala; tile del último altar. |
| `nivel`, `xp`, `vida`, `tonalli` | Progreso del héroe. |
| `cacao` | Moneda. Al caer se pierde la mitad. |
| `bolsa` | Lista de `[id, cantidad]` del catálogo `assets/datos/objetos.ron`. |
| `puesto` | Equipo de las 5 ranuras (arma, cabeza, capa, pectoral, sandalias), por id o `null`. |
| `banderas` | Mapa `nombre → número` con las decisiones y el avance de la historia (048). |
| `dialogos_vistos`, `avisos_vistos` | Qué diálogos y avisos de zona ya salieron. |
| `tiempo`, `muertes`, `bajas`, `esquivas_perfectas` | Estadísticas (el tiempo sale en la pantalla de ranuras). |
| `mazmorras` | Por nivel del Mictlán: `superada` y `visitas`. |
| `mejoras` | Nivel de mejora (0–3) de cada pieza de equipo, por id (ticket 055). |
| `mazmorra_del_dia` | Por fecha `AAAA-MM-DD` (ticket 057): `intentos` y `mejor` tiempo en segundos (o `null`). |
| `escenas_vistas` | Ids de las escenas ya vistas (ticket 049): no se repiten y las que se repiten se pueden saltar. |
| `misiones` | Por misión (ticket 050): `paso` actual, `rama` elegida (si la hubo) y `terminada`. |
| `grupo` | Compañeros reclutados (tickets 045–047): `tipo` (`xolotl`, `cihuacoatl`, `aguila`, `mictecacihuatl`), `nivel`, `xp`, `activo` (a lo más 2) y `orden`. Si falta (guardados anteriores), empieza solo Xólotl. |

**Mundo abierto** (tickets 067 y 068): `zona: "mundo"`; la semilla va en `semilla` (y en `banderas.semilla`, que usan
las mazmorras); la posición, en `posicion`.

**Guion** (`assets/historia/`, ticket 048): `actores.ron` (id, nombre, color y letra en los mapas) y los diálogos
(`fundacion.ron`, 067). La historia en 3 actos y Tamoanchan se retiraron en el 067 (etiqueta git `v-zonas`). Lo que el
jugador decide queda en `banderas`: hoy `tenoch_saludo` y `tenoch_trato` (1 se presenta como Quetzalcóatl, 2 solo
mira) y `despertar_visto` (la escena de inicio). `codices_hallados` la suma el juego al encontrar un Códice.

**Datos de los compañeros** (`assets/datos/companeros.ron`, ticket 047): por compañero, vida y daño base con su
crecimiento por nivel, alcance, enfriamiento del golpe, velocidad, si ataca de lejos y sus habilidades (id,
enfriamiento, potencia, radio y duración). `xp_inactivos` es la fracción de experiencia que reciben los que esperan
en la aldea (hoy 0.4).

`opciones.json` guarda `pantalla_completa`, `silencio` (tecla M, ticket 056) y `ultima_ranura`. El `save.json` del juego de plataformas (v1) se copia a
`save.v1.bak` y no se migra.

## El guardado del juego de plataformas

El `save.json` del juego anterior (versión 1: huesos, habitantes, récords del Tonalli…) no se migra porque sus conceptos
no existen en el RPG (decisión del PO, regla 9). La primera vez que arranca el RPG lo copia a `save.v1.bak`. Su esquema
está documentado en la etiqueta git `v-plataformas`.
