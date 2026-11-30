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
| `soles_vencidos` | número | Cuántos de los Cinco Soles se han vencido (ticket 011). |
| `dialogos_vistos` | conjunto de texto | Ids de diálogos ya leídos (`c01`…, `x01`…, `e01`…, `m01`…). |
| `estadisticas.partidas` | número | Partidas terminadas. |
| `estadisticas.muertes` / `victorias` | número | Cómo terminaron. |
| `estadisticas.mejor_combo` | número | Combo más alto de todas las partidas. |
| `estadisticas.bajas_totales` | número | Enemigos derrotados en total. |
| `estadisticas.zona_max` | número | Nivel del Mictlán más profundo alcanzado (1–9). |
| `estadisticas.codices` | número | Códices encontrados en total (abre diálogos). |
| `diario` | mapa `AAAA-MM-DD` → récord | Récord del Tonalli del día: `nivel_alcanzado`, `tiempo_s`, `combo_max`, `oficial` (ticket 011). |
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
