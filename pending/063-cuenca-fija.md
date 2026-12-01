# 063 — La cuenca de México fija

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D2 y P2. La cuenca hecha a mano en `assets/mundo/cuenca.txt` (formato de zona ampliado): los cinco lagos, Tenochtitlan y Tlatelolco, las ciudades de 1325, Chapultepec, volcanes y pasos; las obras condicionadas por era hacen crecer el islote.

## Criterios de aceptación (TDD)
- La cuenca es idéntica celda por celda con cualquier semilla (prueba con varias semillas).
- Tenochtitlan es el punto de inicio de toda partida nueva.
- Una obra condicionada a una bandera de la era cambia la ciudad al cumplirse (prueba).
- El validador de mapas revisa el formato nuevo.
- Pruebas y clippy en verde.
