# 039 — Guardado v2, altares y muerte híbrida

## Objetivo
`docs/definiciones/rpg-cenital.md`. H3, HU-10, D7 (cambio que rompe compatibilidad, VoBo de la regla 9 dado el 2026-11-30). 3 ranuras, altares, respaldo del v1, muerte que conserva nivel y equipo y pierde dones, Códices y 50% del cacao (P1).

## Criterios de aceptación (TDD)
- Prueba: guardar y cargar una ranura conserva todo (ida y vuelta).
- Prueba: un guardado v1 se respalda como `*.v1.bak` sin borrarse y se empieza una aventura nueva.
- Prueba: la muerte conserva nivel, xp, equipo e inventario y aplica las pérdidas acordadas.
- Escritura atómica y respaldo de archivos dañados se conservan.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/save.rs`:**
  - 3 ranuras más `opciones.json`, con escritura atómica y respaldo de archivos dañados o de otra versión, igual que antes.
  - Campos con valor por defecto, para que agregar campos no rompa.
  - `backup_v1` copia el `save.json` del plataformas a `save.v1.bak` una sola vez y sin borrar el original. No se migra: es el cambio que rompe compatibilidad, con VoBo de la regla 9.
- **Partida:** zona, altar, nivel, experiencia, vida, tonalli, cacao, bolsa, equipo, banderas, diálogos y avisos vistos, tiempo, muertes, bajas, esquivas perfectas y mazmorras. Va y vuelve con `World::to_partida` y `World::from_partida`.
- **Altares (`X`):** hay en Tamoanchan, la sala de prueba, la arena y la sala de los cinco. Se ora con E: guarda, cura, llena el tonalli y marca el punto de reaparición. El altar activo se ve encendido y alumbra.
- **Muerte híbrida:**
  - Se muestra "Caíste" y luego se reaparece junto al último altar.
  - Se conservan nivel, experiencia, equipo e inventario.
  - Se pierden los dones y la mitad del cacao sin gastar (P1). Los **Códices** todavía no existen en el modo cenital; su pérdida se conecta en el 042.
  - Tras caer, la partida se guarda.
- **Cacao:** cada derrota da la mitad de su experiencia en cacao.
- **Pantalla de ranuras:** muestra zona, nivel y tiempo jugado, y avisa si se respaldó el progreso anterior.
- **Diálogos:** ya no se lee el guardado v1 para ellos; el progreso sale de la partida.
- **Pruebas:**
  - En `save`:
    - `saving_and_loading_a_slot_keeps_everything`;
    - `a_v1_save_is_backed_up_without_deleting_it_and_the_adventure_starts_new`;
    - `damaged_or_foreign_slots_are_backed_up_and_left_empty`;
    - `options_round_trip`;
    - `dying_halves_unspent_cacao`.
  - En `world`:
    - `dying_keeps_level_equipment_and_bag_but_loses_boons_and_half_the_cacao`;
    - `a_saved_game_comes_back_the_same`.
- **Depuración:** `QZ_SAVE_DIR`, `QZ_RANURA`, `QZ_TITULO` y `QZ_VIDA`.
- **Docs:** `docs/BASE_DE_DATOS.md` describe el JSON v2.
- **Capturas:** `docs/capturas/039-ranuras.png`, `039-altar.png` y `039-caiste.png`.
- 210 pruebas en verde; clippy limpio.
