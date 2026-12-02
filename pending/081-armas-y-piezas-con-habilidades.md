# 081 — Armas y piezas con habilidades

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, HU-3 y D4. Las 29 piezas pasan a las 8 casillas; armas nuevas (macuahuitl, tepoztopilli, átlatl, honda, arco, bastón del viento) con Q, W y E fijas (P3); pectoral R, tocado D, sandalias F (ráfaga, planeo y la esquiva perfecta, P5); pasivas de capa y chimalli; consumibles y comida.

## Criterios de aceptación (TDD)
- Cambiar de arma cambia Q, W y E; cada pieza da su habilidad o pasiva (prueba).
- Las sandalias de esquiva conservan la esquiva perfecta con cámara lenta y contraataque (prueba).
- El validador de objetos exige que toda habilidad nombrada exista.
- Pruebas y clippy en verde.
