# 037 — Inventario y equipo en 5 ranuras

## Objetivo
`docs/definiciones/rpg-cenital.md`. H3, HU-3. Equipo persistente con comparación de atributos; consumibles.

## Criterios de aceptación (TDD)
- Prueba: equipar cambia los atributos y la comparación muestra la diferencia correcta.
- Prueba: los consumibles se gastan y aplican su efecto.
- Prueba: el inventario respeta su capacidad.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Entrega:** junto con el 038 en el mismo PR. La lógica del inventario solo se alcanza desde los menús, y separarlos dejaba código sin usar que clippy estricto rechaza.
- **Catálogo en datos (`assets/datos/objetos.ron`):** 17 piezas de equipo y 4 consumibles (tamal, atole, cacao espumoso, copal).
  - **Equipo:** 4 armas, 4 tocados, 4 capas, 3 pectorales y 2 pares de cactli, con bonos de atributos, precio y descripción.
  - **Consumibles:** efecto de cura, tonalli o ambos.
- **`src/rpg/inventory.rs`:**
  - 5 ranuras; las tres visibles nunca quedan vacías.
  - Bolsa de 24 lugares; los consumibles se apilan hasta 9.
  - `compare`, `equip` (la pieza anterior vuelve a la bolsa), `unequip`, `consume`.
  - `look()` da el aspecto del héroe, y el bucle rearma su sprite al cambiar de atavío.
- **Héroe:** sus atributos suman el equipo (`inv.bonus()`). R usa la primera curación y el HUD muestra cuál y cuántas quedan. Equipo inicial: macuahuitl, penacho, capa de plumas y 3 tamales.
- **Pruebas:**
  - `the_catalogue_loads_and_every_slot_has_items`: ids únicos y glifos de los textos.
  - `equipping_changes_the_bonus_and_compare_shows_the_difference`.
  - `consumables_are_spent_and_apply_their_effect`.
  - `the_bag_respects_its_capacity_and_stacks`.
  - `equipment_feeds_the_attributes_and_consumables_heal`.
- **Hallazgo (regla 10):** la prueba "el piloto limpia la sala de los cinco" pasaba por suerte. El piloto caminaba en línea recta y, con más fuerza, terminó del otro lado de un abismo, cayendo y reapareciendo en el mismo lugar. Ahora el piloto rodea obstáculos con A*. La prueba de vida alta usa un bono, para que subir de nivel no la reinicie.
- `precio` se usará en el tianguis (055).
- 203 pruebas en verde; clippy limpio.
