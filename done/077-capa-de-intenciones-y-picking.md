# 077 — Capa de intenciones y picking isométrico

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, D1 y D2. El mundo deja de recibir teclas y recibe intenciones (IrA, Atacar, Interactuar, Lanzar, Usar, Detener); el mouse se traduce a intenciones con el picking isométrico (pantalla → casilla o entidad). Los pilotos (prólogo, era, tramo) emiten intenciones.

## Criterios de aceptación (TDD)
- Proyectar un punto del suelo y volver a encontrarlo con el picking da la misma casilla, también en terreno con relieve (prueba).
- El picking de entidades devuelve la más cercana a la cámara cuando se encimen (prueba).
- Los pilotos del prólogo, la era y el tramo siguen completando con intenciones (pruebas de punta a punta).
- Pruebas y clippy en verde.

## Hecho
- **Órdenes en lugar de teclas** (`rpg/orden.rs`):
  - el mundo ejecuta `IrA`, `Atacar(id)`, `Interactuar`, `Lanzar`, `Usar` y `Detener` con `World::mandar`;
  - las órdenes se cumplen con la ruta A* compartida (el seguidor del piloto de la era pasó al mundo);
  - los enemigos tienen un `id` estable.
- **Picking isométrico:**
  - `desproyectar` invierte la proyección con la altura del suelo; en un barrido de la cuenca con 226 puntos en laderas, 1832 de 1849 vuelven a su casilla (99.1 %);
  - la vista guarda su encuadre y los blancos del cuadro, y gana el más cercano a la cámara.
- **Entrada:**
  - clic derecho para atacar, interactuar o caminar;
  - Q W E R D F lanzan hacia el cursor (provisional hasta el 080);
  - 1 y 2 usan el consumible y la comida;
  - WASD dejó de mover (quedan las flechas hasta el 078), hablar pasó a Enter y Espacio y cambiar de líder a Tab.
- **Pilotos con órdenes:** el prólogo, la era y el tramo siguen completando, y la medición del tramo es la misma del 076.
- **Comprobado en el juego** con `QZ_CLIC`: un clic en los pies del héroe cae en su casilla, y un clic sobre Tenoch lo apunta, el héroe camina y abre la conversación.
- **Pruebas: 260 en verde** (7 nuevas) y clippy limpio:
  - picking con relieve, elección por cercanía a la cámara y qué significa el clic;
  - ir a un punto, hablar con Tenoch, atacar al enemigo ordenado y no al más cercano, y lanzar la ráfaga hacia un punto.
- **Lo que falta, por ticket:** la etiqueta "E · Hablar" y la barra de habilidades muestran los controles viejos (078 y 080); aún no hay marca de clic ni cursor que cambie (078 y 079).
- **Captura:** `docs/capturas/077-clic-sobre-tenoch.png`.
