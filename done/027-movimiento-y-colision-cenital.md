# 027 — Movimiento 8 direcciones, colisión y cámara cenital

## Objetivo
`docs/definiciones/rpg-cenital.md`. H1, HU-1, D1/D2. Sustituye la física de plataformas por movimiento cenital con colisión por ejes, deslizamiento en esquinas, cámara con zona muerta y y-sort.

## Criterios de aceptación (TDD)
- Prueba: la velocidad diagonal es igual a la recta (normalizada).
- Pruebas de colisión: no atraviesa muros; se desliza por el borde; el corner nudge libra esquinas de hasta 4 px.
- Prueba: caer a un abismo resta vida y reaparece en el último suelo firme.
- Prueba de y-sort: la entidad más abajo se dibuja después.
- Escena de depuración jugable caminando en una sala de prueba; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Estrategia:** el RPG vive en `src/rpg/` junto al juego de plataformas; se entra con `QZ_SCENE=cenital`. El juego normal no cambió.
- **`rpg/motion.rs`, lógica pura con 8 pruebas:**
  - `diagonal_is_as_fast_as_straight`: velocidad normalizada.
  - `walls_stop_you_and_you_end_flush_against_them`: nunca termina dentro de un muro, desde 4 direcciones.
  - `walking_diagonally_into_a_wall_slides_along_it`.
  - `corner_nudge_frees_corners_up_to_4_px`: entra al pasillo con desfases de −4 a +4 px y se atora más allá.
  - `falling_into_a_pit_costs_life_and_returns_to_firm_ground`: cuenta el centro de los pies; la vida no baja de 0.
  - `y_sort_draws_lower_entities_last`, con empates estables.
  - `camera_has_a_dead_zone_and_stays_in_bounds`.
  - `facing_follows_movement_and_keeps_axis_in_diagonals`.
- **`rpg/world.rs`, sala de prueba de 40×24 tiles con 3 pruebas:**
  - el inicio está en suelo firme;
  - caer al abismo quita 1 vida y regresa a suelo firme;
  - en 2,000 cuadros, el piloto nunca termina dentro de un muro.
- **Capturas:** `docs/capturas/027-sala-cenital*.png`. En la primera, el héroe aparece delante de un pilar (y-sort). El piloto cae 2 veces al abismo y reaparece (registro: `vida=3 caidas=2`).
- **Docs:** `docs/README.md` (modo cenital) y `docs/ARQUITECTURA.md` (sección `src/rpg/`).
- **Arte provisional:** muros, héroe y pilares son rectángulos. El terreno 3/4 llega en el 029 y el héroe en el 030.
- **Hallazgo:** la prueba de glifos (`font.rs`) leía solo los archivos directos de `src/` y truena al encontrar una carpeta. Ahora recorre subcarpetas, así que también revisa los textos de `src/rpg/`.
- **Mejora (regla 10):** el script local que abre los PRs abrió el #31 aunque una prueba fallaba. Ahora aborta si `cargo test` o clippy fallan.
- 145 pruebas en verde; clippy limpio.
