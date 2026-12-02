# 081 — Armas y piezas con habilidades

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, HU-3 y D4. Las 29 piezas pasan a las 8 casillas; armas nuevas (macuahuitl, tepoztopilli, átlatl, honda, arco, bastón del viento) con Q, W y E fijas (P3); pectoral R, tocado D, sandalias F (ráfaga, planeo y la esquiva perfecta, P5); pasivas de capa y chimalli; consumibles y comida.

## Criterios de aceptación (TDD)
- Cambiar de arma cambia Q, W y E; cada pieza da su habilidad o pasiva (prueba).
- Las sandalias de esquiva conservan la esquiva perfecta con cámara lenta y contraataque (prueba).
- El validador de objetos exige que toda habilidad nombrada exista.
- Pruebas y clippy en verde.

## Hecho
- **Casillas:** arma, tocado, capa, pectoral, sandalias y chimalli, más las asignaciones de consumible y comida (teclas 1 y 2).
- **Piezas:** las 29 existentes conservan su casilla (Cabeza es ahora el tocado). Las armas dan Q, W y E; tocados, pectorales y sandalias, su habilidad (080).
- **Armas nuevas con Q, W y E fijas** (P3): tepoztopilli, átlatl, honda y tlahuitolli. Las tres de tiro atacan con proyectil a distancia. Son 12 habilidades nuevas.
- **Tres chimallis** con bloqueo.
- **Pasivas de las cuatro capas:** velocidad, enfriamiento, tonalli y bloqueo.
- **Comida y consumibles:** el tamal y el atole son comida; el cacao y el copal, consumibles.
- **En el tianguis**, desde el acto que toca.
- **Esquiva perfecta** con cámara lenta y contraataque en las sandalias de cuero (P5).
- **Guardado compatible:** campos opcionales nuevos; la reorganización v4 es del 084.
- **Pruebas: 282 en verde** (7 nuevas) y clippy limpio:
  - validador del equipo;
  - el chimalli detiene parte del golpe;
  - las capas dan velocidad, enfriamiento y tonalli;
  - la esquiva perfecta en las sandalias;
  - el átlatl hiere de lejos sin acercarse;
  - 1 y 2 usan el consumible y la comida;
  - el chimalli y las asignaciones sobreviven al guardado.
- **Prueba corregida:** "el piloto limpia la sala de cinco" comprobaba los golpes por la vida final, que se llena al subir de nivel. Ahora cuenta los golpes recibidos: es la misma intención, medida de forma fiable.
- **Pendiente visible:** el chimalli todavía no se ve en el modelo del héroe (se revisa con el piloto visual del 082).
