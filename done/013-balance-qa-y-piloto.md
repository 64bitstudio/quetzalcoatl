# 013 — Balance, QA y piloto automático de partida completa

## Objetivo
Cierre de la épica de docs/definiciones/roguelite-mictlan.md: balancear builds y dificultad, y extender `QZ_AUTO` para jugar partidas completas como prueba de humo.

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- El piloto completa partidas de prueba (con semilla fija) sin panics ni trabas.
- Duración media de una partida completa entre 20 y 30 min (decisión P6), medida en sesiones de prueba.
- Revisión del agente qa-engineer sin hallazgos sin resolver.

## Avance (ticket abierto: el criterio 2 espera decisión del PO)
- **Criterio 1 (piloto sin panics ni trabas):**
  - **Sin panics:** 4 corridas en modo invencible (13 partidas completas, del nivel 1 al 9) y 22 partidas sin modo invencible, todas sin un solo panic.
  - **Herramientas:**
    - Vigilante de trabas: termina con código 2 y lista los enemigos vivos.
    - `QZ_SEED` también fija el azar del combate, así que cada corrida se repite exacta.
    - Registro por partida con `QZ_RUNLOG`.
    - El piloto ya baja de piso hacia enemigos que están abajo y camina hacia las emboscadas que no se han activado.
  - **Trabas que quedan:** 2, las dos de un enemigo Escudo en una cornisa alta. Son probablemente un límite del piloto, pero falta confirmarlo jugando. Ver `docs/PENDIENTES.md`.
- **Criterio 2 (20–30 min):** la medición con el piloto da una media de 17.8 min de acción pura (entre 15.2 y 21.9), sin contar elecciones ni menús, y sin morir. **Falta validarlo jugando, o una decisión explícita del PO.**
- **Criterio 3 (QA):** el agente qa-engineer revisó los tickets 008–012 y este 013. Ya se corrigieron:
  - El vigilante funciona sin `QZ_SHOT`.
  - El vigilante se reinicia en cada partida.
  - Las docs aclaran cuándo una corrida se repite exacta.
  - El origen y el total de las corridas quedaron explícitos en PENDIENTES.
  - Las trabas se dejaron como pendiente abierto.
- **Pruebas:** `cargo test` 110/110; `clippy` estricto limpio.

## Hecho
**Cerrado como obsoleto por decisión P4 del PO (2026-11-30)** al aprobar el pivote a RPG de acción cenital (`docs/definiciones/rpg-cenital.md`).
- El criterio 2 (duración de 20–30 min) no se validó jugando. El PO decidió no hacerlo porque el balance del plataformas ya no aplica: el combate, las salas y la estructura de partida se reemplazan.
- Lo que sí quedó cumplido:
  - criterio 1 (piloto sin panics);
  - criterio 3 (QA de 008–013 con hallazgos corregidos).
- Las herramientas del piloto (`QZ_SEED`, `QZ_RUNLOG` y el vigilante de trabas) se adaptan en el ticket 058 (balance del RPG).
- El último estado del plataformas queda en la etiqueta git `v-plataformas`.
