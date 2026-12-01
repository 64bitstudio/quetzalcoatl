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
