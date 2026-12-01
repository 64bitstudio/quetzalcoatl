# 028 — Zonas a mano: formato de mapa, cargador y transiciones

## Objetivo
`docs/definiciones/rpg-cenital.md`. H1, D3. Formato de texto en `assets/mapas/` (cuadrícula + cabecera de entidades), cargado con `include_str!`; transiciones entre zonas y disparadores.

## Criterios de aceptación (TDD)
- Prueba: todo mapa incluido carga sin error y sus caracteres son conocidos.
- Prueba: cada salida de zona apunta a una zona y entrada existentes (grafo consistente).
- Prueba: los disparadores se activan una vez al entrar a su área.
- Transición con fundido entre dos zonas de prueba; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/zone.rs`:**
  - **Formato de texto:** cabecera `nombre:` / `salida A: zona/B` / `aviso 1: texto`, luego `---` y la cuadrícula. Leyenda: `#` `.` `~` `o` `J` `P` `@`, `A`–`H` (salidas) y `1`–`9` (disparadores). Se permiten comentarios `//` en la cabecera y archivos sin cabecera.
  - **Carga:** con `include_str!` desde `assets/mapas/`. Hay 2 zonas: `prueba` (la sala del 027, ahora en archivo, con salida y disparador) y `patio`.
  - **Llegada:** en el tile de en medio de la letra, corrido al suelo vecino. Las salidas se arman solo después de pisar suelo normal, así que el héroe no rebota entre zonas.
  - **`Fade`:** 0.25 s de salida y 0.25 s de entrada. Cambia de zona con la pantalla negra.
- **Pruebas nuevas:**
  - En `zone`:
    - `every_included_map_loads`;
    - `unknown_characters_and_keys_are_rejected` (carácter, clave, falta de `---`, salida sin tiles, disparador sin aviso);
    - `the_zone_graph_is_consistent` (cada salida llega a una zona existente y a suelo);
    - `the_fade_switches_zone_exactly_once_at_full_black`.
  - En `world`:
    - `walking_through_an_exit_fades_into_the_other_zone_and_back` (quedarse quieto al llegar no lo regresa);
    - `a_trigger_fires_once_when_entering_its_area`.
- **`QZ_ZONA=<zona>[:x,y]`** para empezar en una zona o tile.
- **Arreglo de dibujo:** la zona chica ya no pinta "muro" fuera de sus bordes.
- **Capturas:** `docs/capturas/028-aviso.png`, `028-fundido.png` y `028-patio.png`.
- 151 pruebas en verde; clippy limpio.
