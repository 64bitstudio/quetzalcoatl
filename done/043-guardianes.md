# 043 — Guardianes de los 9 niveles

## Objetivo
`docs/definiciones/rpg-cenital.md`. H4, HU-4. Un guardián por nivel (los de 3, 6 y 9 son los jefes mayores).

## Criterios de aceptación (TDD)
- Cada guardián con fases telegrafiadas y pruebas de su lógica.
- Versión de repaso al repetir la mazmorra (sin escena).
- Capturas.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/guardian.rs`:** marco puro de guardianes.
  - **Ataques:** salto, embestida, zarpazo, anillo de choque, rocas que caen, navajas en cruz o estrella, ráfaga, emerger e invocar.
  - **Patrón por guardián y por fase.** La **fase 2** llega a la mitad de la vida: patrón más agresivo, preparaciones más cortas y una invocación, solo una vez.
  - **Versión de repaso** (la mazmorra ya estaba superada): sin presentación y con 70% de vida.
- **Los 6 guardianes de los niveles que no son de jefe mayor:**
  - **1, Itzcuintli del río:** salto, embestida, zarpazo; en fase 2 llama 2 perros.
  - **2, Tepetl, el cerro que choca:** ondas de choque y rocas; gólem con arte propio.
  - **4, Itzehécatl, viento de navajas:** cruz de navajas (estrella en fase 2) y ráfaga; vuela.
  - **5, Pantecatl, el abanderado:** bloquea de frente, embiste y golpea en anillo; llama esqueletos.
  - **7, Océlotl, devorador de corazones:** embestidas encadenadas, 3 en fase 2.
  - **8, Ahuízotl mayor:** bajo tierra; emerge en uno de varios círculos marcados y en fase 2 llama a un Ahuízotl.
  - Los de los niveles 3, 6 y 9 son los jefes mayores del 044; mientras tanto, ahí sigue el élite provisional.
- **Telegrafía:** formas nuevas (`Anillo`, `Cruz`, `Rocas`) que se dibujan con la misma marca roja.
- **Pantalla:** presentación con nombre y título al entrar, y barra del guardián arriba al centro, que cambia de color en fase 2.
- **Pruebas:**
  - En `guardian`:
    - `every_level_but_the_major_bosses_has_its_guardian_with_a_name`;
    - `phase_two_is_more_aggressive_and_summons_only_once`;
    - `every_attack_marks_a_zone_that_reaches_the_hero_or_starts_at_the_guardian`;
    - `the_review_version_is_weaker`.
  - En `foe_art`: `the_hill_guardian_has_its_own_art`.
  - En `delve`:
    - `the_autopilot_beats_every_guardian_going_through_phase_two`: el piloto, con vida de sobra, vence a los 6 en peleas de entre 17 s y 3.5 min de juego y siempre pasa por la fase 2.
    - `a_repeated_dungeon_brings_the_review_version_of_its_guardian`.
- **Escenas:** la presentación es un letrero. Las escenas del 049 la cambiarán por una escena la primera vez; la versión de repaso ya no tiene presentación.
- **Capturas:** `docs/capturas/043-guardianes.png` (los 6 peleando con su zona marcada) y `043-presentacion.png`.
- 241 pruebas en verde; clippy limpio.
