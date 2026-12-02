# 078 — Movimiento con clic derecho e interacción

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, HU-1 y D3. Clic derecho en el suelo camina por ruta A* con marca; mantenerlo sigue al cursor; sobre un habitante, altar o boca camina y habla, ora o entra. Solo mouse para moverse (P2). La E deja de ser hablar.

## Criterios de aceptación (TDD)
- Un clic en suelo pisable lleva al héroe por la ruta más corta; en agua o muro, al punto alcanzable más cercano (prueba).
- Clic sobre un habitante, un altar y una boca: llega y habla, ora o entra (prueba).
- Mantener el clic hace que siga al cursor.
- Pruebas y clippy en verde.

## Hecho
- **Solo mouse para moverse** (P2): el teclado ya no mueve.
- **Clic derecho:**
  - en suelo pisable, ruta más corta (077);
  - en agua o muro, la casilla alcanzable más cercana (búsqueda en anchura), y ahí la orden termina;
  - mantenido sobre el suelo, el héroe sigue al cursor;
  - sobre un habitante, altar o boca, llega y habla, ora o entra (077).
- **Marca de destino:** un rombo dorado en el suelo. La etiqueta de interacción muestra un ratón con el botón derecho en lugar de la E.
- **Traducción de la entrada probada sin ventana:** `orden::Raton` con `traducir`.
- **Pruebas: 262 en verde** (2 nuevas) y clippy limpio:
  - un clic sobre el lago lleva a la orilla más cercana y la orden termina;
  - mantener el clic sigue al cursor, pero no sobre un objetivo, y las teclas lanzan y usan.
- **Comprobado en el juego** con `QZ_CLIC`.
- **Captura:** `docs/capturas/078-marca-de-destino.png`.
