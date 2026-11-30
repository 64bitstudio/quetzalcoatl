# 003 — Generador de salas por plantillas y mapa de puertas

## Objetivo
Ensamblar salas a partir de plantillas diseñadas a mano con semilla, y al limpiar una sala mostrar 1–3 puertas con la recompensa visible (HU-1, decisión técnica 2 de docs/definiciones/roguelite-mictlan.md). El motor de emboscadas actual se vuelve la sala de combate.

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Cada nivel genera de 5 a 7 salas; niveles 3, 6 y 9 terminan en sala de jefe.
- Test de transitabilidad: para 1 000 semillas, toda sala generada se puede recorrer con el moveset base (huecos ≤ 3 tiles, escalones ≤ 2, sin doble salto).
- Misma semilla → misma secuencia de salas y recompensas ofrecidas (test).
- Las puertas muestran el ícono de su recompensa antes de cruzarlas.
