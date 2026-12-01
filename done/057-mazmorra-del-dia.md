# 057 — Mazmorra del día (Tonalli)

## Objetivo
`docs/definiciones/rpg-cenital.md`. H7, P2. Mazmorra opcional con la semilla del calendario, desde el acto 2, sin afectar la historia.

## Criterios de aceptación (TDD)
- Prueba: misma fecha, misma mazmorra para todos.
- Prueba: no modifica banderas de historia.
- Récord local del día.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Entrada:** el tonalpouhqui, lector del libro de los días.
  - Es un habitante nuevo (`k`) en Tamoanchan, con retrato.
  - Antes del acto 2 dice que aún no es tiempo (`tk0`). Desde el acto 2 ofrece bajar por el camino de hoy (`tk1`, efecto `Tonalli`).
- **La mazmorra:**
  - `delve::daily_dungeon(jdn)` sale solo de la fecha (`calendar::daily_seed`). No depende de la semilla de la partida ni de sus visitas.
  - El nivel recorre los 9 según el día.
  - El aviso dice el día: "Tonalli del día, 7 Ehécatl: nivel…".
- **Sin efecto en la historia:**
  - no cuenta visitas;
  - vencer al guardián no supera el nivel ni dispara escenas;
  - las misiones no avanzan dentro (`World::in_daily`).
- **Récord local del día:** intentos y mejor tiempo por fecha. Se guarda (`Partida::mazmorra_del_dia`), sale en la pestaña Estado y se anuncia al vencer al guardián.
- **Pruebas:**
  - `the_same_date_gives_the_same_dungeon_to_everyone`: otra semilla y otras visitas dan la misma mazmorra; otro día, otra;
  - `the_daily_dungeon_never_touches_the_story_and_keeps_the_record`: con el piloto vence al guardián del nivel 6 del día a mitad del acto 2, y comprueba que banderas, misiones, niveles y escenas no cambian, y que el récord se guarda.
- **Fuera de alcance (explícito):** los modificadores de los 20 signos del Tonalli del plataformas no se aplican (anotado en `docs/PENDIENTES.md`).
- **Captura:** `docs/capturas/057-tonalpouhqui.png`.
- 306 pruebas en verde; clippy limpio.
