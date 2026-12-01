# 035 — Trampas de suelo cenitales

## Objetivo
`docs/definiciones/rpg-cenital.md`. H2, D9. Sustituyen a `hazards` (aplastadores y viento verticales): pinchos, lava que crece, flechas de pared, suelo que se rompe, etc.

## Criterios de aceptación (TDD)
- Pruebas de ciclo (aviso, activa, inactiva) por trampa.
- Prueba: toda trampa avisa antes de dañar.
- Capturas.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
