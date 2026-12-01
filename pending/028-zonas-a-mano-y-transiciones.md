# 028 — Zonas a mano: formato de mapa, cargador y transiciones

## Objetivo
`docs/definiciones/rpg-cenital.md`. H1, D3. Formato de texto en `assets/mapas/` (cuadrícula + cabecera de entidades), cargado con `include_str!`; transiciones entre zonas y disparadores.

## Criterios de aceptación (TDD)
- Prueba: todo mapa incluido carga sin error y sus caracteres son conocidos.
- Prueba: cada salida de zona apunta a una zona y entrada existentes (grafo consistente).
- Prueba: los disparadores se activan una vez al entrar a su área.
- Transición con fundido entre dos zonas de prueba; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
