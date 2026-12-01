# 048 — Motor de guion: diálogos con ramas, banderas y validador

## Objetivo
`docs/definiciones/rpg-cenital.md`. H6, HU-6/HU-7, D6. Archivos `assets/historia/*.ron`, condiciones y efectos, banderas persistentes.

## Criterios de aceptación (TDD)
- Prueba validadora: todo nodo alcanzable, toda referencia existe, todos los glifos en la fuente.
- Prueba: elegir una opción pone su bandera y la condición posterior la lee.
- Los diálogos actuales de Tamoanchan migrados al formato.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Motor (`src/rpg/script.rs`):** diálogos en datos (`assets/historia/actores.ron`, `assets/historia/tamoanchan.ron`).
  - **Estructura:** nodos, opciones con condiciones, efectos (poner o sumar bandera, dar objeto, cacao, reclutar) y saltos entre nodos.
  - **Condiciones:** banderas, diálogos vistos, visitas, muertes, profundidad, victorias y compañero activo.
  - **"Recordará":** una opción con `recuerda` muestra "<actor> recordará esto.".
- **En el juego:**
  - la caja de diálogo muestra las opciones; arriba/abajo elige y E confirma;
  - la caja crece si hace falta;
  - las banderas se guardan con la partida;
  - `codices_hallados` la escribe el juego al encontrar un Códice;
  - `QZ_VISTOS` sirve para las capturas.
- **Migración:** los 19 diálogos de Tamoanchan pasaron al formato con sus mismas condiciones:
  - `Habitants` → bandera `habitantes`;
  - `Codices` → bandera `codices_hallados`;
  - `Runs` → `Visitas`.

  El RPG ya no usa `src/dialogue.rs`; queda solo para el plataformas.
- **Contenido nuevo (borrador para el PO):**
  - `c08`: la primera decisión. Pedir los huesos con respeto o arrebatarlos pone la bandera `trato_mictlan`.
  - `x06` y `x07`: Xólotl comenta cada rama.
  - `x01`: se ajustó a los controles del RPG.
- **Pruebas:**
  - `the_whole_script_is_valid` (validador de referencias, alcanzabilidad, banderas y glifos);
  - `choosing_an_option_sets_its_flag_and_a_later_condition_reads_it`;
  - `the_first_unseen_dialog_opens_and_then_the_last_repeats`;
  - `the_tamoanchan_dialogs_were_migrated`;
  - `a_dialog_choice_sets_its_flag_and_is_remembered` (de punta a punta en el mundo, incluido el guardado);
  - `script_effects_give_items_cacao_and_companions`.
- **Hallazgo (en `docs/PENDIENTES.md`):** nadie escribe `habitantes` en el RPG todavía. Los primeros humanos y cuatro diálogos esperan a los actos.
- **Captura:** `docs/capturas/048-dialogo-con-opciones.png`.
- 274 pruebas en verde; clippy limpio.
