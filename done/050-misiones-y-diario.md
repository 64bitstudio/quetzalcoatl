# 050 — Misiones y diario

## Objetivo
`docs/definiciones/rpg-cenital.md`. H6, HU-8. Misiones como máquinas de estados en datos, ramas, recompensas y diario.

## Criterios de aceptación (TDD)
- Prueba: una misión ramificada cierra la rama no elegida.
- Prueba validadora de misiones (pasos y recompensas existen).
- Diario con objetivo actual; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Motor (`src/rpg/quests.rs`):** misiones en `assets/historia/misiones.ron`, con pasos, salidas condicionadas, ramas, efectos y recompensa.
  - `quests::advance` es pura: en cada cuadro toma la primera salida que se cumple.
  - Al tomar una rama, las otras salidas del paso se cierran.
  - Se notifica "Nueva misión", "Misión: <objetivo>" y "Misión cumplida".
- **Guion ampliado:**
  - condiciones `Superado`, `EnZona`, `Tiene`, `Mision`, `MisionHecha`, `SinMision` y `Cacao`;
  - efectos `Mision`, `Xp` y `Quita`.
- **Validador:** el del guion cuenta como escritas las banderas que ponen escenas y misiones.
- **Diario:** pestaña del menú con las abiertas (objetivo actual, quién y dónde) y las cumplidas (rama elegida).
- **Guardado:** `Partida::misiones`.
- **Misión de ejemplo (borrador):** "La ofrenda del metate".
  - La abre Cihuacóatl (`c09`). Se vence al guardián de Apanohuaya y se vuelve.
  - En `c10` se ofrece un tamal (rama "maíz", da atole) o 20 de cacao (rama "cacao", da 15 de cacao de vuelta). Ambas dan 40 de experiencia.
- **Pruebas:**
  - `every_quest_is_valid` (validador de misiones);
  - `the_branched_quest_closes_the_branch_not_taken`;
  - `the_journal_shows_the_current_objective_and_where_it_was_given`;
  - `a_quest_opens_from_a_dialog_advances_by_itself_and_resolves_by_the_chosen_branch` (de punta a punta, con el guardado).
- **Captura:** `docs/capturas/050-diario.png`.
- 284 pruebas en verde; clippy limpio.
