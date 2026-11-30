# 006 — Migración de sistemas actuales (decisión P1)

## Objetivo
Aplicar la decisión P1 del PO en docs/definiciones/roguelite-mictlan.md: armas → Armas sagradas elegidas en Tamoanchan; cabeza/capa → atavíos cosméticos y penacho que cambia de color con el dios dominante; retirar árbol de habilidades y XP; reaprovechar el nivel lineal. Requiere resolver antes P9 (forma del tutorial).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- El árbol de habilidades y la XP ya no existen en código ni UI; las pruebas relacionadas se reescriben o retiran de forma explícita (no se deshabilitan en silencio).
- Las 4 armas se eligen antes de la partida y conservan su comportamiento actual.
- Cabeza y capa son solo cosméticas (test: no cambian `Stats`).
- P9 resuelta y aplicada (prólogo jugable o tutorial en Tamoanchan).
