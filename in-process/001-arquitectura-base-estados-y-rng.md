# 001 — Arquitectura base: máquina de estados de alto nivel y RNG con semilla

## Objetivo
Separar `game.rs` y crear la máquina de estados Título → Tamoanchan → Partida → Resumen, más un RNG propio con semilla para mapa y recompensas (decisiones técnicas 1, 3 y 10 de docs/definiciones/roguelite-mictlan.md). Es la base de todos los demás tickets. No incluye contenido nuevo; el juego actual sigue jugable dentro del estado Partida.

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- `rng.rs` con PCG/xorshift: test que la misma semilla produce la misma secuencia y semillas distintas producen secuencias distintas.
- Estados `Titulo`, `Tamoanchan` (placeholder), `Partida`, `Resumen` en `flow.rs`; test de transiciones válidas (muerte → Resumen → Tamoanchan).
- `game.rs` dividido en módulos (`run.rs` y los que hagan falta) sin cambiar el comportamiento: las 15 pruebas actuales siguen en verde.
- Piloto `QZ_AUTO` y escenas `QZ_SCENE` siguen funcionando (prueba de humo sin panics).
