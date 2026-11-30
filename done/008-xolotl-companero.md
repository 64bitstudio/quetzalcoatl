# 008 — Xólotl, compañero xoloitzcuintle

## Objetivo
Compañero automático con una tecla de orden (decisión P5) que revive una vez por nivel (HU-8 de docs/definiciones/roguelite-mictlan.md).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Sigue al jugador, recoge cacao/huesos y muerde enemigos aturdidos.
- Tecla de orden: atacar al enemigo marcado o traer objeto.
- Revive al jugador una vez por nivel (test).
- No bloquea al jugador ni tapa la lectura de ataques enemigos (revisión visual con capturas).

## Hecho
- `src/xolotl.rs`: compañero xoloitzcuintle con tres tareas: `Seguir`, `Traer` y `Atacar`.
  - **Seguir:** va detrás del jugador. Si una pared le estorba, se pasa al otro lado, salta paredes y huecos, y se teletransporta si se aleja más de 230 px.
  - **Traer:** recoge cacao, huesos y huesos sagrados (`fetchable`), nunca bendiciones ni pactos.
  - **Atacar:** muerde a los enemigos aturdidos y los lanza al aire.
- **Orden (tecla Q):** `pick_target` marca al enemigo más cercano que tienes enfrente y Xólotl lo ataca. Si no hay enemigo, trae el objeto más cercano.
- **Revivir:** una vez por nivel, más 1 si en la aldea vive Tlacuicuilli, el criador de xolos, y otro más en el día con el modificador Guía (`reset_level`, `try_revive`). Se aplica en `apply_hurt` después de Renacer. El HUD muestra las reviviciones que quedan.
- **Arte:** 7 cuadros (`xolotl_canvas`) con piel gris oscuro y collar de jade. Se dibuja detrás del jugador y es pequeño, así que no tapa los ataques enemigos (revisado en las capturas de los niveles 1 a 9 y de los jefes).
- **Pruebas:** `revives_once_per_level_plus_village_bonus`, `command_targets_nearest_enemy_in_front` y `only_fetches_cacao_and_bones`.
- **Prueba de humo sin modo invencible** (semillas 7 y 8, 150 000 frames cada una): 22 partidas sin panics. Xólotl revivió al jugador 1 o 2 veces por partida (2 cuando la partida cruzó de nivel).
- **Hallazgo de QA corregido** (arreglo de QA que entró con el PR #13 del 012): al recoger un objeto, Xólotl guardaba su índice; si la lista se reacomodaba, podía traer un pacto o una bendición y abrir una elección sin querer. Ahora vuelve a revisar el tipo de objeto al tomarlo.

