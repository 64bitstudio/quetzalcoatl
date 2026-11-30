# 013 — Balance, QA y piloto automático de partida completa

## Objetivo
Cierre de la épica de docs/definiciones/roguelite-mictlan.md: balancear builds y dificultad, y extender `QZ_AUTO` para jugar partidas completas como prueba de humo.

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- El piloto completa partidas de prueba (con semilla fija) sin panics ni trabas.
- Duración media de una partida completa entre 20 y 30 min (decisión P6), medida en sesiones de prueba.
- Revisión del agente qa-engineer sin hallazgos sin resolver.
