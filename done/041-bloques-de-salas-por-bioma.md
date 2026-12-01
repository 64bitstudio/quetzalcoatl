# 041 — Bloques de salas por bioma

## Objetivo
`docs/definiciones/rpg-cenital.md`. H4, HU-4. Salas diseñadas para los 9 biomas; cofres, salas de reto y de don.

## Criterios de aceptación (TDD)
- Prueba: cada bloque es recorrible entre todas sus puertas.
- Al menos 6 bloques por bioma.
- Capturas de una mazmorra por bioma.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/blocks.rs`:** 13 plantillas de sala (24×15) diseñadas a mano: patio, cruz, pilares, foso, pasillos, diagonal, islas, anillo, zigzag, estanques, campo, jardín y abierta.
  - **Comodines:** `L` líquido, `H` peligro y `O` obstáculo, que cada bioma pinta a su modo.
  - **Por nivel:** 6 bloques propios. El nivel 1 tiene sangre, losas que se hunden y vasijas; el 3, pinchos de obsidiana; el 7, selva roja con fumarolas y árboles; el 8, aguas oscuras; el 6 suma lanzadardos en los muros; etc.
- **Uso:** las salas de reto eligen bloques con peligros. La entrada, el don y el guardián usan salas abiertas sin trampas.
- **Paletas:** cada uno de los 9 niveles tiene la suya en el terreno 3/4 (`ground::look("mictlanN")`), tomada de los biomas del rediseño. El nivel 8 casi no tiene luz y el aura del héroe crece (radio 96).
- **Pruebas:**
  - `every_block_of_every_biome_connects_all_its_doors`: con las cuatro puertas abiertas.
  - `every_biome_has_six_distinct_blocks`.
  - `challenge_rooms_have_hazards_and_entrances_do_not`.
  - `every_room_of_many_dungeons_builds_and_its_doors_connect` (del 040) ahora recorre los bloques reales.
- **Hallazgo:** los niveles 1 y 8 no tenían ningún bloque con peligros para sus salas de reto. La prueba lo atrapó y se cambió uno de sus bloques.
- **Nota:** "6 bloques por bioma" son combinaciones de plantilla y bioma, no 54 dibujos distintos. Cada bioma cambia el líquido, el peligro, la decoración y la paleta de sus 6 plantillas.
- **Capturas:** `docs/capturas/041-nueve-biomas.png` (una sala de reto de cada nivel) y `041-aguas-oscuras.png`.
- 223 pruebas en verde; clippy limpio.
