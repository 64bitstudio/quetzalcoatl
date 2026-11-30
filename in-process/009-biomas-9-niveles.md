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
