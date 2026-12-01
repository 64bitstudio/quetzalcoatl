# 046 — Cambio de líder, caída y HUD de grupo

## Objetivo
`docs/definiciones/rpg-cenital.md`. H5, HU-5. Tecla de cambio, caída y levantada tras el combate, derrota solo si cae todo el grupo.

## Criterios de aceptación (TDD)
- Prueba: el cambio de líder pasa el control y la cámara.
- Prueba: si cae el líder y queda alguien, el control pasa a ese miembro.
- Prueba: derrota solo con todo el grupo caído.
- HUD de grupo legible; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Mando del grupo:**
  - `World::leader` dice quién lleva el control y Q lo pasa al siguiente miembro en pie (`switch_leader`).
  - El compañero al mando se mueve con la entrada y golpea lo que tenga enfrente (`Ally::control`). También cruza las salidas.
  - La cámara sigue al líder (`leader_center`).
  - Mientras tanto, Quetzalcóatl usa su propia IA (`hero_follow_input`): pelea con el piloto si hay enemigos cerca y, si no, sigue al líder por A*.
- **Caída:**
  - Si Quetzalcóatl cae y queda alguien en pie, queda echado (`hero_down`) y el mando pasa a ese compañero.
  - Si cae el compañero al mando, el mando vuelve a Quetzalcóatl o a otro en pie.
  - Derrota solo con todo el grupo caído.
  - Al terminar el combate todos se levantan con 30% de vida.
  - Tras la derrota, el grupo reaparece completo.
- **Enemigos:** cada uno va por el miembro en pie más cercano. Las flechas también dañan a los compañeros.
- **HUD de grupo:**
  - Abajo a la izquierda: nombre, vida o "caído", `>` en el líder y la ayuda "Q: cambiar  G: orden".
  - Un triángulo dorado marca en el mundo al compañero al mando.
- **Pruebas:**
  - `switching_leader_hands_over_control_and_camera`
  - `if_the_leader_falls_control_passes_to_a_standing_member` (incluye la derrota con todo el grupo caído)
  - `a_fallen_companion_at_the_helm_returns_control_to_the_hero`
  - `the_fallen_get_up_when_the_fight_ends`
  - `a_controlled_companion_walks_with_the_input_and_strikes_what_is_in_front`
- **Ajustes a pruebas existentes:** las dos pruebas de muerte (`dying_keeps_…` y renacer «solo una vez») ahora derriban a todo el grupo, porque con Xólotl en pie ya no es derrota. Es la regla nueva, no un debilitamiento.
- **Hallazgo:** el piloto de pelea apuntaba a los pies de los enemigos voladores, pero el golpe se mide contra su cuerpo (más arriba). Debajo de Itzpapalotl fallaba para siempre. Ahora de cerca apunta al cuerpo.
- **Capturas:** `docs/capturas/046-xolotl-al-mando.png` y `046-heroe-caido.png`.
- 257 pruebas en verde; clippy limpio.
