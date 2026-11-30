# 005 — Códices v1 (≥ 12 que rompen reglas)

## Objetivo
Reliquias que cambian una regla del sistema, no solo un número (HU-4 de docs/definiciones/roguelite-mictlan.md).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Al menos 12 Códices implementados, cada uno con un test que demuestra la regla que cambia.
- Visibles en el HUD/menú de partida con su texto completo.

## Hecho
- `src/codex.rs`: **13 Códices**; cada uno cambia una regla y tiene su función pura en `Codices` y su prueba:
  - **Espejo:** tras una esquiva perfecta, la siguiente bendición se duplica.
  - **Serpiente:** el remate del combo lanza al enemigo.
  - **Jaguar:** recibir daño ya no corta el combo, pero curas la mitad.
  - **Lluvia:** al morir un enemigo cae un rayo sobre el más cercano.
  - **Viento:** esquivas aéreas ilimitadas a 10 de energía cada una.
  - **Fuego Nuevo:** cada baja alarga el frenesí 1 s.
  - **Obsidiana:** cada 5.º golpe del combo es crítico.
  - **Colibrí:** cada salto aéreo suelta una ráfaga hacia abajo.
  - **Luna:** doble daño a enemigos aturdidos en el aire.
  - **Maíz:** +1 vida máxima por sala despejada sin daño, hasta +3.
  - **Huesos:** el cacao se vuelve huesos y los huesos valen el doble.
  - **Sol:** recompensa doble si despejas la sala en menos de 30 s.
  - **Ehécatl:** cuchillas de viento con cualquier arma.
- **Integración:**
  - Remate (`combat`) y crítico forzado.
  - Curación centralizada en `Game::heal`.
  - Esquiva aérea y su costo.
  - Muerte de enemigo: rayo y extensión del frenesí.
  - Daño a enemigos lanzados en `damage_enemy`.
  - Salto aéreo en `player.rs`.
  - Al despejar una sala (`descent.rs`): recompensa doble y bono de vida máxima.
  - Cacao y huesos al recogerlos.
  - Elección de bendición duplicada (`choice.rs`).
  - Cuchillas de viento.
  - Nuevos campos de `RunState`: `room_time`, `room_hurt`, `maize` y `mirror`.
- **Recompensa `Codice` en las puertas:** se entrega un Códice que aún no tengas, elegido con `run.rng`; si ya están todos, una pluma.
- **Visibilidad:** sprite de códice de amate en puertas, suelo y HUD (marcas junto a las gemas). La pestaña "Build" del menú muestra cada Códice con su regla completa, y al recogerlo aparecen el nombre y la regla.
- **Pruebas:** `cargo test` 71/71 (57 previas + 14 de `codex`). `clippy` estricto limpio.
- **Prueba de humo** con piloto (semilla 22, 60 000 frames): nivel 5, 166 bajas, combo máximo 29, sin panics.
- Revisión visual: captura de la pestaña Build con bendiciones y Códices; se corrigió un encabezado que se encimaba.
