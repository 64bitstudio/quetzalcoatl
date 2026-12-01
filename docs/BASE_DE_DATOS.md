# Datos persistentes

No hay base de datos ni servidor. Cada aventura del RPG es un archivo JSON local, escrito de forma atómica (se escribe
un temporal y se renombra), y las opciones van aparte.

| Sistema | Carpeta de datos |
|---|---|
| macOS | `~/Library/Application Support/quetzalcoatl/` |
| Linux | `~/.local/share/quetzalcoatl/` |
| Windows | `%APPDATA%\quetzalcoatl\` |

`QZ_SAVE_DIR=<carpeta>` la cambia; las pruebas y capturas la usan para no tocar el progreso real.

## Aventuras (guardado v2, ticket 039)

No hay base de datos: cada aventura es un JSON en `<datos del usuario>/quetzalcoatl/rpg-N.json` (N = 1..3), versión 2.

| Campo | Para qué |
|---|---|
| `version` | Siempre 2. Otra versión, o un archivo dañado, se respalda como `.json.bak` y la ranura queda vacía. |
| `zona`, `nombre_zona`, `altar` | Dónde se continúa y se reaparece: zona y tile del último altar. |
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

**Mundo abierto** (ticket 067): una partida nueva guarda `zona: "mundo"`, la semilla del mundo en
`banderas.semilla` y la casilla donde está el héroe en `altar` (hasta los altares del viento, 070, y el guardado v3,
068). Una partida guardada en una zona retirada (Tamoanchan, Tollan...) se abre en el mundo abierto.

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
