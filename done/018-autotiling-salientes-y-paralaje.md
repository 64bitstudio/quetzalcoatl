# 018 — Autotiling, salientes y paralaje con primer plano

## Objetivo
HU-3 de `docs/definiciones/rediseno-visual.md` (D4): que los escenarios dejen de verse cuadrados. Incluye autotiling de 47 casos según los 8 vecinos, salientes decorativos fuera de la rejilla (sin colisión), paralaje de 3 a 5 capas y una capa de primer plano.

## Criterios de aceptación (TDD)
- Prueba: la máscara de 8 vecinos se reduce a uno de los 47 casos y cada caso tiene pieza.
- Prueba: en una superficie larga no se repite la misma variante en dos bloques seguidos.
- Los salientes no alteran la colisión: `traversable` y las pruebas de salas siguen en verde.
- Cada bioma tiene al menos 3 capas de paralaje y una capa de primer plano semitransparente.

## Hecho
- **Técnica (cambio de implementación respecto a D4, mismo resultado):**
  - **Qué decía D4:** generar las 47 piezas por bioma al arrancar.
  - **Qué se hizo:** cada sala se hornea completa en texturas (`terrain.rs`) cuando cambia el nivel.
  - **Por qué:**
    - Así la roca se pinta en coordenadas de mundo y **no se ve la rejilla**: con piezas sueltas, cada bloque seguía mostrando su cuadro.
    - Se dibujan 1 a 4 texturas por cuadro en vez de cientos de bloques.
  - **Lo que se conserva del diseño:** la clasificación de 47 casos (`reduce`, `cases`, `blob47`) es la que decide la forma.
- **Detalles del horno:**
  - Esquinas exteriores redondeadas: 5 px arriba y 8 px abajo.
  - Rincones rellenos y bordes irregulares (ruido de 0–2.5 px; arriba ≤ 1 px).
  - Costra de superficie del bioma con 8 px de saliente hacia arriba.
  - Bloque especial raro (glifo o cráneo) incrustado.
  - Salientes colgantes por bioma: huesos en los niveles 1 y 9, astillas en 3 y 4, goteo en 7 y 8, raíces en la selva del prólogo y roca en el resto.
  - Acabado con `outline_lit` y brillo de borde del acento del bioma.
- **`Level::serial` (nuevo):** el terreno se rehornea solo con otra sala. Los muros temporales (emboscadas y puerta del jefe) cambian celdas sin rehornear y se dibujan con los bloques de antes.
- **Paralaje:**
  - Cada bioma pasa de 2 a 3 capas de paralaje (lejana, **intermedia nueva** y cercana) más el cielo.
  - **Primer plano nuevo:** siluetas semitransparentes al pie de la pantalla con factor 1.3 (peñascos, costillas y cráneos, picos o plantas), también en las 4 zonas del prólogo.
- **Pruebas nuevas:**
  - `every_neighbourhood_is_one_of_47_cases`.
  - `a_long_surface_never_repeats_a_variant_twice_in_a_row`.
  - `baking_rounds_outer_corners_and_keeps_collision`: hornear no toca `tiles`.
  - `temporary_walls_do_not_force_a_rebake`.
  - `traversable` y las pruebas de salas siguen en verde.
- **Medición:** 14–43 ms de horneado por sala con el piloto recorriendo 10 salas, incluidas las verticales de 20×35. Se registra en la salida de depuración.
- `outline_lit` y `rim` del kit 017 ya se usan; se les quitó `allow(dead_code)`.
- 126 pruebas en verde; clippy limpio. `ARQUITECTURA.md` está actualizado.
