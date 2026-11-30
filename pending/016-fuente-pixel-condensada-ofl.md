# 016 — Fuente pixel condensada OFL

## Objetivo
HU-2 de `docs/definiciones/rediseno-visual.md` (D2): reemplazar la fuente 3×5 por una fuente pixel condensada con licencia OFL (Jersey 10 o Pixelify Sans, elegida con una captura comparativa), incrustada en el binario y con la misma API de `font.rs`.

## Criterios de aceptación (TDD)
- Fuente incrustada con `include_bytes!`, filtro Nearest y tamaños enteros; licencia OFL en el repo.
- Prueba: todos los caracteres usados por los textos del juego (á é í ó ú ü ñ ¿ ¡ y los de los nombres náhuatl) tienen glifo.
- Prueba: `wrap` mide en píxeles y las descripciones de bendiciones y Códices caben en su tarjeta.
- Capturas de todas las pantallas con texto.
