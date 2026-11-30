# 009 — Biomas, peligros y nueva forma de las salas de los 9 niveles del Mictlán

## Objetivo
Arte de fondo, tiles y peligro propio de cada nivel según la tabla de contenido mitológico de docs/definiciones/roguelite-mictlan.md.

**Alcance ampliado por el PO (2026-11-30):** el juego "sigue pareciendo Mario Bros" porque cada sala es un pasillo horizontal con piso plano de tierra y pasto. Este ticket también cambia **cómo se construyen las salas**: arenas cerradas, salas de descenso vertical y una mezcla por nivel según su tema, con arquitectura propia de cada bioma (templos, cuevas, puentes de hueso, etc.) en vez de tierra con pasto.

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Cada nivel tiene fondo, paleta de tiles y un peligro funcional propio (cerros que chocan, viento de obsidiana, flechas, aguas oscuras, etc.).
- **Forma de sala** (decisión del PO: las tres):
  - **Arena cerrada:** la sala cabe en 1–2 pantallas, la cámara la encuadra y las oleadas llegan por portales.
  - **Descenso vertical:** bajas por varios pisos con caídas y plataformas, y la salida queda abajo.
  - **Mezcla por nivel:** cada nivel define qué formas usa según su tema (p. ej. el río es horizontal con agua, los cerros son verticales). Test: cada nivel usa al menos una forma distinta del pasillo horizontal clásico.
- Ninguna sala del Mictlán usa el tile de tierra con pasto ni el cielo azul de la selva (eso queda solo para el prólogo).
- Test de transitabilidad (entrada → todas las puertas alcanzables con el salto del jugador) en verde para todas las formas y con los peligros activos.
- Capturas de los 9 biomas revisadas.

## Hecho
- `src/biomes.rs`: **9 biomas** (zonas 4–12 de `Scenery`), cada uno con cielo, roca, borde superior, plataforma, decoración, fondo, tile de agua y su densidad de adornos. Ninguno usa el tile de tierra con pasto ni el cielo azul de la selva.
- `src/rooms.rs`: **tres formas de sala** (`Shape::{Pasillo, Arena, Descenso}`) mezcladas por nivel con `level_shapes`. El nivel 5 es solo arena. Los niveles 3 y 8 empiezan en descenso. Los niveles 1 y 8 tienen agua (`has_water`).
  - **Arena:** de 22 a 28 tiles de ancho, con muros y techo, escalones, pozas y dos pisos de plataformas.
  - **Descenso:** pisos cada 4 filas con huecos y una cámara al fondo donde están las puertas.
  - **Pasillo:** lleva techo con estalactitas y sus fosos se vuelven agua en los niveles con río.
- **Transitabilidad:** `reachable` es un modelo conservador (camina, cae, baja por plataforma y salta 2 de alto y 3 de largo). `combat_room` reintenta hasta 30 veces y, si no logra una sala válida, usa una arena segura. Pruebas: `rooms_are_traversable_for_1000_seeds` y `rooms_stay_traversable_with_every_sun_and_day_option` (todas las combinaciones de opciones de Sol y del día; llegó con el arreglo de QA `2e1d215`, que entra con el PR del 012).
- `src/hazards.rs`: un **peligro funcional por nivel**: corriente del río (1), cerros que chocan (2), navajas (3), viento de obsidiana (4), banderas que protegen enemigos (5), flechas (6), el corazón que se roba (7), oscuridad (8) y humo (9). Los meteoros los agrega el Sol. Todos avisan antes de activarse (Calma → Aviso → Activo) y se apagan cuando la sala queda limpia.
- `src/player.rs`: física de agua (velocidad ×0.65, se hunde poco y se puede saltar desde el agua).
- **Pruebas:** 16 en `rooms` (contando la de QA), entre ellas `every_level_breaks_the_classic_corridor`, `descents_are_tall_and_end_in_a_chamber`, `mictlan_rooms_have_roof_or_walls`, `each_level_places_its_own_hazard` y `reachability_model_is_conservative`. Hay además 5 en `hazards`.
- **Revisión visual:** capturas de los 9 niveles con las semillas 1 y 2 (escenas de depuración `nivel1`…`nivel9`). Cada nivel tiene paleta y peligro reconocibles. Se ven descensos (niveles 3, 7 y 9) y arenas con techo.
- **Hallazgos de QA corregidos** (commit `2e1d215`, en el PR del 012): la corriente del río ya no mete al jugador en la pared, y se agregó la prueba de transitabilidad con todas las opciones.
