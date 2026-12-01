# 032 — Combate cenital del héroe

## Objetivo
`docs/definiciones/rpg-cenital.md`. H2, HU-2, D4. Combo de 3 golpes direccional, carga, esquiva con invulnerabilidad y esquiva perfecta, especial con tonalli, hitstop, frenesí y números de daño.

## Criterios de aceptación (TDD)
- Pruebas puras: arco de golpe por dirección, ventanas de esquiva y esquiva perfecta, gasto y recarga de tonalli, fórmula de daño con mínimo 1.
- Prueba: el tercer golpe empuja más que los dos primeros.
- Escena de depuración contra un muñeco; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
