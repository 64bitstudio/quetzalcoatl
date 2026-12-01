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

**Guion** (`assets/historia/`, ticket 048): `actores.ron` (id, nombre, color y letra en los mapas) y los diálogos por
parte de la historia (`tamoanchan.ron`). Lo que el jugador decide queda en `banderas`, por ejemplo `trato_mictlan`
(1 = pedir los huesos con respeto, 2 = arrebatarlos), y las del acto 1: `espejo_destino` (1 roto, 2 guardado),
`cihua_camino` (1 baja con el grupo, 2 vuelve), `cihua_fuera` (está en Tlalocan) y `acto`; y las del acto 2:
`aguila_destino` (1 baja con el grupo, 2 salta al fuego) e `itz_trato` (1 tzitzimime sueltas, 2 encerradas); y las del
acto 3: `micteca` (1 aliada, 2 sigue solo, 3 enemiga), `mictlan_prueba` (1 astucia, 2 fuerza), `huesos_salvados`,
`final` (1 El Quinto Sol camina, 2 Gente de huesos rotos, 3 La noche de Tezcatlipoca; la pone la regla de
`endings.rs`) y `fin` (la historia terminó). `codices_hallados` la suma el juego al encontrar un Códice.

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
