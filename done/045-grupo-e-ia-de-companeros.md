# 045 — Grupo e IA de compañeros

## Objetivo
`docs/definiciones/rpg-cenital.md`. H5, HU-5, D5. `Party`, IA con A* y órdenes; Xólotl como primer compañero.

## Criterios de aceptación (TDD)
- Prueba: los compañeros siguen al líder rodeando obstáculos.
- Prueba: un compañero atorado más de 2 s aparece junto al líder.
- Prueba: cada orden cambia el estado de la IA.
- Piloto automático con compañeros: atascos contados y por debajo del umbral definido en el ticket.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/party.rs`:**
  - **Grupo:** `Party` con reclutados y hasta 2 activos.
  - **`Ally`:** IA con orden y pensamiento.
    - **Seguir:** en formación detrás del líder; si ese lugar cae en un muro, junto al líder.
    - **Atacar:** al enemigo más cercano al líder.
    - **Defender:** lo que se acerque al líder.
    - **Mantener distancia.**
  - **Movimiento:** recto si se ve la meta; si no, A* cada 0.25 s como máximo.
  - **Atascos:** más de 2 s queriendo moverse sin avanzar, o más de 220 px lejos, lo hacen aparecer junto al líder.
  - **Caídos:** se levantan con 30% de vida al terminar el combate.
- **En el mundo:**
  - Xólotl acompaña desde el principio y deja su lugar en la aldea, pero se le puede hablar con E.
  - Sus mordidas dañan a los enemigos, y las zonas de golpe enemigas también lo dañan.
  - G cambia la orden del grupo.
  - Gana experiencia y sube de nivel.
  - El menú de Estado muestra el grupo.
  - El grupo se guarda (`Partida::grupo`).
- **Umbral de atascos:** a lo más **3 apariciones por minuto** de pelea. Se mide con el piloto en 3 salas durante 2 minutos cada una.
- **Pruebas:**
  - En `party`:
    - `companions_follow_the_leader_around_walls`: rodea el muro sin aparecer de golpe;
    - `a_stuck_companion_appears_next_to_the_leader_after_two_seconds`;
    - `each_order_changes_what_the_ai_does`;
    - `a_fallen_companion_stays_down_until_it_gets_up`;
    - `the_party_keeps_at_most_two_active`.
  - En `combat`:
    - `with_the_autopilot_xolotl_rarely_gets_stuck`;
    - `xolotl_bites_enemies_when_told_to_attack`.
- **Hallazgos al meter al grupo (las pruebas de pilotos los destaparon):**
  - Atacar también abría diálogos. Con Xólotl al lado, el piloto se quedaba atrapado en su diálogo y el mundo se congelaba. Ahora atacar solo habla en calma.
  - Un empujón podía sacar al héroe por una salida. Ahora solo se sale caminando a propósito.
  - El piloto de pelea podía caminar hacia una salida si un enemigo estaba junto a la puerta. Ahora la evita.
  - El lugar de formación podía caer dentro de un muro.
  - Dos pruebas daban por hecho un estado frágil: la vida tras subir de nivel y la posición de Xólotl. Se hicieron robustas.
- **Pendiente:** el cambio de líder, la derrota del grupo y el HUD de grupo son del 046; el arte y las habilidades de los otros compañeros, del 047.
- **Capturas:** `docs/capturas/045-xolotl-en-combate.png` y `045-xolotl-sigue.png`.
- 252 pruebas en verde; clippy limpio.
