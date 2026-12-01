# 068 — Guardado v3 del mundo abierto (rompe compatibilidad)

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D9. **Cambio que rompe compatibilidad con VoBo dedicado del PO (2026-12-01, regla 9).** El guardado guarda semilla, era y año, trozos explorados (mapa de bits), diferencias del mundo y la aventura. Las aventuras v2 no se migran: se respaldan una vez como `.v2.bak`.

## Criterios de aceptación (TDD)
- Guardar y cargar devuelve el mismo estado (prueba de ida y vuelta).
- Una ranura v2 se respalda como `.v2.bak` y la ranura queda libre, sin borrar el respaldo (prueba).
- `docs/BASE_DE_DATOS.md` documenta el formato v3.
- Pruebas y clippy en verde.

## Hecho
- **Guardado v3** (`src/rpg/save.rs`, `VERSION = 3`). Agrega:
  - la semilla del mundo;
  - la era y el año;
  - lo explorado, comprimido y en hexadecimal;
  - los cambios del jugador al mundo;
  - la posición del héroe en el mundo abierto. Si se guardó dentro de una mazmorra, es el punto al que se vuelve.
- **Rompe compatibilidad, con el VoBo dedicado del PO del 2026-12-01 (regla 9).** Una ranura v2 se renombra a `rpg-N.v2.bak` una sola vez y la ranura queda libre. El respaldo no se borra ni lo toca una partida nueva. Está comprobado en el juego real: una ranura v2 quedó como `rpg-1.v2.bak` y la nueva se guardó como v3.
- **Lo explorado pasa al `World`:** se marca al caminar en el mundo abierto y se guarda; la interfaz solo lo lee. `Explorado::a_hex`/`de_hex` hacen la conversión; `Suelo::de_nombre` sirve para leer los cambios.
- **Reaparecer al caer** en el mundo abierto conserva el mismo mundo, con Tenoch y los cambios. Antes, `load_zone("mundo")` habría creado uno nuevo; lo encontré revisando el flujo, no lo reportó ninguna prueba.
- **Pruebas: 231 en verde** (3 nuevas, 2 ampliadas) y clippy limpio:
  - un v2 se respalda una vez, la ranura queda libre y la partida nueva no toca el respaldo;
  - un v3 va y vuelve con todos sus campos;
  - el `World` guarda y recupera la semilla, lo explorado, un cambio al mundo y el año;
  - caer en el mundo abierto conserva a los habitantes;
  - lo explorado va y vuelve en hexadecimal.
- **Documentación:** `docs/BASE_DE_DATOS.md` describe el formato v3 y el respaldo de las v2.
