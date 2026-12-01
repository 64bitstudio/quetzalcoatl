# 068 — Guardado v3 del mundo abierto (rompe compatibilidad)

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D9. **Cambio que rompe compatibilidad con VoBo dedicado del PO (2026-12-01, regla 9).** El guardado guarda semilla, era y año, trozos explorados (mapa de bits), diferencias del mundo y la aventura. Las aventuras v2 no se migran: se respaldan una vez como `.v2.bak`.

## Criterios de aceptación (TDD)
- Guardar y cargar devuelve el mismo estado (prueba de ida y vuelta).
- Una ranura v2 se respalda como `.v2.bak` y la ranura queda libre, sin borrar el respaldo (prueba).
- `docs/BASE_DE_DATOS.md` documenta el formato v3.
- Pruebas y clippy en verde.
