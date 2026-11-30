# 018 — Autotiling, salientes y paralaje con primer plano

## Objetivo
HU-3 de `docs/definiciones/rediseno-visual.md` (D4): que los escenarios dejen de verse cuadrados. Incluye autotiling de 47 casos según los 8 vecinos, salientes decorativos fuera de la rejilla (sin colisión), paralaje de 3 a 5 capas y una capa de primer plano.

## Criterios de aceptación (TDD)
- Prueba: la máscara de 8 vecinos se reduce a uno de los 47 casos y cada caso tiene pieza.
- Prueba: en una superficie larga no se repite la misma variante en dos bloques seguidos.
- Los salientes no alteran la colisión: `traversable` y las pruebas de salas siguen en verde.
- Cada bioma tiene al menos 3 capas de paralaje y una capa de primer plano semitransparente.
