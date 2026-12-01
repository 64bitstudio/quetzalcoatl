# 066 — HUD del mundo abierto

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D8 y HU-2, según la maqueta aprobada: retrato, vida, tonalli y cautivos; grupo; letrero de lugar; minimapa redondo orientado como la cámara con niebla y los cuatro rumbos de color; reloj; rastreador con distancia; barra de habilidades con recarga; avisos del códice; etiqueta "E · Hablar"; mapa completo del mundo con niebla.

## Criterios de aceptación (TDD)
- Lo explorado se marca en el minimapa y en el mapa y se conserva (prueba).
- El rastreador muestra el objetivo de la misión activa y la distancia (prueba).
- Captura `QZ_SHOT` comparable a la maqueta aprobada; todos los glifos existen en la fuente (validador).
- Pruebas y clippy en verde.
