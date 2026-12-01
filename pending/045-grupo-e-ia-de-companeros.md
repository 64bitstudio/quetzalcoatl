# 045 — Grupo e IA de compañeros

## Objetivo
`docs/definiciones/rpg-cenital.md`. H5, HU-5, D5. `Party`, IA con A* y órdenes; Xólotl como primer compañero.

## Criterios de aceptación (TDD)
- Prueba: los compañeros siguen al líder rodeando obstáculos.
- Prueba: un compañero atorado más de 2 s aparece junto al líder.
- Prueba: cada orden cambia el estado de la IA.
- Piloto automático con compañeros: atascos contados y por debajo del umbral definido en el ticket.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
