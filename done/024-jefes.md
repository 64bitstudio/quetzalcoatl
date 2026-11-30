# 024 — Jefes

## Objetivo
HU-6 de `docs/definiciones/rediseno-visual.md`. Tezcatlipoca con dibujo de al menos 1.5 veces su tamaño actual y el hitbox igual (decisión P2); Itzpapálotl; Mictlantecuhtli como esqueleto grande con tocado de plumas (propuesta 4).

## Criterios de aceptación (TDD)
- Capturas de cada jefe en cada fase.
- Hitboxes y patrones sin cambio; pruebas de jefes en verde.

## Hecho
- **Escala de dibujo por jefe** (`render::boss_scale`):
  - Tezcatlipoca: 0.75, o sea **1.5 veces** su tamaño anterior, ya más alto que el héroe.
  - Itzpapálotl: 0.55; Mictlantecuhtli: 0.6.
  - **Hitboxes sin cambio**, decisión P2. El "!" de aviso sube con la escala para no quedar dentro del dibujo.
- **Kit de estilo:** las 3 piezas de jefe usan `finish()` (contorno con luz y brillo de borde del color de cada uno).
- **Aura de luz por jefe** mientras pelea: violeta para Tezcatlipoca, roja para Itzpapálotl y verde fantasma para Mictlantecuhtli.
- **Mictlantecuhtli** conserva el tocado de **plumas de búho**, más fiel a la iconografía que las plumas verdes de la ilustración del moodboard. Es esqueleto descarnado y ahora se dibuja más grande.
- **Patrones y fases sin cambio:** pruebas de jefes en verde; prueba nueva `tezcatlipoca_is_drawn_at_least_half_again_as_big`.
- **Capturas** en `docs/capturas/024-*.png`. Las peleas se revisaron con el piloto en varios cuadros por jefe.
- `PENDIENTES.md`: el tamaño de Tezcatlipoca queda resuelto.
- 133 pruebas en verde; clippy limpio.
