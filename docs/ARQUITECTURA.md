# Arquitectura

Juego de un solo binario en Rust con [macroquad](https://macroquad.rs). No hay servidor, red ni base de datos.

## Cómo fluye un frame

1. `main.rs` crea el `Game`, lee las escenas de depuración y llama cada frame a `update(dt)` y `draw()`.
2. `update` avanza el estado actual (título, jugando, menú, muerto, victoria). Jugando: jugador → enemigos → jefe →
   proyectiles → combate → objetos → daño recibido → combo → emboscadas → efectos → cámara.
3. `draw` pinta todo en un render target de 640×360 (lógica en 320×180) y lo escala en enteros a la ventana.

## Módulos

| Módulo | Responsabilidad |
|---|---|
| `game.rs` | Estado del juego, física (`move_body`), objetos, jefe, cámara, render del mundo, piloto automático |
| `combat.rs` | Movimientos del jugador, IA de enemigos, daño (`Hit`/`Knock`), combo, frenesí, emboscadas |
| `ui.rs` | HUD, menús, pantallas de título/muerte/victoria |
| `canvas.rs` | Rasterizador de pixel art (formas sombreadas, contornos) → texturas |
| `sprites.rs` / `scenery.rs` | Generación de sprites, tiles, decoración y fondos al arrancar |
| `level.rs` | Mapa de tiles, puntos de aparición, emboscadas |
| `items.rs` / `skills.rs` | Datos de equipo y árbol de habilidades (se retiran en el ticket 006) |
| `audio.rs` | Síntesis de efectos y música |
| `font.rs` | Fuente pixel 3×5 |

## Hacia dónde va

El pivote a roguelite está definido en [`docs/definiciones/roguelite-mictlan.md`](definiciones/roguelite-mictlan.md)
(máquina de estados de alto nivel, salas por plantillas, bendiciones, Tamoanchan). Este documento se actualiza con cada ticket.
