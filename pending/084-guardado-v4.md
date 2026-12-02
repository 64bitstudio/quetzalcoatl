# 084 — Guardado v4 con migración desde v3

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, HU-5 y D7. Rompe compatibilidad del formato (regla 9, aprobado en el VoBo): 8 casillas de equipo y las asignaciones de consumible y comida, con migración automática y respaldo `.v3.bak`.

## Criterios de aceptación (TDD)
- Una partida v3 carga con sus 5 piezas en las casillas nuevas, sin perder nada, y queda el respaldo (prueba).
- Una partida v4 guardada y cargada vuelve igual (prueba).
- Pruebas y clippy en verde.
