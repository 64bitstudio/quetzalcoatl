# 017 — Kit de estilo y mapa de luz

## Objetivo
Base de HU-3 a HU-6 de `docs/definiciones/rediseno-visual.md` (D3 y D5): rampas de 6 tonos, contorno selectivo, brillo de borde y texturas de ruido en `canvas.rs`. Además, un mapa de luz con color que sustituye a la textura fija `darkness`.

## Criterios de aceptación (TDD)
- `Ramp6` con pruebas: tonos ordenados por luminancia, sombras frías y luces cálidas.
- Prueba del contorno: todo píxel opaco que toca un transparente recibe el tono de contorno, más oscuro abajo y a la derecha.
- El mapa de luz acumula luces de color con mezcla aditiva y se multiplica sobre el mundo antes del HUD; lava, antorchas, proyectiles y el aura del jugador emiten luz.
- 60 fps sostenidos con el piloto automático (medido).
