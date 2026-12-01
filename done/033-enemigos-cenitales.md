# 033 — Enemigos cenitales: IA con ruta y telegrafía en el suelo

## Objetivo
`docs/definiciones/rpg-cenital.md`. H2, HU-2, D4. Reconvertir esqueleto, escudo, arquero, murciélago y Tzitzimitl con máquina de estados, A* y zona de daño anticipada.

## Criterios de aceptación (TDD)
- Prueba: A* encuentra ruta cuando existe y devuelve ninguna cuando no.
- Prueba: cada enemigo entra en preparación antes de dañar y marca su zona en el suelo.
- Sprites de los 5 tipos en 4 direcciones; capturas.
- Piloto automático: una sala con los 5 tipos se puede limpiar.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/path.rs`:** A* de 8 direcciones sin cortar esquinas, con tope de nodos y función de paso (a pie o volando).
- **`src/rpg/foe.rs`:** los 5 tipos reconvertidos a máquina de estados (vaga, persigue, prepara, golpea, recupera, aturdido).
  - **Persecución:** recta si hay línea de vista; si no, por A*.
  - **Telegrafía:** cada golpe se prepara marcando su zona en el suelo (círculo o banda) y con luz roja.
  - **Por tipo:**
    - Lancero: estocada.
    - Escudo: bloquea de frente los golpes normales; un golpe fuerte le rompe la guardia y lo aturde.
    - Arquero: guarda distancia y dispara flechas que los muros detienen.
    - Murciélago: vuela sobre agua y abismos y hace una picada en línea.
    - Tzitzimitl: deja caer una estrella donde estabas.
  - **Reglas comunes:** los que caminan no entran a los abismos. La esquiva perfecta aturde al atacante.
- **`src/rpg/combat.rs`:** resuelve los golpes y las flechas contra el héroe, muestra los textos "bloqueo" y "¡guardia rota!", quita a los muertos y cuenta las bajas.
- **`src/rpg/foe_art.rs`:**
  - **Esqueletos:** las 3 variantes de frente y de espaldas son nuevas (lanza, chimalli de frente o su revés, arco); de lado se reutilizan las del juego anterior. Al preparar, las cuencas pasan a amarillo.
  - **Murciélago y Tzitzimitl:** flotan de frente, que también sirve de lado, y tienen espalda nueva.
  - **Animación:** caminar ×4, preparar, golpear y daño; muerte con caída y desvanecido.
- **Zona `sala5`** con los cinco enemigos. `QZ_HOJA=enemigos` muestra la hoja.
- **Pruebas:**
  - En `path`:
    - `finds_a_route_around_walls_when_one_exists`;
    - `returns_none_when_the_goal_is_walled_off_or_across_a_pit`;
    - `diagonal_routes_are_as_short_as_possible`.
  - En `foe`:
    - `every_enemy_marks_its_zone_before_it_strikes`;
    - `the_shield_blocks_normal_hits_from_the_front_but_breaks_on_heavy_ones`;
    - `walkers_never_step_into_pits_and_flyers_cross_them`.
  - En `foe_art`:
    - `every_enemy_has_non_empty_frames_in_every_view`;
    - `skeleton_eyes_turn_yellow_while_winding_up`.
  - En `combat`: `the_autopilot_clears_a_room_with_all_five_enemy_kinds`. El piloto limpia la sala de los cinco, con vida alta porque lo que se mide es que se puede limpiar, no el balance.
- **Capturas:**
  - `docs/capturas/033-hoja-enemigos.png`;
  - `033-telegrafia.png`: círculo de la Tzitzimitl y línea del murciélago sobre el héroe;
  - `033-sala-de-los-cinco.png`.
- **Nota:** el murciélago y la Tzitzimitl usan su vista frontal también de lado, porque son voladores simétricos. Los esqueletos sí tienen 3 vistas propias.
- 183 pruebas en verde; clippy limpio.
