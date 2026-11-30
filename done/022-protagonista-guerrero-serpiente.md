# 022 — Protagonista guerrero serpiente

## Objetivo
HU-5 de `docs/definiciones/rediseno-visual.md` (D6): Quetzalcóatl como guerrero serpiente emplumado (rostro de serpiente, penacho de quetzal, armadura de jade, macuahuitl), de unos 32×56 píxeles de arte, con el kit de estilo y sobre el esqueleto de poses actual.

## Criterios de aceptación (TDD)
- Las 64 combinaciones de equipo producen sprites distintos (prueba existente en verde).
- Cada movimiento tiene animación: correr, saltar, doble salto, esquivar, golpes del combo, lanzar, golpe aéreo, daño y muerte.
- El hitbox de 8×20 no cambia.
- Capturas con los 4 sets completos.

## Hecho
- **Cabeza de serpiente emplumada** (`serpent_face`), que sustituye a la cara humana con barba:
  - hocico largo con labio dorado, mandíbula con vientre claro y colmillos;
  - ojo amarillo de pupila rasgada, ceja ósea, escamas y orejera de jade.
- **Color y adornos por set:** el color sale del set de la cabeza. Jade lleva placas de jade incrustadas, Ehécatl la máscara-pico roja y Xiuhcóatl el cuerno curvo con ojo estelar.
- **Tocado:** `crown`, una diadema con medallón de jade o de fuego. Ehécatl conserva el sombrero cónico.
- **Piel:** brazos y piernas con escamas verde azuladas (`serpent_skin`). La primera versión, verde claro, se fundía con la cabeza y la armadura y se oscureció tras revisar la captura.
- **Acabado del kit:** `outline_lit` y brillo de borde. El icono de la ranura de cabeza también es la cabeza de serpiente.
- **Animación de muerte nueva:** cae de espaldas en 0.5 s desde la pose de daño y se apaga (`death_fall`, `draw_rot_flip`). Antes se quedaba congelado en la última pose. El resto de los movimientos ya tenían pose propia: correr, saltar, caer, planear, esquivar, los 3 golpes del combo, lanzar, golpe aéreo, clavado y daño.
- **Hitbox:** `PW`/`PH` sin cambio.
- **Prueba que faltaba:** el ticket decía "prueba existente" para las 64 combinaciones, pero **no existía**. Se agregó `all_64_outfits_of_the_serpent_warrior_look_different`.
- **Otras pruebas nuevas:** `the_head_is_a_serpent_not_a_human_face` (ningún píxel de piel humana; sí hay escamas) y `the_hero_falls_backwards_and_fades`.
- **Depuración:** `QZ_EQUIP` para capturar cada set.
- **Capturas:** `docs/capturas/022-guerrero-serpiente.png` y `022-sets.png`, con los 4 sets completos.
- Los guerreros enemigos (jaguar y águila) siguen siendo humanos con yelmo; se rediseñan en el 023.
- 131 pruebas en verde; clippy limpio.
