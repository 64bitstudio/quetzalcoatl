# 064 — Anclas, regiones, biomas y caminos pochtecas con semilla

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D3 y HU-1. Anclas con rumbo y distancia en `assets/mundo/anclas.ron` (Teotihuacan, Tula, Xochicalco, Cholula…), regiones con bioma, enemigos, recursos y música, caminos pochtecas trazados entre la cuenca y las anclas, y los **ríos** del plan de región (pasaron del 061 a este ticket: necesitan las anclas y los caminos para no cortarlos).

## Criterios de aceptación (TDD)
- Con 200 semillas, cada ancla queda en su rumbo respecto a Tenochtitlan ±20° y en su rango de distancia (prueba).
- Con 200 semillas, toda ancla y toda aldea son alcanzables desde Tenochtitlan a pie o por calzada (prueba).
- Cada región tiene su tema musical y sus enemigos en datos.
- Los ríos bajan de las sierras hacia el agua (nunca suben) y los caminos los cruzan por vados o puentes (prueba con 200 semillas).
- Pruebas y clippy en verde.
