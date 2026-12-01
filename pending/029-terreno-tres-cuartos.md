# 029 — Terreno 3/4: tapas, caras frontales y suelos

## Objetivo
`docs/definiciones/rpg-cenital.md`. H1, D1/D8. Adaptar `terrain` al autotiling de tapas en vista cenital, caras frontales de muros por bioma, suelos con variación; luz y paralaje adaptados.

## Criterios de aceptación (TDD)
- Prueba: cada muro con suelo debajo dibuja su cara frontal; sin cara cuando hay muro debajo.
- Prueba: la variación de suelo no repite el mismo patrón en vecinos (como `no_repeat`).
- Horneado por zona dentro del presupuesto de rendimiento (≤ 60 ms en transición, 60 fps sostenidos).
- Capturas de un bioma de prueba y de la superficie.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
