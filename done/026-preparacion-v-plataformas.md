# 026 — Preparación: etiqueta v-plataformas y limpieza

## Objetivo
`docs/definiciones/rpg-cenital.md`. H0. Etiquetar el último estado del plataformas, cerrar el ticket 013 como obsoleto (P4) y marcar obsoletos los pendientes que solo aplicaban al plataformas (P6).

## Criterios de aceptación (TDD)
- Existe la etiqueta git `v-plataformas` en el commit de main previo al pivote y está en el remoto.
- El ticket 013 está en `done/` con la nota de obsoleto por decisión P4 del PO.
- `docs/PENDIENTES.md` separa lo obsoleto (plataformas) de lo vigente.
- README y ARQUITECTURA indican que el juego está en transición a RPG cenital.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Etiqueta `v-plataformas`:** anotada sobre `b42f717`, el último commit de main con el juego de plataformas (PR #28), y publicada en el remoto. Se comprobó con `git ls-remote --tags origin`.
- **Ticket 013:** cerrado y movido a `done/` como obsoleto por la decisión P4. Su sección Hecho explica qué se cumplió y qué no.
- **`docs/PENDIENTES.md`:** tiene una sección nueva "Vigente tras el pivote" que reubica en sus tickets nuevos el tianguis, Mictecacíhuatl, el audio, el balance de dones y la narrativa. Lo que solo aplicaba al plataformas (alcance diferido del roguelite, juego y balance del 013) quedó en "Obsoleto por el pivote", sin borrarse.
- **README y `docs/ARQUITECTURA.md`:** avisan la transición y remiten a la definición y a la etiqueta. `roguelite-mictlan.md` quedó marcada como sustituida en el PR #29.
- Sin cambios de código. 134 pruebas en verde; clippy limpio.
