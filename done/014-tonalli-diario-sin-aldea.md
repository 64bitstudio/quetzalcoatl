# 014 — El Tonalli del día ignora las mejoras de la aldea

## Objetivo
La partida diaria usa la misma semilla para todos, pero las mejoras de la aldea (3 puertas, más Códices, más duales, +1 vida, revivir extra de Xólotl, armas y atavíos) hacían que no todos jugaran la misma partida. Decisión del PO del 2026-11-30, sobre el hallazgo 7 de QA en `docs/PENDIENTES.md`: la diaria ignora la aldea para que los récords se puedan comparar. Viene de la HU-10 de `docs/definiciones/roguelite-mictlan.md`.

## Criterios de aceptación (TDD)
- En el Tonalli del día no aplica ninguna mejora de la aldea (prueba).
- En la partida normal todo sigue igual.
- Tamoanchan avisa que la diaria es sin mejoras.

## Hecho
- `Village::for_run(habitantes, daily)` devuelve una aldea vacía en la diaria. `Game::run_village()` la usa en todo lo que afecta la partida:
  - opciones de sala (3 puertas, más Códices) en `descent.rs`;
  - revivir extra de Xólotl;
  - sesgo a duales en `choice.rs`;
  - vida extra en `Game::stats`;
  - arma y atavíos guardados en `saved_equip`. `new_run` los vuelve a poner después de marcar la diaria, así que en ella siempre se usan los de Quetzal.
- La interfaz de Tamoanchan (aldea, habitantes, selector de atavíos) sigue usando `village()`.
- El texto del Tonalli del día en Tamoanchan dice "Misma semilla para todos y sin mejoras de la aldea".
- **Pruebas:** `daily_run_ignores_the_village`, con la aldea completa (normal: 3 puertas, +1 vida, +1 revivir; diaria: nada, y solo el arma de Quetzal). `cargo test` 111/111 y `clippy` estricto limpio.
- **Docs:** ARQUITECTURA (sección del Tonalli) y PENDIENTES (decisión registrada).
