# 001 — Arquitectura base: máquina de estados de alto nivel y RNG con semilla

## Objetivo
Separar `game.rs` y crear la máquina de estados Título → Tamoanchan → Partida → Resumen, más un RNG propio con semilla para mapa y recompensas (decisiones técnicas 1, 3 y 10 de docs/definiciones/roguelite-mictlan.md). Es la base de todos los demás tickets. No incluye contenido nuevo; el juego actual sigue jugable dentro del estado Partida.

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- `rng.rs` con PCG/xorshift: test que la misma semilla produce la misma secuencia y semillas distintas producen secuencias distintas.
- Estados `Titulo`, `Tamoanchan` (placeholder), `Partida`, `Resumen` en `flow.rs`; test de transiciones válidas (muerte → Resumen → Tamoanchan).
- `game.rs` dividido en módulos (`run.rs` y los que hagan falta) sin cambiar el comportamiento: las 15 pruebas actuales siguen en verde.
- Piloto `QZ_AUTO` y escenas `QZ_SCENE` siguen funcionando (prueba de humo sin panics).

## Hecho
- `src/flow.rs`: escenas `Titulo`, `Tamoanchan`, `Partida`, `Resumen` y eventos `Comenzar`, `EntrarPortal`, `Murio`, `Vencio`, `Continuar`, `Salir`, con `transition()` pura. `Game::go()` aplica la transición y sus efectos (`new_run` al entrar a Partida, `RunSummary` al entrar a Resumen).
- `src/rng.rs`: PCG32 con semilla + `mix_seed` (SplitMix64). `RunState { seed, rng }` en `run.rs`; el botín de cacao ya usa `self.run.rng.chance(0.10)`.
- `game.rs` pasó de ≈2 300 a ≈860 líneas: se movieron métodos completos, sin cambiar su lógica, a `run.rs`, `player.rs`, `boss.rs`, `render.rs` y `debug.rs`.
- **Cambio de comportamiento (acordado en la definición):** morir o vencer termina la partida → Resumen → Tamoanchan. Se eliminaron `respawn`, `reset_ambush` y `p_reset_extra`, que ya no tenían uso. Los altares siguen curando, pero ya no son puntos de reaparición. `State` quedó solo como sub-escena dentro de Partida (`Playing`, `Menu`, `Dead`).
- Pantallas nuevas: `draw_tamoanchan` (provisional, con contador de descensos) y `draw_resumen` (zona alcanzada, tiempo, bajas, combo máximo, nivel/habilidades, semilla), que reemplaza la vieja pantalla de victoria.
- Escenas de depuración `refugio` y `resumen`. Fuera de la partida, `QZ_AUTO` ahora confirma pantallas y recorre el ciclo completo.
- **Pruebas:** `cargo test` 24/24 en verde (15 previas + 5 de `rng` + 4 de `flow`); `cargo clippy --all-targets -- -D warnings` limpio. Prueba de humo `QZ_AUTO=1 QZ_SCENE=boss QZ_FRAMES=5000`: 3 descensos con el ciclo completo y sin panics. También corrieron sin panics las escenas title, refugio, resumen, play, build, menu, equip, mictlan y temple.
- **Hallazgo:** `QZ_AUTO=""` (variable vacía) activaba el piloto; ahora solo cuenta un valor no vacío y distinto de `0`.
- Revisión visual: es un binario nativo, así que no aplica Claude in Chrome. Se revisaron capturas de Tamoanchan y del Resumen, y se corrigió texto que se salía del panel.
- Gate QA automático del PR #2: sin hallazgos. Sin CI por decisión del PO (ver ticket 000).
- Docs actualizados: `docs/ARQUITECTURA.md` (flujo, aleatoriedad, módulos), `docs/COMPONENTES.md`, `docs/README.md` y `README.md`.
