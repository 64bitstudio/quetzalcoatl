# 078 — Movimiento con clic derecho e interacción

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, HU-1 y D3. Clic derecho en el suelo camina por ruta A* con marca; mantenerlo sigue al cursor; sobre un habitante, altar o boca camina y habla, ora o entra. Solo mouse para moverse (P2). La E deja de ser hablar.

## Criterios de aceptación (TDD)
- Un clic en suelo pisable lleva al héroe por la ruta más corta; en agua o muro, al punto alcanzable más cercano (prueba).
- Clic sobre un habitante, un altar y una boca: llega y habla, ora o entra (prueba).
- Mantener el clic hace que siga al cursor.
- Pruebas y clippy en verde.
