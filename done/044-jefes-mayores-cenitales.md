# 044 — Jefes mayores cenitales

## Objetivo
`docs/definiciones/rpg-cenital.md`. H4, D4. Tezcatlipoca, Itzpapálotl y Mictlantecuhtli rediseñados para vista cenital.

## Criterios de aceptación (TDD)
- Fases y patrones con pruebas.
- Piloto automático en modo dios termina cada pelea.
- Capturas por fase.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Los tres jefes mayores** usan el marco de los guardianes (043) con una **tercera fase** a la cuarta parte de su vida. Cada fase tiene su patrón, preparaciones cada vez más cortas y una invocación por fase.
  - **Tezcatlipoca, nivel 3:**
    - fase 1: ráfaga de obsidiana, espejo humeante (desaparece y reaparece junto a ti) y anillo de humo;
    - fase 2: llama a un jaguar, navajas en cruz y dos espejos;
    - fase 3: navajas en estrella y tres espejos.
  - **Itzpapálotl, nivel 6:** vuela.
    - fase 1: lluvia de plumas de obsidiana y picada;
    - fase 2: llama tzitzimime, estrella de navajas;
    - fase 3: todo más seguido.
  - **Mictlantecuhtli, nivel 9:**
    - fase 1: zarpazo, onda de muerte y huesos que caen;
    - fase 2: llama 3 esqueletos;
    - fase 3: llama una Tzitzimitl, estrella, onda mayor.
    - Al vencerlo: "¡Mictlantecuhtli cae! Los huesos preciosos son tuyos." El final de la historia es del 053.
- **Arte:** reutiliza las figuras grandes del juego anterior, igual desde todas las vistas porque son jefes de frente, más grandes que el héroe y con aura de su color (violeta, rojo y verde espectral).
- **Sala sellada:** mientras viva el guardián o el jefe, las puertas se sellan con barras de obsidiana y no se puede salir.
  - **Hallazgo:** sin esto, en la prueba el piloto salió por una puerta a mitad de la pelea contra Tezcatlipoca y nunca volvió.
  - **Aplica también a los guardianes del 043.**
- **Pruebas:**
  - `major_bosses_have_three_phases_each_harsher_and_summon_once_per_phase`.
  - `every_attack_marks_a_zone_that_reaches_the_hero_or_starts_at_the_guardian`, ahora con las 3 fases de los jefes.
  - `the_major_bosses_have_their_art_with_distinct_poses`.
  - `the_autopilot_in_god_mode_finishes_each_major_boss_through_its_three_phases`: el piloto en modo dios vence a los tres pasando por las tres fases.
  - `the_guardian_room_is_sealed_until_the_guardian_falls`.
- **Depuración:** `QZ_FASE=2|3` empieza la pelea en esa fase.
- **Capturas:**
  - `docs/capturas/044-jefes-por-fase.png`: cada jefe en cada fase, con su zona marcada.
  - `044-jefes-mayores.png`.
  - `044-presentacion-tezcatlipoca.png`.
- 247 pruebas en verde; clippy limpio.
