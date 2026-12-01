# 039 — Guardado v2, altares y muerte híbrida

## Objetivo
`docs/definiciones/rpg-cenital.md`. H3, HU-10, D7 (cambio que rompe compatibilidad, VoBo de la regla 9 dado el 2026-11-30). 3 ranuras, altares, respaldo del v1, muerte que conserva nivel y equipo y pierde dones, Códices y 50% del cacao (P1).

## Criterios de aceptación (TDD)
- Prueba: guardar y cargar una ranura conserva todo (ida y vuelta).
- Prueba: un guardado v1 se respalda como `*.v1.bak` sin borrarse y se empieza una aventura nueva.
- Prueba: la muerte conserva nivel, xp, equipo e inventario y aplica las pérdidas acordadas.
- Escritura atómica y respaldo de archivos dañados se conservan.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
