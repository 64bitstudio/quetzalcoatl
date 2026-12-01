# 038 — Menús RPG

## Objetivo
`docs/definiciones/rpg-cenital.md`. H3. Inventario, equipo, estado y opciones con la fuente y los marcos del rediseño.

## Criterios de aceptación (TDD)
- Navegación por teclado probada en lógica pura (cursor, pestañas).
- Prueba de contraste de los textos del menú.
- Capturas de cada menú.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Entrega:** junto con el 037 en el mismo PR (ver la nota ahí).
- **`src/rpg/menu.rs`:**
  - Pestañas **Equipo, Bolsa, Estado y Opciones**, con el marco ornamental y la fuente del rediseño.
  - Se abre con Esc, I o Tab, y el mundo se detiene mientras está abierto.
  - **Equipo:** al elegir pieza se ve la comparación en verde y rojo; en pectoral y sandalias se puede quitar.
  - **Bolsa:** usar o equipar, con descripción y lugares ocupados.
  - **Estado:** nivel, experiencia, vida, tonalli y tabla de atributos por origen (nivel, equipo, dones), más las esquivas perfectas.
  - **Opciones:** pantalla completa, volver y salir. Salir del modo cenital ahora pasa por este menú: Esc ya no cierra el juego.
- **Navegación pura** (`Menu::navigate` → `MenuAction`) con pruebas:
  - `tabs_wrap_and_the_cursor_stays_in_its_list`;
  - `choosing_a_piece_for_a_slot_equips_it_and_the_bag_uses_consumables`.
- **Contraste:** `menu_text_reads_well_on_its_panel`; todos los colores de texto quedan ≥ 4.5 sobre el panel y sobre la selección.
- **Depuración:** `QZ_MENU=equipo|elegir|bolsa|estado|opciones` y `QZ_BOLSA=id,...`.
- **Ajuste en la revisión de capturas:** los encabezados de la tabla de Estado no alineaban con los números, y la ayuda tocaba el borde.
- **Capturas:** `docs/capturas/038-menu-equipo.png`, `-elegir`, `-bolsa`, `-estado` y `-opciones`.
- 203 pruebas en verde; clippy limpio.
