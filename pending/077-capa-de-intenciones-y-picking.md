# 077 — Capa de intenciones y picking isométrico

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, D1 y D2. El mundo deja de recibir teclas y recibe intenciones (IrA, Atacar, Interactuar, Lanzar, Usar, Detener); el mouse se traduce a intenciones con el picking isométrico (pantalla → casilla o entidad). Los pilotos (prólogo, era, tramo) emiten intenciones.

## Criterios de aceptación (TDD)
- Proyectar un punto del suelo y volver a encontrarlo con el picking da la misma casilla, también en terreno con relieve (prueba).
- El picking de entidades devuelve la más cercana a la cámara cuando se encimen (prueba).
- Los pilotos del prólogo, la era y el tramo siguen completando con intenciones (pruebas de punta a punta).
- Pruebas y clippy en verde.
