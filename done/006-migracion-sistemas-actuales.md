# 006 — Migración de sistemas actuales (decisión P1)

## Objetivo
Aplicar la decisión P1 del PO en docs/definiciones/roguelite-mictlan.md: armas → Armas sagradas elegidas en Tamoanchan; cabeza/capa → atavíos cosméticos y penacho que cambia de color con el dios dominante; retirar árbol de habilidades y XP; reaprovechar el nivel lineal. Requiere resolver antes P9 (forma del tutorial).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- El árbol de habilidades y la XP ya no existen en código ni UI; las pruebas relacionadas se reescriben o retiran de forma explícita (no se deshabilitan en silencio).
- Las 4 armas se eligen antes de la partida y conservan su comportamiento actual.
- Cabeza y capa son solo cosméticas (test: no cambian `Stats`).
- P9 resuelta y aplicada (prólogo jugable o tutorial en Tamoanchan).

## Hecho
- **Árbol de habilidades y XP retirados** (decisión P1):
  - Se borró `src/skills.rs`; también se quitaron `xp`, `lvl`, `points`, `gain_xp`, `xp_needed`, el menú de árbol, la barra de nivel y el banner de puntos.
  - Las habilidades que conceden bendiciones quedaron como `boons::Ability` (Ráfaga, Torbellino, Serpiente de fuego, Combustión, Fuego Nuevo, Sangre preciosa, Renacer), consultadas con `Game::power`. Doble salto, Pies ligeros, Filo ardiente, Piel de jade y Escudo entran directo por `stat_mods`.
- **Armas sagradas:** las 4 armas se eligen en Tamoanchan (`update_outfit` / `draw_outfit`) y se guardan en `save.equipo`. `compute_stats(eq, mods)` solo mira el arma y las bendiciones; cada arma conserva su comportamiento (prueba `sacred_weapons_keep_their_behavior`).
- **Atavíos cosméticos:** cabeza y capa ya no cambian estadísticas (prueba `head_and_cape_are_cosmetic`, que recorre las 16 combinaciones). Se retiraron los bonos de set y, con ellos, el planeo, el bloqueo y la regeneración, que dependían de atavíos. El penacho toma el color del dios dominante durante la partida (`player_canvas(.., plume_god)`); la caché de sprites ahora indexa también por dios.
- **Economía:**
  - Cada baja da huesos (`xp × multiplicador de combo / 3`, mínimo 1). El HUD muestra "HUESOS n" y el contador de combo, "HUESOS xN".
  - La recompensa y el objeto Pluma ahora **mejoran la rareza** de una bendición (`Build::upgrade_random`, con prueba); si no hay bendiciones, da 10 huesos.
  - Se retiró la recompensa Equipo, junto con los cofres y su sprite, y el inventario de piezas (`Inventory`).
- **Prólogo (decisión P9):**
  - `level::build_prologue()` recorta el nivel lineal a selva + templo (124 columnas), con 7 letreros de tutorial (`SpawnKind::Sign`, `draw_signs`), una sola emboscada, sin jefe y con una puerta a Tamoanchan (`Exit::Refugio`).
  - Nuevos eventos `Prologo` y `FinPrologo` en `flow.rs`. Se juega la primera vez que se pulsa Enter en el título, se salta con P y se marca en `save.desbloqueos: "prologo"`; morir en el prólogo también lo marca.
- **Pruebas:** `cargo test` 69/69 y `clippy` estricto limpio.
  - **Retiradas explícitamente**, porque probaban sistemas eliminados por P1: `all_nine_set_pieces_are_in_chests_once`, `inventory_cycle_skips_missing_items`, `skill_tree_requires_previous_node`, `xp_curve_grows`, `jade_full_set_gives_shield_regen_and_hp`, `wind_set_and_double_jump_stack`, `fire_build_damage`.
  - **Nuevas o reescritas:** `base_stats`, `head_and_cape_are_cosmetic`, `sacred_weapons_keep_their_behavior`, `blessings_change_real_stats` (con Doble salto), `prologue_is_short_traversable_and_ends_at_a_door`, `prologue_goes_from_title_to_refuge`, `feather_upgrades_a_blessing_rarity` y el campo `equipo` en la ida y vuelta del guardado.
- **Recorrido completo con piloto desde el título** (guardado nuevo): jugó el prólogo, cruzó la puerta, quedó `desbloqueos: ["prologo"]` y bajó al nivel 3 con 157 huesos, sin panics.
- **Revisión visual:** prólogo con letrero, Tamoanchan con selector y penacho azul de Tláloc en combate. Se corrigió un texto que se encimaba en Tamoanchan.
- **Pendiente registrado:** las armas y los atavíos están todos disponibles; el 007 los vuelve desbloqueos de la aldea.
- **Docs:** `ARQUITECTURA.md` (flujo con prólogo, sección de migración), `COMPONENTES.md`, `BASE_DE_DATOS.md` (`equipo`, `prologo`), `README.md` (cómo se juega, controles) y `docs/README.md`.
