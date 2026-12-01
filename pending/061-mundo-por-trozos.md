# 061 — Mundo continuo por trozos con plan de región

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D1 y HU-1. Mundo de 1024×1024 casillas en trozos de 32×32: plan de región (biomas, anclas, caminos y ríos en rejilla gruesa) y detalle puro por trozo `trozo(semilla, cx, cy)`. Colisión y A* por casilla con altura sobre el `trait Grid`; cambios del jugador guardados aparte como diferencias.

## Criterios de aceptación (TDD)
- Mismo trozo con la misma semilla sale idéntico sin importar el orden de visita (prueba).
- Dos semillas distintas dan regiones distintas.
- El héroe camina de un trozo a otro sin pantalla de carga; la colisión respeta alturas (prueba con el piloto).
- El A* de los compañeros funciona a través del borde entre trozos (prueba).
- Pruebas y clippy en verde.
