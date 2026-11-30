# 016 — Fuente pixel condensada OFL

## Objetivo
HU-2 de `docs/definiciones/rediseno-visual.md` (D2): reemplazar la fuente 3×5 por una fuente pixel condensada con licencia OFL (Jersey 10 o Pixelify Sans, elegida con una captura comparativa), incrustada en el binario y con la misma API de `font.rs`.

## Criterios de aceptación (TDD)
- Fuente incrustada con `include_bytes!`, filtro Nearest y tamaños enteros; licencia OFL en el repo.
- Prueba: todos los caracteres usados por los textos del juego (á é í ó ú ü ñ ¿ ¡ y los de los nombres náhuatl) tienen glifo.
- Prueba: `wrap` mide en píxeles y las descripciones de bendiciones y Códices caben en su tarjeta.
- Capturas de todas las pantallas con texto.

## Hecho
- **Elección:** Jersey 10. En la captura comparativa con Pixelify Sans (8–16 px), Jersey es condensada, la más parecida al moodboard y cubre todos los acentos; Pixelify sale más ancha.
- **Incrustación:**
  - `assets/fonts/Jersey10-Regular.ttf` se incrusta con `include_bytes!`, con su licencia en `assets/fonts/OFL-Jersey10.txt`.
  - Nueva dependencia directa `fontdue = "0.9"`; ya venía dentro de macroquad.
- **Rasterizado propio en `font.rs`** (la API pública no cambió):
  - Los glifos se rasterizan con `fontdue` a su tamaño de rejilla, se binarizan y se dibujan como tramos de 1 píxel real del render target.
  - Así queda nítida aun con la escala fraccionaria de la ventana de 1280×720. Las mayúsculas siguen midiendo 5 unidades.
  - El tamaño de rejilla se midió: 1400 unidades por em con píxeles de 75 unidades, o sea 18.67 px. El primer intento a 10 px salía con medios tonos.
- **Cambio visible:** el texto ahora respeta mayúsculas y minúsculas; la fuente anterior lo pasaba todo a mayúsculas.
- **Pruebas nuevas:**
  - `every_character_the_game_writes_has_a_glyph` recorre todas las cadenas del código. Sustitutos: × → x, guiones largos → -, comillas tipográficas → ".
  - `the_font_is_crisp_at_its_design_size`: menos de 2% de píxeles a medio tono, y la H mide exactamente la altura de mayúsculas.
  - `wrap_measures_real_width`.
- **Prueba existente cambiada a propósito:** `wrap_respects_width` comprobaba "≤ 20 letras" y "ABC mide 11", es decir, el ancho fijo de la fuente vieja. Ahora comprueba el ancho real (≤ 20 × `ADVANCE`), que es el criterio nuevo de este ticket.
- **Resumen:** el panel se centró con `VW` (seguía en coordenadas de 320) y la burla de Mictlantecuhtli ya no pisa el marco.
- 116 pruebas en verde; clippy limpio. Capturas de las 23 escenas revisadas.
- **Fuera de alcance (ticket 025):** en las pantallas de bendición, el letrero del nivel del HUD asoma detrás del subtítulo; ya pasaba antes.
