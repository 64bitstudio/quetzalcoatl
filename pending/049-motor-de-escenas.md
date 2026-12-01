# 049 — Motor de escenas y retratos

## Objetivo
`docs/definiciones/rpg-cenital.md`. H6, HU-6. Intérprete de comandos (mover, mirar, decir, esperar, cámara, fundido, sonido); acelerar y saltar.

## Criterios de aceptación (TDD)
- Pruebas del intérprete: orden y tiempos de los comandos.
- Prueba: una escena vista se puede saltar y deja el mismo estado final que verla.
- Escena de ejemplo; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
