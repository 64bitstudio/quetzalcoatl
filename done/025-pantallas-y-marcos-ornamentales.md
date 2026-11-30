# 025 — Pantallas y marcos ornamentales

## Objetivo
HU-7 de `docs/definiciones/rediseno-visual.md`: título con marco de greca xicalcoliuhqui, cráneos y fondo animado; tarjetas de puertas y bendiciones con marco del color del dios; resumen y HUD legibles sobre cualquier bioma.

## Criterios de aceptación (TDD)
- Capturas de título, puertas, bendiciones, resumen y HUD en los 9 biomas.
- Prueba de contraste mínimo entre el texto del HUD y su placa.
- Pruebas existentes en verde.

## Hecho
- **Marco ornamental** `codice::ornate_frame`: el marco de códice más una greca escalonada continua (`greca_band`, xicalcoliuhqui) y cráneos (`skull`) en las esquinas, como el marco del moodboard. Se aplica a:
  - las tarjetas de bendición, pacto y puerta, con el color de cada dios; la elegida late en blanco;
  - el cuadro de historia del título;
  - el resumen;
  - el menú de build, sin la greca de arriba para no chocar con su título;
  - el panel de Tamoanchan.
- **Pantalla de título:** marco de pantalla completa con banda roja, filete ocre, greca turquesa y cráneos en las esquinas. El fondo animado es el atardecer del 021, con nubes y humo del volcán. Los controles subieron para dejar sitio a la greca.
- **HUD legible sobre cualquier bioma:**
  - `HUD_PLATE` casi opaca detrás de vida, tonalli, huesos y frenesí, y también del letrero "Nivel – Sala".
  - El rojo del frenesí pasó de `d8343a` a `ff6a5a`: con el rojo anterior, la prueba de contraste daba 3.15 sobre fondo blanco.
  - Prueba nueva `hud_text_reads_over_the_brightest_and_darkest_biome`: contraste WCAG ≥ 4.5 de cada color de texto del HUD sobre la placa, encima de un fondo blanco, uno negro y dos naranjas.
- **Arreglos de pantallas que venían de tickets anteriores:**
  - Los avisos llevan placa propia y **se ocultan detrás de la elección de bendición o puerta**. Antes asomaban detrás del subtítulo; visto en el 016.
  - Las escenas de depuración que saltan de nivel ya no enciman el letrero del nivel 1 sobre el del nivel elegido; visto en el 015.
  - La barra del jefe se centró en la vista de 384; seguía en coordenadas de 320.
- **Capturas:** las 23 escenas, revisadas en dos hojas (pantallas y biomas con HUD); quedan en `docs/capturas/025-*.png`. `docs/COMPONENTES.md` documenta marcos y HUD.
- 134 pruebas en verde; clippy limpio.
