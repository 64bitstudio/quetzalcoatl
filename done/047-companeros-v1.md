# 047 — Compañeros: Cihuacóatl, guerrero águila y Mictecacíhuatl

## Objetivo
`docs/definiciones/rpg-cenital.md`. H5, HU-5, P3. Sprites, retratos, 2–3 habilidades y progresión de cada uno.

## Criterios de aceptación (TDD)
- Prueba: los compañeros inactivos suben de nivel a menor ritmo (definido en datos).
- Pruebas de cada habilidad.
- Capturas.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Datos (`assets/datos/companeros.ron`):**
  - vida y daño base con crecimiento por nivel, alcance, enfriamiento, velocidad, si ataca de lejos y habilidades;
  - `xp_inactivos = 0.4`: los compañeros en la aldea ganan el 40% de la experiencia;
  - `Ally::recompute` y `Ally::damage` sustituyen las fórmulas fijas del 045.
- **Habilidades:** las usa la IA (`Ally::use_skills`) y el mundo las aplica (`World::apply_ally_event`).

  | Compañero | Golpe básico | Habilidades |
  |---|---|---|
  | Xólotl | mordida | aullido: aturde a 2 o más enemigos cercanos |
  | Cihuacóatl | golpe de bastón | curación (35% al más herido, bajo 50% de vida); molienda de huesos (onda de daño con 2 o más cerca) |
  | Guerrero águila | dardo de átlatl, de lejos | lluvia de tres dardos en abanico; grito de guerra (+25% de daño al grupo por 5 s) |
  | Mictecacíhuatl | toque | maldición (el enemigo recibe +50% de daño por 5 s; anillo morado); abrazo de la muerte (con menos de 60% de vida, daña y se cura lo mismo) |

  El nombre de la habilidad sale sobre el compañero al usarla.
- **Arte (`src/rpg/ally_art.rs`):**
  - Cihuacóatl, el guerrero águila y Mictecacíhuatl tienen sprites en 4 direcciones: frente, espaldas y lado con espejo.
  - Cada dirección trae 2 cuadros de reposo, 4 de paso y el golpe.
  - Xólotl conserva su arte de lado del juego anterior, como en el 045.
- **Retratos de diálogo 64×64:** de los 3 compañeros nuevos, Xólotl, el eco de Ehécatl y los primeros humanos. Salen en la caja de diálogo.
- **Menú:** pestaña **Grupo** para llevar o dejar compañeros (a lo más 2), con nivel, vida, daño y habilidades.
- **Depuración:** `QZ_GRUPO`, `QZ_HOJA=companeros` y `QZ_MENU=grupo`.
- **Pruebas:**
  - Datos y progresión:
    - `every_companion_has_data_and_up_to_two_skills`;
    - `inactive_companions_level_up_slower`.
  - Habilidades:
    - `xolotl_howls_and_stuns_a_crowd`;
    - `cihuacoatl_heals_the_most_wounded_and_grinds_bones`;
    - `the_eagle_warrior_shoots_darts_rains_them_and_shouts`;
    - `mictecacihuatl_curses_and_drains_when_wounded`.
  - En el mundo y el menú:
    - `ally_abilities_take_effect_in_the_world`;
    - `toggling_members_keeps_at_most_two_active`.
  - Arte:
    - `every_companion_has_three_distinct_views_and_a_walk_cycle`;
    - `portraits_are_64_square_framed_and_show_a_face`.
  - Regresión: `standing_on_a_sealed_door_never_traps_the_hero`.
- **Decisión sobre la marcha (para el PO):** con la orden "seguir" (la de inicio), los compañeros no peleaban nunca, ni con un enemigo encima. Ahora siguen al líder y se defienden de lo que tengan a menos de 36 px. "Atacar" sigue siendo la orden para ir por los enemigos.
- **Hallazgo:** la puerta de una sala sellada contaba como punto seguro. El héroe que la pisaba volvía a ella en cada cuadro y quedaba atrapado (lo destapó el piloto contra Mictlantecuhtli). Se corrigió de dos formas: las salidas ya no son punto seguro, y la puerta sellada empuja una casilla hacia dentro.
- **Pendiente:** el reclutamiento de Cihuacóatl, el guerrero águila y Mictecacíhuatl en la historia es de los actos (051–053). Mientras, se prueban con `QZ_GRUPO`.
- **Capturas:** `docs/capturas/047-hoja-companeros.png`, `047-grupo-en-combate.png`, `047-retrato-dialogo.png` y `047-menu-grupo.png`.
- 268 pruebas en verde; clippy limpio.
