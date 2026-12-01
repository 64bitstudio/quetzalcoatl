# 057 — Mazmorra del día (Tonalli)

## Objetivo
`docs/definiciones/rpg-cenital.md`. H7, P2. Mazmorra opcional con la semilla del calendario, desde el acto 2, sin afectar la historia.

## Criterios de aceptación (TDD)
- Prueba: misma fecha, misma mazmorra para todos.
- Prueba: no modifica banderas de historia.
- Récord local del día.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
