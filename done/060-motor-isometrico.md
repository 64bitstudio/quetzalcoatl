# 060 — Motor isométrico de vóxeles

## Objetivo
Primer ticket del mundo abierto (`docs/definiciones/mundo-abierto-mexica.md`, D7, aprobado por el PO el 2026-12-01). Llevar el estilo del piloto (`tools/piloto-iso/`) al juego en tiempo real: mundo de vóxeles horneado por trozos (color + profundidad) con sol, sombras, oclusión ambiental y agua; cámara isométrica 2:1 a 960×540 ×2; composición por profundidad de trozos y sprites. Se entrega con una escena de prueba (`QZ_ISO=1`) que recrea la escena del piloto y mide memoria y cuadros por segundo.

## Criterios de aceptación (TDD)
- Hay un módulo `iso` con vóxeles por trozo, proyección 2:1 y horneado de un trozo a color y profundidad; prueba: hornear dos veces el mismo trozo da el mismo resultado (hash).
- La composición por profundidad tapa un sprite detrás de un muro y lo deja ver delante (prueba sobre el compositor, sin GPU).
- El horneado se reparte entre cuadros con un presupuesto de 8 ms; un trozo nuevo aparece sin congelar el juego.
- `QZ_ISO=1 QZ_SHOT=...` produce una captura comparable a la del piloto (templo, casas, chinampas, calzada, lago con lirios).
- Se mide y se anota en el ticket: ms de horneado por trozo, memoria de texturas por trozo y cuadros por segundo de la escena; si no se cumplen 60 fps se reporta con opciones (R2), sin bajar el estándar en silencio.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde; el RPG actual sigue funcionando.

## Hecho
- **Módulo `src/iso/`** (≈2 000 líneas), junto al RPG cenital hasta que lo sustituya (067):
  - `mod.rs`: proyección 2:1 (`X = 4·(x − y)`, `Y = 2·(x + y) − 4·z`, 960×540 internos), el `trait Voxels` (fuente pura del mundo), el `Baker` con hilos de fondo y la escena `QZ_ISO=1`.
  - `bake.rs`: el horneado de una unidad de 8×8 casillas a color + profundidad, con la luz del piloto (cielo con oclusión ambiental, sol con sombra proyectada, agua por profundidad, destellos, espuma, lirios y fuego).
  - `model.rs`: los personajes del piloto en vóxeles finos, horneados a sprites (una dirección; las 8 y la animación son del 065).
  - `compose.rs`: composición por profundidad en CPU, sombra de contacto, sombra del mundo sobre el personaje, anillo del héroe, contornos y viñeta.
  - `demo.rs`: la escena del piloto como mundo denso de prueba.
- **Decisiones sobre la marcha:**
  - la unidad de horneado es de **8×8 casillas** (no el trozo de 32×32 del 061): un trozo entero ocupa dos pantallas y tardaría varios segundos en hornearse;
  - la composición va en **CPU** y no en un shader: se puede probar sin GPU (criterio 2) y cabe en 3–6 ms por cuadro;
  - el presupuesto de 8 ms por cuadro se cumple de otra forma: el hilo principal **no hornea nada**; las unidades se hornean en `núcleos − 1` hilos, de la más cercana a la más lejana, y el juego no se congela;
  - el anillo del héroe lo dibuja el compositor (en el piloto estaba horneado en el suelo).
- **Medición** (Mac de desarrollo, `QZ_ISO=1 QZ_AUTO=1 QZ_SEGUNDOS=12`, release):
  - 473 ms de CPU por unidad; 22 unidades visibles listas a los **1.4 s**;
  - **1.3 MB** por unidad (29 unidades = 36.6 MB tras recorrer el circuito);
  - composición **3.1–4.6 ms** por cuadro;
  - **60 fps**: cuadro medio 16.67 ms, peor 18.8 ms, 0 de 691 cuadros sobre 20 ms;
  - en el perfil de desarrollo (`cargo run` sin `--release`), también 60 fps, con composición de 6.1 ms.
- **Captura:** `QZ_ISO=1 QZ_SHOT=...` reproduce la escena del piloto aprobado (`docs/capturas/060-motor-isometrico.png`).
- **Pruebas: 211 en verde** (3 nuevas) y clippy limpio:
  - hornear dos veces la misma unidad da la misma imagen;
  - un muro tapa a un sprite detrás y no a uno delante;
  - una unidad cortada por los bordes se copia sin desbordar.
- **Hallazgo real:** el compositor calculaba el índice con un número negativo convertido a `usize` cuando una unidad entraba por la izquierda. En release "funcionaba" porque el desbordamiento da la vuelta; en depuración el juego se cerraba. Lo detectó la corrida en el perfil de desarrollo. Ya está corregido y tiene su prueba.
- **Mejora de proceso (regla 10), propuesta:** correr la escena con `QZ_AUTO=1 QZ_SEGUNDOS=5` en el perfil de desarrollo como humo antes de cerrar tickets del motor. Las pruebas unitarias no recorren todos los bordes de cámara, y el perfil de desarrollo atrapa los desbordamientos que release oculta.
- **El RPG actual** sigue arrancando igual (`QZ_ZONA=tamoanchan`).
