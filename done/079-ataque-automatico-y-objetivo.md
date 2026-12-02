# 079 — Ataque automático, objetivo y captura con el mouse

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, HU-2 y D5. Clic derecho sobre un enemigo lo fija como objetivo: el héroe se acerca al alcance del arma y golpea a su ritmo. Clic derecho sobre un rendido lo captura (071). Cursor y contorno según lo apuntado.

## Criterios de aceptación (TDD)
- El héroe se acerca al alcance del arma y golpea al ritmo del arma; el ataque se detiene si el objetivo muere o se rinde (prueba).
- Clic sobre un rendido: llega y lo captura, cautivos +1 (prueba).
- El cursor cambia y el enemigo apuntado se resalta (captura).
- Pruebas y clippy en verde.

## Hecho
- **Ataque automático con el arma:**
  - cada arma tiene en datos su alcance y su ritmo;
  - el héroe se acerca por la ruta, se detiene al alcance, mira al enemigo y golpea al ritmo del arma;
  - los ataques recorren el combo, y el tercero es pesado y rompe la guardia del escudo. Sin esto, los guerreros tepanecas de escudo eran invencibles con ataques sueltos (hallazgo al probar);
  - el ataque se detiene si el objetivo muere, se rinde o desaparece.
- **Captura con clic derecho** sobre el rendido (orden `Interactuar(Rendido)`).
- **Cursor propio** que cambia según lo que tiene debajo, **anillo** bajo lo apuntado y **anillo rojo** bajo el objetivo fijado.
- **Pruebas: 264 en verde** (2 nuevas) y clippy limpio:
  - se acerca al alcance, se queda a distancia y golpea al ritmo del arma (contado en 8 s);
  - el ataque para cuando el guerrero se rinde, y el clic sobre él lo captura.
- **Comprobado en el juego:** clic sobre un guerrero, anillo rojo y ataque.
- **Dato para el 085:** con el ataque automático, la guerra de 1428 deja al piloto sin modo dios en 4/22 de vida (antes llegaba con la vida llena). Las tres semillas siguen completando el tramo.
- **Captura:** `docs/capturas/079-objetivo-fijado.png`.
