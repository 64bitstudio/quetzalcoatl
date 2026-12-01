# 065 — Personajes de vóxeles finos con animación

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D7. Modelos de personajes por piezas en vóxeles finos (4 por vóxel del mundo), horneados a sprites en 8 direcciones con animación (quieto, caminar, atacar, capturar, caer). Incluye las correcciones del piloto anotadas en `docs/PENDIENTES.md` (gorro y cara del héroe, águila contra jaguar, lanzas, tamaño).

## Criterios de aceptación (TDD)
- Héroe, compañeros, macehuales, mujeres, sacerdotes y guerreros jaguar y águila se construyen por piezas en datos o código, con prueba de que cada modelo cabe en su caja y tiene cara visible.
- Cada personaje tiene 8 direcciones y sus animaciones; una hoja (`QZ_HOJA=iso`) las muestra para revisión del PO.
- Los pendientes del piloto quedan resueltos o con decisión explícita del PO.
- Pruebas y clippy en verde.

## Hecho
- **Animación por poses** (`posar`):
  - las piernas giran sobre la cadera y los brazos sobre el hombro, con lo que sostienen;
  - cinco animaciones: quieto, caminar (4 cuadros), atacar (3), capturar (2, con la cuerda) y rendido de rodillas.
- **8 direcciones:** el modelo se gira k·45° antes de hornearse. `Personaje` hornea los 88 sprites de cada tipo y `direccion` elige el que corresponde al rumbo del movimiento.
- **Xólotl,** el gemelo, es un personaje nuevo: cabeza de xoloitzcuintle con orejas erguidas, cuerpo gris oscuro, máxtlatl y el joyel de viento que comparte con Quetzalcóatl.
- **Pendientes del piloto (`docs/PENDIENTES.md`):**
  - el gorro del héroe es más bajo y angosto, y la cara tiene ojos blancos grandes y cejas doradas;
  - el águila lleva yelmo blanco y pico grande, y el jaguar tiene más rosetas;
  - todos son un ~12 % más grandes: 2.85 vóxeles finos por vóxel la gente y 2.5 el héroe;
  - las lanzas se revisarán en movimiento con el combate (071).
- **En la escena** (`QZ_ISO`), el héroe camina animado y mira hacia donde va.
- **Hoja para revisión del PO:** `QZ_HOJA=iso`, en `docs/capturas/065-hoja-personajes.png`.
- **Hallazgo real:** la prueba de "cara visible" descubrió que el pelo del piloto borraba la capa frontal de la cara, con todo y ojos, en macehuales, mujeres, sacerdotes y Tenoch. La de Tenoch solo pasaba porque contaba la cinta roja como ojos. Ya está corregido y la prueba se endureció.
- **Pruebas: 239 en verde** (3 nuevas) y clippy limpio:
  - cada modelo cabe en su caja y tiene cara con ojos;
  - cuatro cuartos de vuelta devuelven el mismo modelo;
  - los cuadros de animación difieren, el rendido es más bajo, las 8 direcciones se hornean y `direccion` es correcta.
- **Medición:** 60 fps caminando en la escena, con 0 de 451 cuadros sobre 20 ms.
- **Límites:**
  - en los giros de 45° hay algo de aliasing;
  - el ataque usa ángulos moderados, porque con ángulos grandes el arma larga se salía de la caja y quedaba en pedazos;
  - la gente de la escena sigue quieta; su IA llega cuando el mundo abierto sea la partida (067).
