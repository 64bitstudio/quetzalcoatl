# 056 — Audio por región y jefe

## Objetivo
`docs/definiciones/rpg-cenital.md`. H7. Temas procedurales por región, bioma y jefe; sonidos de combate cenital.

## Criterios de aceptación (TDD)
- Cada zona y jefe tiene tema asignado (prueba de cobertura).
- Sin cortes al cambiar de zona.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/music.rs` (puro):**
  - **11 temas procedurales:** las cuatro regiones de superficie, tres de hondura del Mictlán, guardianes y los tres jefes mayores. Cada uno con escala, tempo, instrumento, caracol, huéhuetl, teponaztli y ayoyotes, y una melodía determinista en frases A A' B A.
  - **13 efectos de combate y de escena.**
  - **`theme_for(zona)`:** asigna el tema a cada zona.
  - **`Mixer`:** fundido cruzado de 1.2 s.
- **`src/rpg/sound.rs`:**
  - carga todo como WAV en memoria al arrancar;
  - aplica el fundido con `set_sound_volume`;
  - toca los efectos;
  - M silencia, y se guarda en las opciones.
- **Efectos desde el mundo:** `World::update` compara cada cuadro con el anterior y pide los efectos (`World::sfx`), sin meter sonido en la lógica de combate. Los sonidos de escena (049) por fin suenan.
- **Pruebas:**
  - `every_zone_level_and_guardian_has_its_theme` (cobertura: todas las zonas, los 9 niveles y sus guardianes);
  - `every_theme_is_a_distinct_audible_loop`;
  - `changing_theme_crossfades_without_a_silent_gap` (los volúmenes suman 1 en cada cuadro del cambio);
  - `every_effect_and_scene_sound_exists`;
  - `the_world_asks_for_the_sounds_of_what_happens`.
- **Prueba en vivo:** el juego corrió 12 s con audio y el piloto automático, sin errores. La síntesis de todos los temas tarda unos 0.1 s.
- **Sin verificar (explícito):** Claude no puede escuchar el audio. Que suene bien queda para el PO (`docs/PENDIENTES.md`).
- 304 pruebas en verde; clippy limpio.
