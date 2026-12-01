# 062 — Piezas de vóxeles de la cuenca y de los biomas

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D7. Las piezas procedurales que convierten casillas en vóxeles, a partir del piloto aprobado: terreno y suelos, agua (profundidad, lirios, espuma, tule), vegetación (ahuejotes, árboles, magueyes, nopales, pinos, flora de tierra caliente), casas de adobe y estuco, jacales, chinampas, canales, calzadas y puentes, templos y plazas.

## Criterios de aceptación (TDD)
- Cada pieza se genera por parámetros y semilla; la misma entrada da los mismos vóxeles (prueba).
- Hay una lámina de piezas (`QZ_ISO=piezas`) para revisión visual del PO.
- Ninguna pieza usa flora o arquitectura ajena a la región (salvaguarda: nada de palmeras en la cuenca; prueba por bioma).
- Pruebas y clippy en verde.
