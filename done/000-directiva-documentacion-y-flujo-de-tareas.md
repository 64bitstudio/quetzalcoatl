# 000 — Directiva de documentación y flujo de tareas

## Objetivo
Dejar explícito cómo trabaja este proyecto: tickets en `pending/` → `in-process/` → `done/`, 5 documentos vivos en `docs/`,
definiciones de cambios grandes en `docs/definiciones/`, rama por ticket → PR → merge. Sirve de ejemplo de ticket bien formado.

## Criterios de aceptación (TDD)
- Existen `pending/`, `in-process/`, `done/`, `docs/definiciones/` y los 5 documentos vivos (`README`, `ARQUITECTURA`, `BASE_DE_DATOS`, `API`, `COMPONENTES`).
- Cada ticket nuevo usa la plantilla `NNN-slug.md` con Objetivo y Criterios de aceptación; `## Hecho` se llena al cerrar.
- Decisión del PO (2026-11-29): **sin CI ni infra de Jenkins** por ahora. Criterio para fusionar: `cargo test` y
  `cargo clippy --all-targets -- -D warnings` en verde en local, con la salida pegada en el PR.
- Pendiente fuera de este proyecto: SonarQube bloqueado hasta que exista `SONARQUBE_CLI_TOKEN_VM`.

## Hecho
- Creados `pending/`, `in-process/`, `done/` (con `.gitkeep`), `docs/definiciones/` y los 5 documentos vivos (`docs/API.md` y `docs/BASE_DE_DATOS.md` marcados como N/A).
- Repo público `64bitstudio/quetzalcoatl` creado y fusionado vía PR #1 (sin commits directos a `main`).
- `cargo clippy --all-targets -- -D warnings` adoptado como gate: se corrigieron 9 avisos del código existente.
- Gate QA post-merge del PR #1: único aviso "no hay run de CI en main", **esperado por decisión explícita del PO** (sin CI ni infra de Jenkins por ahora).
- Pendientes fuera del proyecto: token `SONARQUBE_CLI_TOKEN_VM` para SonarQube, y conectar Jenkins (`bootstrap-project-branches.sh`) si el PO lo decide más adelante.
