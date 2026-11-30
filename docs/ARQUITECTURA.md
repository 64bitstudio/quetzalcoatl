# Arquitectura

Juego de un solo binario en Rust con [macroquad](https://macroquad.rs). No hay servidor, red ni base de datos.

## Flujo general (máquina de estados)

`flow.rs` define las escenas y una función pura `transition(escena, evento)`:

```
Título --Comenzar--> Tamoanchan --EntrarPortal--> Partida --Murio/Vencio--> Resumen --Continuar--> Tamoanchan
Tamoanchan --Salir--> Título
```

`Game::go(evento)` aplica la transición y sus efectos: entrar a Partida crea una partida nueva (`new_run`, semilla fresca);
entrar a Resumen arma el `RunSummary` y lo suma a las estadísticas permanentes; volver del Resumen a Tamoanchan guarda a disco. Morir o ganar **termina la partida** (ya no se reaparece en el último altar).
Dentro de Partida, `State` (jugando / menú / cayendo) es la sub-escena.

## Aleatoriedad

- `rng.rs`: PCG32 con semilla. Lo que debe ser reproducible a partir de la semilla de la partida (hoy: botín de cacao;
  después: salas, recompensas, Tonalli del día) usa `self.run.rng`.
- Efectos visuales y variaciones de IA siguen usando `macroquad::rand`.

## Cómo fluye un frame

1. `main.rs` crea el `Game`, lee las escenas de depuración y llama cada frame a `update(dt)` y `draw()`.
2. `update` despacha según la escena. En Partida: jugador → enemigos → jefe → proyectiles → combate → objetos →
   daño recibido → combo → emboscadas → efectos → cámara (`run.rs::update_play`).
3. `draw` pinta en un render target de 640×360 (lógica en 320×180) y lo escala en enteros a la ventana.

## Módulos

| Módulo | Responsabilidad |
|---|---|
| `flow.rs` | Escenas y transiciones de alto nivel |
| `rng.rs` | RNG con semilla (PCG32) |
| `meta.rs` | Guardado persistente JSON versionado (ver `BASE_DE_DATOS.md`) |
| `game.rs` | Tipos (`Game`, `Player`, `Enemy`, `Stats`…), entrada, física `move_body`, despacho de `update` |
| `run.rs` | Estado de partida (`RunState`, `RunSummary`), reinicio, orden del bucle, objetos, cámara, muerte |
| `player.rs` | Movimiento y física del jugador |
| `combat.rs` | Movimientos, IA de enemigos, daño, combo, frenesí, emboscadas |
| `boss.rs` | IA de Tezcatlipoca |
| `render.rs` | Dibujo del mundo |
| `ui.rs` | HUD, menús, título, Tamoanchan (provisional), resumen |
| `debug.rs` | Piloto automático `QZ_AUTO` |
| `canvas.rs` / `sprites.rs` / `scenery.rs` | Arte procedural |
| `level.rs` | Mapa, puntos de aparición, emboscadas |
| `items.rs` / `skills.rs` | Equipo y árbol de habilidades (se retiran en el ticket 006) |
| `audio.rs` / `font.rs` | Audio sintetizado y fuente pixel |

## Hacia dónde va

El pivote a roguelite está definido en [`docs/definiciones/roguelite-mictlan.md`](definiciones/roguelite-mictlan.md)
(máquina de estados de alto nivel, salas por plantillas, bendiciones, Tamoanchan). Este documento se actualiza con cada ticket.
