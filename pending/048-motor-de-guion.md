# 048 — Motor de guion: diálogos con ramas, banderas y validador

## Objetivo
`docs/definiciones/rpg-cenital.md`. H6, HU-6/HU-7, D6. Archivos `assets/historia/*.ron`, condiciones y efectos, banderas persistentes.

## Criterios de aceptación (TDD)
- Prueba validadora: todo nodo alcanzable, toda referencia existe, todos los glifos en la fuente.
- Prueba: elegir una opción pone su bandera y la condición posterior la lee.
- Los diálogos actuales de Tamoanchan migrados al formato.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
