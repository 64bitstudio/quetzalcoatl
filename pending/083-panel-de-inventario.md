# 083 — Panel de inventario completo

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, HU-4 y D6. Panel con I (el juego sigue corriendo): arrastrar y soltar, clic derecho para equipar o usar, ficha con comparación, poder de equipo, cacao y valor, Ordenar, Apilar y Opciones. El resto del menú pasa a J Diario, C Códice, G Grupo, M Mapa y Esc Opciones.

## Criterios de aceptación (TDD)
- Arrastrar una pieza a su casilla la equipa y la anterior vuelve a la bolsa; a una casilla equivocada no entra (prueba).
- Ordenar y Apilar hacen lo que dicen (prueba).
- J, C, G y Esc abren lo suyo.
- Pruebas y clippy en verde.
