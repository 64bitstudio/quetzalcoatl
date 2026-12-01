# 035 — Trampas de suelo cenitales

## Objetivo
`docs/definiciones/rpg-cenital.md`. H2, D9. Sustituyen a `hazards` (aplastadores y viento verticales): pinchos, lava que crece, flechas de pared, suelo que se rompe, etc.

## Criterios de aceptación (TDD)
- Pruebas de ciclo (aviso, activa, inactiva) por trampa.
- Prueba: toda trampa avisa antes de dañar.
- Capturas.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/traps.rs`:** 4 trampas con ciclo puro.
  - **Pinchos (`^`):** las puntas asoman en el aviso y salen en el activo. Las filas van desfasadas, como ola.
  - **Fumarola (`&`):** círculo brillante en el aviso y columna de fuego en el activo.
  - **Lanzadardos (`>` `<`):** van en el muro; marcan su línea de disparo y sueltan un dardo que los muros detienen.
  - **Suelo quebradizo (`%`):** cruje al pisarlo, se hunde 3 s (se vuelve abismo) y se repara.
- **En el mundo:**
  - las trampas se crean con la zona;
  - dañan una vez por activación;
  - el aviso usa la misma marca roja que los enemigos;
  - el suelo quebradizo no sirve de punto de reaparición. Sin esto, el héroe reaparecía sobre la misma losa y volvía a caer; lo atrapó la prueba.
- **Zona `trampas`** (pasillo de prueba).
- **Pruebas:**
  - `each_cyclic_trap_goes_calm_warn_active`: además revisa que cada aviso dure al menos 0.6 s.
  - `every_trap_warns_before_it_harms`.
  - `crumbling_floor_sinks_after_being_stepped_and_comes_back`.
  - `a_dart_launcher_fires_once_per_cycle`.
  - `traps_in_the_world_hurt_once_per_activation_and_crumbling_floor_drops_you`.
- **Lava que crece:** no se hizo; la fumarola cubre el peligro de fuego. Queda anotado en PENDIENTES por si se quiere como trampa aparte.
- **Captura:** `docs/capturas/035-trampas.png` (4 momentos: pinchos, avisos de dardos y fumarolas, fuego, losa hundida).
- 191 pruebas en verde; clippy limpio.
