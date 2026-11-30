# 019 — Biomas 1 a 3 (piloto del rediseño)

## Objetivo
HU-4 de `docs/definiciones/rediseno-visual.md`. Nivel 1, río Apanohuaya: propuesta 5, río de sangre y puente de huesos (**piloto del riesgo R1**). Nivel 2, cerros que chocan: propuesta 1, cueva cálida. Nivel 3, cerro de navajas: propuesta 3, picos de obsidiana con borde de jade.

## Criterios de aceptación (TDD)
- Captura de cada nivel con `QZ_SCENE`/`QZ_SHOT` que corresponda a su fila de la tabla.
- Luces y partículas propias de cada bioma.
- Pruebas existentes en verde.

## Hecho
- **Nivel 1, Apanohuaya (moodboard 5):**
  - Cráneos gigantes tallados en columnas de roca al fondo, con ojos rojos.
  - El agua del nivel 1 es un **río de sangre**: tile, oleaje y luz roja. `render::water_kind` la separa del agua clara del día Atl y del prólogo, y de las aguas oscuras del nivel 8.
  - Calaveras flotando en el río de fondo; las plataformas ya eran el puente de huesos.
  - Niebla baja y gotas rojas que suben.
  - Ambiente con tinte frío.
- **Nivel 2, Cerros que chocan (moodboard 1):**
  - Roca de cueva violácea y acento de lava.
  - **Cascadas de lava** con charco brillante entre los cerros.
  - Decoración nueva: grieta de lava que late y emite luz naranja.
  - Brasas que suben.
- **Nivel 3, Cerro de navajas (moodboard 3):**
  - Costra y acento **jade**: el borde del terreno horneado brilla jade.
  - Agujas de obsidiana con filo de jade.
  - Los cristales emiten luz jade; destellos de jade en el aire.
- **Luces del escenario (`gather_lights`):**
  - Superficie del agua con el color de cada río.
  - Decoraciones que brillan (`deco_light`): las antorchas y velas del prólogo ahora también iluminan.
  - `Game::deco_at` comparte la regla de colocación entre el dibujo y las luces.
- **Ambiente de luz por nivel** (`light::ambient`): un poco más oscuro y con tinte en 1–3. Fuera de la partida es neutro: antes el prólogo podía heredar la profundidad de la última partida.
- **Pruebas nuevas:** `each_river_has_its_own_water` y `glowing_decorations_light_the_biomes_of_the_moodboard`; el límite de oscuridad de los ambientes se agregó a `neutral_ambient_leaves_the_scene_untouched`.
- **Rendimiento con el piloto:** 60 fps de media en los tres niveles. El peor cuadro, de 60 ms, es el horneado al cambiar de sala.
- **Capturas** en `docs/capturas/019-nivel{1,2,3}.png`.
- **Piloto R1:** como el VoBo fue "dale hasta terminar", se sigue con los demás biomas. La revisión del piloto queda en `PENDIENTES.md`.
- 128 pruebas en verde; clippy limpio.
