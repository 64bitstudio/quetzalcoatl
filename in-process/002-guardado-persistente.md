# 002 — Guardado persistente versionado

## Objetivo
Implementar `meta.rs` con `SaveData` en JSON versionado (serde + serde_json + dirs) en el directorio de datos del usuario (HU-13 y decisión técnica 5 de docs/definiciones/roguelite-mictlan.md).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Test de ida y vuelta: serializar y deserializar `SaveData` conserva todos los campos.
- Archivo dañado o de versión desconocida: se respalda como `.bak`, se crea uno nuevo y se informa al jugador (test con archivo corrupto).
- Se guarda al volver a Tamoanchan y al salir del juego.
