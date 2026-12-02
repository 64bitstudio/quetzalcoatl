# 080 — Habilidades en datos, indicadores y barra

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, HU-3 y D4. `assets/datos/habilidades.ron` con tipo, alcance, enfriamiento, costo y efectos (daño, aturdir, ralentizar, empujar, curar, someter). Mantener la tecla muestra el indicador y soltarla lanza hacia el cursor (P1). Barra Q W E R D F 1 2 con enfriamientos. Los dones de los dioses modifican habilidades en las mazmorras (P6).

## Criterios de aceptación (TDD)
- Cada tipo de habilidad (proyectil, cono, área, embestida, objetivo, mejora propia) hace lo suyo (pruebas).
- En enfriamiento o sin tonalli no sale, y la barra lo muestra (prueba).
- Someter deja rendido a un humano, nunca muerto (prueba).
- Un don modifica la habilidad que dice dentro de la mazmorra y no fuera (prueba).
- Pruebas y clippy en verde.

## Hecho
- **22 habilidades en datos** (`assets/datos/habilidades.ron`) de los seis tipos, con alcance, radio, enfriamiento, costo, daño y efectos.
  - Las cuatro armas dan su Q, W y E; los pectorales, R; los tocados, D; las sandalias, F (esquiva perfecta o planeo, P5). Sin sandalias, F es la ráfaga innata.
  - Es la asignación provisional sobre las piezas de hoy; el 081 reparte las 8 casillas y agrega armas.
- **Lanzamiento** hacia el cursor: mantener la tecla muestra el indicador y soltarla lanza (P1). Se respetan enfriamiento y costo, y los golpes rompen guardias y dejan rendidos a los humanos.
- **Dones de los dioses** (P6): dentro de la mazmorra, el don de un dios suma su efecto a una tecla. Las cinco mejoras están en datos.
- **Barra** Q W E R D F 1 2 con recarga, bloqueo y ficha al pasar el mouse.
- **Pruebas: 275 en verde** (11 nuevas) y clippy limpio:
  - cono enfrente y no atrás; área alrededor y no lejos; proyectil al cursor; embestida que mueve y golpea; objetivo bajo el cursor; propia que cura;
  - enfriamiento, tonalli y tecla vacía;
  - someter deja rendido;
  - don dentro y fuera de la mazmorra;
  - kit según el equipo y toda habilidad nombrada existe.
- **Comprobado en el juego:** el indicador del tajo, la barra y la ficha.
- **Capturas:** `docs/capturas/080-indicador-del-tajo.png` y `080-barra-y-ficha.png`.
