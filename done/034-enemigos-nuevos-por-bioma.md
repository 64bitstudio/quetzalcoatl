# 034 — Enemigos nuevos por bioma

## Objetivo
`docs/definiciones/rpg-cenital.md`. H2, D4. 4–6 tipos nuevos repartidos entre los biomas del Mictlán.

## Criterios de aceptación (TDD)
- Cada tipo nuevo con patrón telegrafiado y prueba de su lógica.
- Tabla de qué enemigos aparecen en cada nivel, con prueba de que cada nivel tiene al menos 3 tipos.
- Capturas.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **5 tipos nuevos** (`src/rpg/foe.rs`), cada uno con su golpe telegrafiado:
  - **Perro del Apanohuaya:** rápido; marca un círculo y salta a ese punto.
  - **Itztli:** rueda de navajas de obsidiana del cerro de navajas; marca una línea y rueda por ella; defensa 2.
  - **Remolino de Itzehecayan:** espíritu de viento volador; marca una banda ancha, sopla y te empuja.
  - **Jaguar de Teyollocualoyan:** marca una línea larga y se abalanza; pega 3.
  - **Ahuízotl de las aguas negras:** nada bajo tierra sin que se le pueda golpear (solo se ven ondas); marca un círculo donde estás, sale a morder y queda expuesto mientras se recupera.
- **Tabla de enemigos por nivel** (`foe::level_enemies`), del 1 al 9 según su bioma:
  - Apanohuaya: esqueleto, perro, murciélago.
  - Tepeme Monamictlan: esqueleto, escudo, perro.
  - Iztépetl: Itztli, esqueleto, arquero.
  - Itzehecayan: remolino, murciélago, Itztli.
  - Pancuetlacalaya: escudo, arquero, esqueleto.
  - Temiminaloyan: arquero, escudo, remolino.
  - Teyollocualoyan: jaguar, esqueleto, Tzitzimitl.
  - Apanohualoyan: Ahuízotl, murciélago, Tzitzimitl.
  - Chiconahualoyan: Tzitzimitl, jaguar, escudo, Itztli.
  - La hoja de enemigos muestra en qué niveles sale cada uno.
- **Arte (`src/rpg/foe_art.rs`):** bestias de cuatro patas en 3 vistas con pose agazapada, estirada y fauces abiertas, rueda de navajas giratoria y remolino con la máscara de pico de Ehécatl.
- **Pruebas nuevas o ampliadas:**
  - `every_enemy_marks_its_zone_before_it_strikes`: ahora cubre los 10 tipos, y la zona marcada siempre cubre al héroe al empezar el golpe.
  - `every_level_has_at_least_three_enemy_kinds_and_all_new_kinds_appear`.
  - `the_ahuizotl_cannot_be_hit_underground_and_is_exposed_after_biting`.
  - `the_whirlwind_pushes_and_the_jaguar_pounces_along_its_line`.
  - `every_enemy_has_non_empty_frames_in_every_view`, que además revisa que caminar se anime.
- **Hallazgo:** la prueba de glifos atrapó una flecha `→` en un mensaje de prueba, que la fuente no tiene; se cambió por texto.
- **Capturas:** `docs/capturas/034-hoja-bestias.png` y `034-sala-de-las-bestias.png` (4 zonas marcadas a la vez y las ondas del Ahuízotl).
- 186 pruebas en verde; clippy limpio.
