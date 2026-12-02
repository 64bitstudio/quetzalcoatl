# 079 — Ataque automático, objetivo y captura con el mouse

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, HU-2 y D5. Clic derecho sobre un enemigo lo fija como objetivo: el héroe se acerca al alcance del arma y golpea a su ritmo. Clic derecho sobre un rendido lo captura (071). Cursor y contorno según lo apuntado.

## Criterios de aceptación (TDD)
- El héroe se acerca al alcance del arma y golpea al ritmo del arma; el ataque se detiene si el objetivo muere o se rinde (prueba).
- Clic sobre un rendido: llega y lo captura, cautivos +1 (prueba).
- El cursor cambia y el enemigo apuntado se resalta (captura).
- Pruebas y clippy en verde.
