# 007 — Tamoanchan: aldea que crece, NPCs y diálogos

## Objetivo
Refugio entre partidas (HU-5, HU-6, HU-7 de docs/definiciones/roguelite-mictlan.md). Huesos: se conserva el 50% al morir (decisión P2). Desbloqueos horizontales según la regla de horizontalidad. Requiere resolver antes P8 (autoría y tono de la narrativa).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Resumen de partida al morir (nivel, tiempo, bajas, combo máximo, huesos) y regreso a Tamoanchan.
- Test: al morir se conserva el 50% de los huesos de la partida (redondeo definido).
- Crear habitantes cuesta huesos y desbloquea opciones horizontales; test que ningún desbloqueo supera el tope de poder permanente.
- Sistema de diálogos con condiciones (nivel alcanzado, jefe visto, muertes, Códice encontrado); test de selección de diálogo.
- La aldea cambia visualmente al crecer.
