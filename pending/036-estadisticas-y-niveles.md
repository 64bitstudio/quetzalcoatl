# 036 — Estadísticas, experiencia y niveles

## Objetivo
`docs/definiciones/rpg-cenital.md`. H3, HU-3. Atributos (vida, fuerza, tonalli, defensa, agilidad), curva de experiencia en datos, tope 30.

## Criterios de aceptación (TDD)
- Prueba de la curva 1→30 (monótona, sin saltos absurdos).
- Prueba: subir de nivel aumenta atributos según datos.
- Prueba: los dones se suman a los atributos y desaparecen al salir de la mazmorra.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
