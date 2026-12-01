# 032 — Combate cenital del héroe

## Objetivo
`docs/definiciones/rpg-cenital.md`. H2, HU-2, D4. Combo de 3 golpes direccional, carga, esquiva con invulnerabilidad y esquiva perfecta, especial con tonalli, hitstop, frenesí y números de daño.

## Criterios de aceptación (TDD)
- Pruebas puras: arco de golpe por dirección, ventanas de esquiva y esquiva perfecta, gasto y recarga de tonalli, fórmula de daño con mínimo 1.
- Prueba: el tercer golpe empuja más que los dos primeros.
- Escena de depuración contra un muñeco; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/fight.rs`, lógica pura:**
  - combo de 3 golpes en arco por dirección, con ventanas activas y encadenado a partir del 35% de cada golpe;
  - carga mantenida que suelta un giro;
  - esquiva con invulnerabilidad y esquiva perfecta;
  - especial con tonalli (gasto y recarga por golpe);
  - frenesí;
  - pausa de impacto;
  - fórmula de daño con mínimo 1.
- **`src/rpg/combat.rs`:**
  - acciones del héroe en el mundo (la esquiva cancela ataques);
  - un daño por golpe y por enemigo;
  - empuje, números flotantes, temblor y cámara lenta en la esquiva perfecta;
  - daño al héroe con invulnerabilidad breve (`hurt_hero`, que usarán los enemigos del 033);
  - estela del tajo, del giro y del especial;
  - aura de frenesí;
  - barras de vida, tonalli y frenesí en el HUD;
  - piloto de pelea `QZ_AUTO=pelea`.
- **Muñeco de práctica (`src/rpg/foe.rs`, letra `U`):** se desliza al recibir golpes, cae al quedarse sin vida, se levanta y se cura solo.
- **Zona `arena` (patio de armas):** sirve como escena de depuración (`QZ_ZONA=arena`).
- **Animación:** el héroe usa sus cuadros de golpe, la pose de carga, el giro (recorre las 4 vistas), la esquiva con estela y la pose de daño.
- **Pruebas:**
  - En `fight`:
    - `each_hit_reaches_what_is_in_front_and_not_behind`, en las 4 direcciones;
    - `the_third_hit_pushes_harder_and_hits_harder`;
    - `dodge_windows_perfect_then_evade_then_hit`;
    - `tonalli_is_spent_by_the_special_and_refilled_by_hitting`;
    - `damage_scales_with_strength_and_never_drops_below_one`;
    - `the_combo_chains_only_when_asked_and_charging_needs_holding`.
  - En `combat`:
    - `hitting_the_dummy_damages_it_once_per_swing_and_fills_the_bars`;
    - `the_autopilot_knocks_down_every_dummy`;
    - `a_perfect_dodge_slows_time_and_a_late_one_takes_damage`;
    - `the_special_spends_tonalli_and_hits_all_around`.
  - En `foe`: `the_dummy_slides_when_hit_falls_and_gets_back_up`.
- **Hallazgos en el camino:**
  - La letra `D` del muñeco chocaba con las letras de salida (A–H); ahora es `U`.
  - El piloto pisaba la salida de la arena al perseguir un muñeco empujado; la salida pasó al muro.
  - Los enemigos se encimaban en el héroe; se agregó una separación suave.
- **Vida del héroe:** sube de 5 a 12 en el modo cenital, para que el daño de los enemigos tenga escala. El ajuste fino queda para el balance (058).
- **Controles:** hablar pasa a E/Enter; Z/J atacan. Cerca de un habitante, atacar también le habla.
- **Capturas:** `docs/capturas/032-combate.png` (4 momentos del combo) y `032-arena.png`.
- 174 pruebas en verde; clippy limpio.
