# 031 — Tamoanchan cenital

## Objetivo
`docs/definiciones/rpg-cenital.md`. H1, HU-9. La aldea como zona a mano con los habitantes y diálogos actuales portados; portal al Mictlán.

## Criterios de aceptación (TDD)
- Mapa de Tamoanchan cargado y recorrible; prueba de que todo punto caminable es alcanzable desde la entrada.
- Los NPCs actuales aparecen y sus diálogos existentes se abren al hablar.
- Captura de la aldea.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Mapa `assets/mapas/tamoanchan.txt` (40×28):** templo escalonado con el portal al Mictlán, plaza de losas con 4 estelas, 4 casas, fuente, vasijas y selva en los bordes. Es la zona inicial del modo cenital.
  - El portal (`A`) lleva por ahora a la sala de prueba. La salida sur (`B`) lleva al patio.
- **Celdas nuevas en el formato de zona:** `K` casa, `Y` templo, `T` árbol y habitantes `c` Cihuacóatl, `x` Xólotl, `e` Eco de Ehécatl y `m` los primeros humanos.
- **Terreno (`ground.rs`):**
  - casas con techo de paja y pared de estuco;
  - templo de estuco rojo con gradas concéntricas vistas desde arriba y greca escalonada en el frente;
  - la fachada con una salida enfrente se dibuja como portal.
- **Arte nuevo:**
  - `rpg/props.rs`: árbol en 3 variantes, estela con glifo y vasija; reemplazan a los rectángulos provisionales.
  - `rpg/npc_art.rs`: Cihuacóatl con huipil y enagua de escamas, mandíbula descarnada y tocado de águila; un campesino con tilma y coa; el eco de Ehécatl translúcido y flotando; Xólotl, que mira hacia el héroe.
- **Habitantes:**
  - Se habla con E, Z, J o Enter. Se abre el diálogo existente de `dialogue::pick`, con las mismas reglas del refugio anterior.
  - El héroe no se mueve mientras habla y el diálogo cuenta como visto al cerrarse.
  - Un "!" marca a quien tiene algo nuevo que decir.
  - Los primeros humanos aparecen solo si la aldea ya los tiene, como antes.
  - El progreso se lee del guardado anterior, solo lectura, hasta el 039.
- **Pruebas nuevas:**
  - `tamoanchan_is_fully_walkable_from_the_start`: todo suelo se alcanza desde la entrada. Atrapó un rincón encerrado por árboles en el mapa, ya corregido.
  - `talking_to_a_resident_opens_their_dialog_and_marks_it_seen`.
  - `the_first_humans_appear_only_once_the_village_has_them`.
  - `every_resident_has_two_distinct_non_empty_frames`.
  - `props_are_solid_shapes_anchored_at_their_base`.
- **Depuración:** `QZ_HABLAR=<cuadro>` y `QZ_MIRA=<dirección>`.
- **Ajuste en la revisión de capturas:** la tapa del templo se veía como una losa plana. Ahora tiene gradas con peralte.
- **Capturas:** `docs/capturas/031-plaza-y-templo.png`, `031-dialogo.png` y `031-casas-y-selva.png`.
- **Piloto de arte R1 (héroe del 030 + Tamoanchan):** queda listo para la revisión del PO.
- 163 pruebas en verde; clippy limpio.
