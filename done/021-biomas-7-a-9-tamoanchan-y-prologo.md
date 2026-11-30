# 021 — Biomas 7 a 9, Tamoanchan y prólogo

## Objetivo
HU-4 de `docs/definiciones/rediseno-visual.md`. Nivel 7: propuesta 1, lava y sangre. Nivel 8: propuesta 5, agua negra con refracción. Nivel 9: propuesta 4, tzompantli. Tamoanchan: propuesta 6, pirámide con portal. Prólogo: propuesta 6, atardecer con la pirámide (decisión P3).

## Criterios de aceptación (TDD)
- Captura de cada escena que corresponda a su fila de la tabla.
- La aldea de Tamoanchan sigue creciendo con los habitantes.
- Pruebas existentes en verde.

## Hecho
- **Nivel 7, Donde se comen los corazones (moodboard 1):**
  - Cueva de roca carmesí natural; antes era ladrillo.
  - **Cascadas de lava** entre jaguares de piedra. Se extrajo `lava_falls`, que comparten los niveles 2 y 7.
  - Los corazones en ofrenda emiten luz roja; brasas y ceniza roja.
  - El tzompantli del fondo pasó al nivel 9, donde lo pone el moodboard.
- **Nivel 8, Aguas oscuras (moodboard 5):**
  - Sigue la oscuridad casi total. Ahora los **hongos luminosos alumbran**: son lo único visible además del aura.
  - **Burbujas que brillan solas** (`draw_glow_fx`, que se dibuja después del mapa de luz).
- **Nivel 9, Sin salida para el humo (moodboard 4):**
  - Piedra gris verdosa y acento de **fuego fantasma**.
  - **Tzompantlis** a los lados del palacio de Mictlantecuhtli.
  - Los braseros iluminan en verde; humo que sube sin salida y ceniza.
- **Tamoanchan y prólogo (moodboard 6):**
  - El fondo de la selva, que comparten el título, Tamoanchan y el prólogo, pasa a un **atardecer violeta a brasa** con estrellas y sol rojo. La gran pirámide lleva el santuario encendido.
  - En Tamoanchan, el templo se redibujó como **pirámide escalonada** de 6 cuerpos con greca, escalinata, santuario de plumas y el **portal al Mictlán encendido** al pie, con resplandor y chispas que giran.
  - La aldea se reparte a los lados, sobre una plaza de piedra.
  - El texto de ayuda y el cuadro de diálogo bajaron al pie de la vista: el 015 la agrandó y pisaban la pirámide.
  - La aldea sigue creciendo con los habitantes: casas, fogata, milpa y tianguis, en la captura `aldea` con 4 habitantes.
- **Luces y ambiente:** `deco_light` (corazones, hongos, braseros) y ambiente con tinte en 7 y 9, con pruebas.
- **Rendimiento con el piloto:** 60 fps de media en 7, 8 y 9; peor cuadro de 24–28 ms.
- **Capturas** en `docs/capturas/021-*.png`: niveles 7–9, aldea, prólogo y título.
- 128 pruebas en verde; clippy limpio.
