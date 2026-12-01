# 058 — Balance y piloto de 8–12 h; documentación final

## Objetivo
`docs/definiciones/rpg-cenital.md`. H7. Ajustar curva, daño, economía y duración; docs finales.

## Criterios de aceptación (TDD)
- Medición de la duración de la historia principal con registro de partida (piloto + playtest del PO).
- Docs (README, ARQUITECTURA, COMPONENTES) reflejan el RPG.
- PENDIENTES revisado con el PO.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho (parcial: faltan el playtest y la revisión del PO)
- **El RPG es el juego por omisión:** `cargo run` abre la pantalla de ranuras del RPG. El plataformas queda para consulta con `QZ_JUEGO=plataformas` (y sus escenas de depuración); su versión completa está en la etiqueta `v-plataformas`. Hasta aquí el RPG solo entraba con `QZ_SCENE=cenital`.
- **Medición de la duración:** la prueba `the_main_story_duration_is_measured_and_logged` hace que el piloto, sin modo dios, limpie las 9 mazmorras de la historia subiendo de nivel solo con lo que gana. Suma caminar, muertes, lectura del guion y superficie.
  - **Resultado:** un jugador perfecto tarda unos **87 min (1.5 h)** en la historia principal. El estimado humano (×2.5, más las secundarias) es de **4 a 5 h**, por debajo de la meta de 8–12 h.
  - **No se infló** la vida de los enemigos para llegar al número. Las opciones para el PO están en `docs/PENDIENTES.md`, punto 1.
- **Registro de partida para el playtest del PO:**
  - se guarda en `Partida::registro`: tiempo por acto, en mazmorra, en superficie y en historia, y muertes por nivel;
  - la pestaña Estado muestra el tiempo por acto.

  Prueba: `the_play_log_counts_time_by_act_and_place_and_deaths_by_level`.
- **Estado reacomodado:** el final alcanzado y el récord del día pasaron a la columna derecha y el grupo a su pestaña. Antes se salían del panel.
- **Documentación final:**
  - `README.md` y `docs/README.md` reescritos para el RPG: controles, cómo se juega, datos y variables de depuración;
  - `docs/ARQUITECTURA.md` empieza con la visión general del RPG (diagrama, un cuadro de `World::update` y la tabla de módulos), sigue con el detalle por ticket y deja el plataformas en un anexo;
  - `docs/COMPONENTES.md` empieza con la tabla de pantallas del RPG;
  - `docs/PENDIENTES.md` abre con un resumen por prioridad para la revisión final.
- **Capturas:** `docs/capturas/058-arranque-rpg.png` y `058-estado-registro.png`.
- 308 pruebas en verde; clippy limpio.

## Falta para cerrar (depende del PO)
- **Playtest del PO** con el registro de partida, para calibrar la duración real.
- **Decisión sobre la meta de 8–12 h** frente a lo medido (opciones en `docs/PENDIENTES.md`).
- **Revisión de `docs/PENDIENTES.md`** con el PO.
