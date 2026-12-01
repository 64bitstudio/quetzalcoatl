# 040 — Generador de mazmorras llave y candado

## Objetivo
`docs/definiciones/rpg-cenital.md`. H4, HU-4, D3. Grafo de salas con semilla, llaves, ciclos y guardián.

## Criterios de aceptación (TDD)
- Prueba: misma semilla, misma mazmorra.
- Prueba sobre 1,000 semillas por nivel: el guardián es alcanzable y cada llave se alcanza antes de su puerta.
- Prueba: 8–14 salas, al menos 1 de reto y 1 de don.
- Prueba: repetir una mazmorra superada usa otra semilla.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
