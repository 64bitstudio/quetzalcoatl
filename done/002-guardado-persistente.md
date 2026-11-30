# 002 — Guardado persistente versionado

## Objetivo
Implementar `meta.rs` con `SaveData` en JSON versionado (serde + serde_json + dirs) en el directorio de datos del usuario (HU-13 y decisión técnica 5 de docs/definiciones/roguelite-mictlan.md).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Test de ida y vuelta: serializar y deserializar `SaveData` conserva todos los campos.
- Archivo dañado o de versión desconocida: se respalda como `.bak`, se crea uno nuevo y se informa al jugador (test con archivo corrupto).
- Se guarda al volver a Tamoanchan y al salir del juego.

## Hecho
- `src/meta.rs`: `SaveData` v1 (`SAVE_VERSION = 1`) con serde. Campos: huesos, habitantes, desbloqueos, Soles vencidos, diálogos vistos, estadísticas, récords diarios y opciones; todos con valor por defecto. Ruta: `dirs::data_dir()/quetzalcoatl/save.json`, que se cambia con `QZ_SAVE`. Escritura atómica (`save.json.tmp` + renombrar).
- **Recuperación:** un JSON inválido, sin versión, de versión desconocida o con tipos incorrectos se mueve a `save.json.bak` (`.bak.1`, `.bak.2`… sin pisar respaldos anteriores) y se crea un guardado nuevo válido. El jugador ve un aviso en el título y en Tamoanchan (`draw_save_msg`), y el detalle técnico va al log. Un error al escribir también se avisa en pantalla.
- **Cuándo se guarda:** al pasar del Resumen a Tamoanchan (`go` → `persist`) y al salir (Esc en el título o cerrar la ventana, gracias a `prevent_quit` + `is_quit_requested`).
- Cada partida terminada suma a `estadisticas` (`record_run`). Tamoanchan muestra descensos, victorias, mejor combo y bajas. El silencio (M) se guarda y se restaura al arrancar.
- **Pruebas:** `cargo test` 33/33 (24 previas + 9 de `meta`: ida y vuelta, guardar/cargar de disco, archivo inexistente, archivo corrupto con respaldo idéntico al original, versión desconocida, sin versión, tipos incorrectos, guardado viejo sin campos nuevos, respaldos que no se pisan). `clippy` estricto limpio.
- **Integración real con `QZ_SAVE`:** un archivo `{roto` se respaldó tal cual y el juego arrancó con un guardado nuevo y el aviso visible. 5 000 frames del piloto dejaron en disco `partidas: 2, muertes: 2, mejor_combo: 9, bajas_totales: 17, zona_max: 4`.
- **Hallazgo corregido:** el primer aviso mostraba al jugador el error técnico del parser en inglés; ahora el texto es claro y el detalle queda solo en el log. Además, el aviso se borra al empezar una partida.
- **Pendiente registrado** en `docs/PENDIENTES.md`: la línea de controles del título se sale de la pantalla (no es de este ticket).
- Gate QA del PR #3: sin hallazgos. Sin CI por decisión del PO.
- Docs: `docs/BASE_DE_DATOS.md` (ruta, cuándo se guarda, esquema, recuperación), `ARQUITECTURA.md`, `docs/README.md`, `COMPONENTES.md` y `README.md`.
