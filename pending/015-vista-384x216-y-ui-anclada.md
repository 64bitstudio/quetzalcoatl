# 015 — Vista 384×216 y UI anclada

## Objetivo
HU-1 de `docs/definiciones/rediseno-visual.md` (decisión D1): ver un 20% más de nivel. El render target pasa a 768×432 y la vista lógica a 384×216, a 2 píxeles de arte por unidad. La física no cambia y la UI deja de usar coordenadas mágicas.

## Criterios de aceptación (TDD)
- `VW=384`, `VH=216`, `RW=768`, `RH=432`; `TS`, `PW` y `PH` sin cambio.
- Prueba: la cámara nunca muestra fuera del mapa en salas más angostas o más bajas que la vista (las centra).
- Capturas de título, Tamoanchan, puertas, bendiciones, HUD en combate y resumen sin elementos cortados ni amontonados.
- Las 111 pruebas existentes en verde sin tocarlas, y clippy limpio.
