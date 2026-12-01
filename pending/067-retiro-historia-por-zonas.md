# 067 — Retiro de la historia y las zonas actuales (etiqueta v-zonas)

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D10 y P8. Cuando el mundo abierto ya es jugable, la partida nueva arranca en él; se retiran la historia en 3 actos, Tamoanchan como aldea, las zonas a mano y sus secundarias. Todo queda en la etiqueta git `v-zonas`.

## Criterios de aceptación (TDD)
- Existe la etiqueta `v-zonas` y la documentación explica cómo volver a ella.
- Una partida nueva empieza en Tenochtitlan en el mundo abierto.
- No quedan datos ni código sin uso de la historia por zonas; se conservan los sistemas reusados (D10).
- Pruebas y clippy en verde.
