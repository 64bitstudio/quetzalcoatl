# 046 — Cambio de líder, caída y HUD de grupo

## Objetivo
`docs/definiciones/rpg-cenital.md`. H5, HU-5. Tecla de cambio, caída y levantada tras el combate, derrota solo si cae todo el grupo.

## Criterios de aceptación (TDD)
- Prueba: el cambio de líder pasa el control y la cámara.
- Prueba: si cae el líder y queda alguien, el control pasa a ese miembro.
- Prueba: derrota solo con todo el grupo caído.
- HUD de grupo legible; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
