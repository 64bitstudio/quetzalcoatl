# 026 — Preparación: etiqueta v-plataformas y limpieza

## Objetivo
`docs/definiciones/rpg-cenital.md`. H0. Etiquetar el último estado del plataformas, cerrar el ticket 013 como obsoleto (P4) y marcar obsoletos los pendientes que solo aplicaban al plataformas (P6).

## Criterios de aceptación (TDD)
- Existe la etiqueta git `v-plataformas` en el commit de main previo al pivote y está en el remoto.
- El ticket 013 está en `done/` con la nota de obsoleto por decisión P4 del PO.
- `docs/PENDIENTES.md` separa lo obsoleto (plataformas) de lo vigente.
- README y ARQUITECTURA indican que el juego está en transición a RPG cenital.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
