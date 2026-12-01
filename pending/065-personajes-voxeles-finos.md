# 065 — Personajes de vóxeles finos con animación

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D7. Modelos de personajes por piezas en vóxeles finos (4 por vóxel del mundo), horneados a sprites en 8 direcciones con animación (quieto, caminar, atacar, capturar, caer). Incluye las correcciones del piloto anotadas en `docs/PENDIENTES.md` (gorro y cara del héroe, águila contra jaguar, lanzas, tamaño).

## Criterios de aceptación (TDD)
- Héroe, compañeros, macehuales, mujeres, sacerdotes y guerreros jaguar y águila se construyen por piezas en datos o código, con prueba de que cada modelo cabe en su caja y tiene cara visible.
- Cada personaje tiene 8 direcciones y sus animaciones; una hoja (`QZ_HOJA=iso`) las muestra para revisión del PO.
- Los pendientes del piloto quedan resueltos o con decisión explícita del PO.
- Pruebas y clippy en verde.
