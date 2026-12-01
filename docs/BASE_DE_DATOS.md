# Datos persistentes

No hay base de datos ni servidor. El progreso entre partidas vive en **un archivo JSON local** (`src/meta.rs`).

## Dónde está

| Sistema | Ruta por defecto |
|---|---|
| macOS | `~/Library/Application Support/quetzalcoatl/save.json` |
| Linux | `~/.local/share/quetzalcoatl/save.json` |
| Windows | `%APPDATA%\quetzalcoatl\save.json` |

`QZ_SAVE=<ruta>` la cambia (las pruebas, capturas y el piloto automático la usan para no tocar el progreso real).

## Cuándo se guarda

- Al volver a Tamoanchan desde el resumen de una partida.
- Al salir del juego (Esc en el título o cerrar la ventana).

La escritura es atómica: se escribe `save.json.tmp` y se renombra a `save.json`.

## Esquema (versión 1)

| Campo | Tipo | Para qué |
|---|---|---|
| `version` | número | Versión del formato. Hoy `1`. |
| `huesos` | número | Huesos acumulados para la aldea: al caer se conserva la mitad (redondeo hacia arriba) de los rescatados; al ganar, todos. |
| `habitantes` | lista de texto | Ids de los habitantes creados (`amanteca`, `ehecatzin`, `tlacuilo`, `tlatlauhqui`, `pochteca`, `chalchiuhtli`, `tlamatini`, `ticitl`, `xoloitzcuintli`). |
| `desbloqueos` | conjunto de texto | Desbloqueos horizontales. `"prologo"` = el prólogo ya se jugó. |
| `soles_vencidos` | número | Sol más alto en que se ganó (0 = ninguna victoria). Abre el siguiente: `max_sun = soles_vencidos + 1` (tope 5). |
| `sol` | número (1–5) | Sol elegido en Tamoanchan para el próximo descenso (0 en guardados viejos se toma como 1). |
| `dialogos_vistos` | conjunto de texto | Ids de diálogos ya leídos (`c01`…, `x01`…, `e01`…, `m01`…). |
| `estadisticas.partidas` | número | Partidas terminadas. |
| `estadisticas.muertes` / `victorias` | número | Cómo terminaron. |
| `estadisticas.mejor_combo` | número | Combo más alto de todas las partidas. |
| `estadisticas.bajas_totales` | número | Enemigos derrotados en total. |
| `estadisticas.zona_max` | número | Nivel del Mictlán más profundo alcanzado (1–9). |
| `estadisticas.codices` | número | Códices encontrados en total (abre diálogos). |
| `diario` | mapa `AAAA-MM-DD` → récord | Tonalli del día (fecha del centro de México): resultado del intento oficial (`nivel_alcanzado` 1–9 o 10 = victoria, `tiempo_s`, `combo_max`, `oficial`) y `mejor_practica` (mejor nivel en intentos de práctica). |
| `opciones.silencio` | sí/no | Si el audio está silenciado (tecla M). |
| `equipo` | 3 números (0–3) | Arma sagrada, cabeza y capa elegidas en Tamoanchan (0 Quetzal, 1 Ehécatl, 2 Xiuhcóatl, 3 Jade). |

Todos los campos tienen valor por defecto: un guardado al que le falten campos (de una versión anterior del juego) se
carga igual y los campos nuevos empiezan vacíos.

## Si el archivo está dañado

Si el JSON no se puede leer, no tiene versión, es de una versión desconocida o tiene campos con tipos incorrectos:

1. Se mueve a `save.json.bak` (o `save.json.bak.1`, `.bak.2`… sin pisar respaldos anteriores).
2. Se crea un `save.json` nuevo y válido.
3. Se avisa al jugador en el título/Tamoanchan; el detalle técnico va al log (stderr).

Si al guardar hay un error de disco, también se avisa al jugador en pantalla.

## Guardado v2 del RPG (ticket 039)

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

