# 062 — Piezas de vóxeles de la cuenca y de los biomas

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D7. Las piezas procedurales que convierten casillas en vóxeles, a partir del piloto aprobado: terreno y suelos, agua (profundidad, lirios, espuma, tule), vegetación (ahuejotes, árboles, magueyes, nopales, pinos, flora de tierra caliente), casas de adobe y estuco, jacales, chinampas, canales, calzadas y puentes, templos y plazas.

## Criterios de aceptación (TDD)
- Cada pieza se genera por parámetros y semilla; la misma entrada da los mismos vóxeles (prueba).
- Hay una lámina de piezas (`QZ_ISO=piezas`) para revisión visual del PO.
- Ninguna pieza usa flora o arquitectura ajena a la región (salvaguarda: nada de palmeras en la cuenca; prueba por bioma).
- Pruebas y clippy en verde.

## Hecho
- **`src/mundo/piezas.rs`:**
  - El trait `Lienzo`.
  - La flora: 11 plantas, cada una con su `flora(bioma)` y `densidad(bioma)`.
  - La arquitectura: casa de adobe o estuco, jacal, templo doble, chinampa (maíz, hortaliza o flores, con ahuejotes), calzada, puente y canoa.
  - Materiales nuevos: encino, hoja de selva, nopal, tuna, pino, mezquite y corteza.
- **En el mundo:**
  - `Mundo::planta_en` es pura: una planta por bloque de 2×2 casillas como mucho, tule y ahuejote en la orilla, y nada donde hay cambios del jugador.
  - Cada trozo dibuja sus plantas y las que asoman de los vecinos en una capa de objetos por columna.
  - Troncos y magueyes estorban el paso, tanto para la colisión como para el A\*.
- **La escena del piloto** (`QZ_ISO=1`) ahora usa las mismas piezas, sin código duplicado, y se ve igual que antes.
- **Láminas para revisión del PO** (`QZ_ISO=piezas`, `obras` y `agua`), con rótulos: `docs/capturas/062-lamina-flora.png` y `062-lamina-obras-agua.png`. La flora dentro del mundo está en `062-flora-en-el-mundo.png`.
- **Silueta del héroe:** si un árbol o un edificio lo tapa, se trasluce en dorado (D7). Antes, en el pinar, se perdía.
- **Pruebas: 222 en verde** (4 nuevas más 1 ampliada) y clippy limpio:
  - cada pieza da los mismos vóxeles con la misma entrada, y otra semilla da otro árbol;
  - cada bioma lista solo su flora nativa;
  - en el mundo solo crece flora nativa en cada bioma, en 3 semillas;
  - un tronco bloquea su casilla y se dibuja sobre el suelo;
  - la silueta del héroe tiñe lo que lo tapa.
- **Decisión sobre la marcha (salvaguarda cultural):** la investigación no menciona la ceiba ni el ahuehuete.
  - En la tierra caliente se usa el **pochote** (*Ceiba aesculifolia*, del náhuatl *pochotl*) en vez de la ceiba, para no mezclar con lo maya.
  - El ahuehuete se eligió por ser el árbol de Chapultepec.
  - Las dos excepciones quedan declaradas en el código.
- **Medición (release, caminata recta por el pinar):**
  - la composición sube a 5–6 ms por cuadro;
  - una unidad toma unos 400 ms de CPU y pesa 1.85 MB;
  - generar un trozo con sus plantas toma de 2 a 6 ms (`cargo test --release tiempo_de_generar -- --ignored`).
  - Al guardar los estorbos en el trozo, la colisión dejó de calcular ruido en cada cuadro. Después de eso, 2 de 3 corridas tuvieron 0 cuadros sobre 20 ms.
  - La otra corrida tuvo **un cuadro de 113 ms** y no se pudo reproducir: no viene de generar trozos. **Queda abierto**, junto al caso del 061.
- **Pendiente del PO:** revisar las láminas.
