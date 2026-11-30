# 003 — Generador de salas por plantillas y mapa de puertas

## Objetivo
Ensamblar salas a partir de plantillas diseñadas a mano con semilla, y al limpiar una sala mostrar 1–3 puertas con la recompensa visible (HU-1, decisión técnica 2 de docs/definiciones/roguelite-mictlan.md). El motor de emboscadas actual se vuelve la sala de combate.

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Cada nivel genera de 5 a 7 salas; niveles 3, 6 y 9 terminan en sala de jefe.
- Test de transitabilidad: para 1 000 semillas, toda sala generada se puede recorrer con el moveset base (huecos ≤ 3 tiles, escalones ≤ 2, sin doble salto).
- Misma semilla → misma secuencia de salas y recompensas ofrecidas (test).
- Las puertas muestran el ícono de su recompensa antes de cruzarlas.

## Hecho
- `src/rooms.rs` (puro): `level_rooms` define de 5 a 7 salas por nivel; la última es `Paso` (altar + puerta al siguiente nivel) o `Jefe` en los niveles 3, 6 y 9. `build_room` une un bloque de inicio (8), 2–3 de 8 bloques medios de 12×12 hechos a mano (bordes con piso plano en la fila 9) y un bloque final (16) con 2–3 puertas. Las oleadas crecen con la profundidad: más enemigos y tipos nuevos por nivel (tzitzimime desde el 5).
- **Determinismo:** `room_seed(semilla, nivel, sala)` alimenta salas, oleadas y recompensas ofrecidas, así que no depende de qué puertas se elijan. `first_reward` decide la recompensa de la primera sala.
- `src/descent.rs`: `load_room` conserva vida, equipo y habilidades. La sala de combate usa el motor de emboscadas con muros en los bordes. `room_cleared` entrega la recompensa de la puerta por la que se entró y abre las puertas; `update_doors` cruza con ↑/W/E; `boss_room_done` abre el paso al siguiente nivel, y en el nivel 9 se gana la partida.
- **Recompensas** (`Reward`): equipo (pieza que aún no tengas, elegida con `run.rng`; si ya están todas, una pluma), pluma, cacao (2 curaciones) y huesos (8 + 4×nivel, nuevo `PickK::Bones`). Bendiciones, Códices, tianguis y pactos quedan para 004–005, como dice la definición.
- **Visual:** sprite de puerta (arco de piedra, dintel con cabezas de serpiente emplumada, vano morado si está abierta o losa con glifo si está cerrada) con el ícono y nombre de la recompensa encima (`draw_doors`). HUD "NIVEL n - SALA r/total" + huesos. El Resumen muestra el lugar alcanzado y los huesos rescatados; `estadisticas.zona_max` ahora es el nivel del Mictlán.
- **Pruebas:** `cargo test` 41/41 (33 previas + 8 de `rooms`: plantillas bien formadas, 5–7 salas con el cierre correcto en 300 semillas, determinismo, variedad entre semillas, **recorrido en 1 000 semillas × 9 niveles × todas sus salas**, 2–3 recompensas distintas por sala de combate, salas de jefe y de paso, dificultad creciente). `clippy` estricto limpio.
- **Recorrido real con piloto automático** (`QZ_GOD`, `QZ_SEED`, `QZ_SPEED=16`):
  - Semilla 22: llega al nivel 3.
  - Semilla 33: vence al jefe del nivel 3, baja al nivel 4 y llega a la sala 2 del nivel 5, con 24 huesos.
  - Escena `jefe9`: victoria → Resumen → guardado `{victorias: 1, zona_max: 9}`.
- **Hallazgos corregidos en el camino:**
  - En las salas, el fondo mezclaba siempre la zona siguiente: la selva se veía como el templo.
  - La flecha "↑" no existe en la fuente pixel.
  - La escena de depuración del jefe usaba el número de salas de otro nivel; ahora `load_room` acota el índice.
  - Bot: no mantenía el salto, no saltaba paredes ni huecos, ignoraba a enemigos lejanos dentro de la emboscada y no bajaba de plataformas a las puertas. Era limitación del bot, no del juego.
- **Herramientas nuevas:** escenas `sala`, `puertas`, `jefe3`, `jefe9`; `QZ_GOD`, `QZ_SEED`, `QZ_SPEED`.
- Revisión visual con capturas de sala, puertas, jefe 3 y recorridos largos.
- Gate QA del PR #4: sin hallazgos. Sin CI por decisión del PO.
- Pendientes registrados en `docs/PENDIENTES.md`: alcance diferido (recompensas, jefes 6/9, persistencia de huesos, nivel lineal, biomas) y el bloque de islas entre huecos, que hay que revisar al balancear.
- Docs: `ARQUITECTURA.md` (sección del descenso y módulos), `COMPONENTES.md` (puertas, HUD), `docs/README.md` y `README.md` (controles, escenas, variables).
