# 033 — Enemigos cenitales: IA con ruta y telegrafía en el suelo

## Objetivo
`docs/definiciones/rpg-cenital.md`. H2, HU-2, D4. Reconvertir esqueleto, escudo, arquero, murciélago y Tzitzimitl con máquina de estados, A* y zona de daño anticipada.

## Criterios de aceptación (TDD)
- Prueba: A* encuentra ruta cuando existe y devuelve ninguna cuando no.
- Prueba: cada enemigo entra en preparación antes de dañar y marca su zona en el suelo.
- Sprites de los 5 tipos en 4 direcciones; capturas.
- Piloto automático: una sala con los 5 tipos se puede limpiar.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
