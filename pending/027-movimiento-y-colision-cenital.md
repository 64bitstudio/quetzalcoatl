# 027 — Movimiento 8 direcciones, colisión y cámara cenital

## Objetivo
`docs/definiciones/rpg-cenital.md`. H1, HU-1, D1/D2. Sustituye la física de plataformas por movimiento cenital con colisión por ejes, deslizamiento en esquinas, cámara con zona muerta y y-sort.

## Criterios de aceptación (TDD)
- Prueba: la velocidad diagonal es igual a la recta (normalizada).
- Pruebas de colisión: no atraviesa muros; se desliza por el borde; el corner nudge libra esquinas de hasta 4 px.
- Prueba: caer a un abismo resta vida y reaparece en el último suelo firme.
- Prueba de y-sort: la entidad más abajo se dibuja después.
- Escena de depuración jugable caminando en una sala de prueba; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
