# 011 — Tonalli del día y Cinco Soles

## Objetivo
Partida diaria con semilla del calendario de 260 días (correlación GMT 584283) y dificultades temáticas tras la primera victoria (HU-10, HU-11 de docs/definiciones/roguelite-mictlan.md). Récord solo local (decisión P3).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Test del calendario contra fechas de referencia conocidas del tonalpohualli.
- Misma fecha → misma semilla y mismo modificador del signo.
- Un intento oficial por día; récord local guardado y línea de resultado copiable.
- Soles 2–5 se desbloquean en orden y sus modificadores se acumulan.

## Hecho
- `src/calendar.rs`: **tonalpohualli** con correlación GMT 584283 y el día en UTC−6. El tonalli se calcula con `Tonalli::of(jdn)`.
  - Pruebas contra fechas de referencia: 2012-12-21 = 4 Xóchitl y 1521-08-23 = 1 Cóatl, más el ciclo de 260 días y el día de hoy.
- **Semilla y modificador:** `daily_seed` y los **20 modificadores** (`DayMod`), uno por signo. Prueba: la misma fecha da la misma semilla y el mismo modificador.
- **Intento oficial:** solo uno por día (`RecordDiario::next_is_official`). Se marca y se guarda **al empezar**, así que cerrar el juego no lo repite (hallazgo de QA, arreglo de QA que entró con el PR #13 del 012). Los récords oficial y de práctica se guardan por separado (prueba `one_official_attempt_per_day`).
- **Línea de resultado:** `result_line`. En el Resumen, la tecla C la copia al portapapeles y también se imprime en la terminal.
- **Cinco Soles:** `SUNS` y `sun_mods` acumulan sus modificadores: enemigos más agresivos, viento, meteoros e inundaciones. `max_sun` desbloquea los Soles en orden (prueba de que no se desborda con un guardado manipulado; arreglo de QA en el PR del 012). Se elige en Tamoanchan con izquierda y derecha. La partida diaria siempre es Sol 1.
- **HUD:** arriba al centro, bajo el nombre de la sala, se muestra el Sol (desde el 2) y el signo del día en la partida diaria, con "(PRÁCTICA)" si no es el intento oficial.
- **Pruebas:** 7 en `calendar` y las de `meta` actualizadas (los guardados viejos cargan con Sol 1).
- **Revisión visual:** escena `diario` (13 Malinalli el 2026-11-30) y el Resumen.
- **Decisión pendiente para el PO** (hallazgo 7 de QA, en PENDIENTES): ¿la partida diaria ignora las mejoras de la aldea para que todos jueguen igual? ¿Cómo se define "mejor resultado"?
