# 030 — Héroe en 4 direcciones (piloto de arte R1)

## Objetivo
`docs/definiciones/rpg-cenital.md`. H1, D8, riesgo R1. Guerrero serpiente en 4 direcciones con quieto, caminar, atacar ×3, esquivar, daño y caer. Revisión del PO antes de producir el resto del arte.

## Criterios de aceptación (TDD)
- Prueba: las 4 direcciones × animaciones generan sprites distintos y no vacíos.
- Prueba: los 64 atavíos siguen viéndose distintos en vista cenital.
- Hoja de capturas del héroe en todas las direcciones.
- Revisión del PO del piloto anotada en el ticket (o en PENDIENTES si se continúa por instrucción de seguir).
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
