# 037 — Inventario y equipo en 5 ranuras

## Objetivo
`docs/definiciones/rpg-cenital.md`. H3, HU-3. Equipo persistente con comparación de atributos; consumibles.

## Criterios de aceptación (TDD)
- Prueba: equipar cambia los atributos y la comparación muestra la diferencia correcta.
- Prueba: los consumibles se gastan y aplican su efecto.
- Prueba: el inventario respeta su capacidad.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
