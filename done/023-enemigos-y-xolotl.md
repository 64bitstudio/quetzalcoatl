# 023 — Enemigos y Xólotl

## Objetivo
HU-6 de `docs/definiciones/rediseno-visual.md`. Se rediseñan con el kit de estilo esqueleto, murciélago, Tzitzimitl, jaguar, águila, escudo, arquero y Xólotl, con animaciones de reposo, movimiento, anticipación de ataque, daño y muerte.

## Criterios de aceptación (TDD)
- Cada enemigo tiene la anticipación de ataque visible (pose o brillo) sin cambiar la duración de su ventana.
- Hitboxes y comportamiento sin cambio; pruebas de combate en verde.
- Capturas de cada enemigo en combate.

## Hecho
- **Kit de estilo** en esqueleto, escudo, arquero, murciélago, Tzitzimitl, guerreros jaguar y águila, y Xólotl: `finish()`, que aplica `outline_lit` y brillo de borde del color de cada uno, en lugar del contorno plano.
- **Las 5 fases de animación:**
  - **Reposo:** los de a pie (esqueleto, escudo, arquero y jaguar) respiran cuando están quietos.
  - **Movimiento:** los 4 cuadros de caminata o vuelo de antes.
  - **Anticipación:**
    - Ya existían las poses de preparación, el parpadeo y el "!".
    - Se agregó un **halo rojo que late** detrás del enemigo y una **luz roja** en el mapa de luz mientras prepara el golpe.
    - La ventana no cambia: no se tocó ningún temporizador del combate.
  - **Daño:** pose nueva de retroceso para esqueleto, escudo y arquero (`skeleton_canvas` con `action` 3), que se ve con el destello o el aturdimiento. Jaguar y águila ya tenían `hurt`.
  - **Muerte (nueva):** `Enemy::dead_t` y `draw_enemy_death`.
    - Los de a pie caen hacia atrás, se hunden y se desvanecen en 0.6 s.
    - El murciélago cae en picada girando.
    - El Tzitzimitl se deshace hacia arriba.
    - Antes desaparecían de golpe.
- **Hitboxes y comportamiento:** sin cambio. Las 132 pruebas, incluidas las de combate, siguen en verde; nueva `enemies_fall_back_sink_and_vanish`.
- **Capturas** en `docs/capturas/023-combate.png` y `023-anticipacion.png`: un guerrero jaguar preparando el golpe con el "!" y el halo.
- Clippy limpio.
