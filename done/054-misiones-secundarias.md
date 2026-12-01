# 054 — Misiones secundarias

## Objetivo
`docs/definiciones/rpg-cenital.md`. H6, HU-8. 15–20 secundarias, 5 o más ramificadas.

## Criterios de aceptación (TDD)
- Conteo por prueba: 15–20 secundarias y ≥ 5 con ramas.
- Validador en verde.
- Cada secundaria se completa con el piloto o un guion de prueba.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **17 misiones secundarias, 7 con ramas** (borrador, resumen para el PO en `docs/historia/secundarias.md`).
  - Las dan Xólotl, Ehécatl, Cihuacóatl y tres habitantes nuevos: el viejo tolteca en Tollan, el tlaloque en Tlalocan y el sacerdote del fuego en Teotihuacan.
  - Piden de todo: visitar regiones, limpiar zonas, superar niveles, juntar y entregar objetos, y decidir.
- **Habitantes nuevos `q`, `l`, `y`:** figura del macehual con tinte propio, retratos y presencia en sus mapas.
- **Pruebas:**
  - `there_are_15_to_20_side_quests_and_at_least_5_branch` (conteo);
  - `every_side_quest_can_be_completed_by_every_branch`: un guion de prueba por misión y por cada rama (24 recorridos);
  - los validadores, en verde.
- **Hallazgo:** las pruebas de historia eran no deterministas. Sin la bandera `semilla`, la mazmorra se genera con el reloj, y una vez el piloto no venció a Mictlantecuhtli. Ahora fijan la semilla. La debilidad del piloto en algunas salas y una mejora de proceso quedaron en `docs/PENDIENTES.md`.
- **Capturas:** `docs/capturas/054-tlaloque.png` y `054-diario-con-secundarias.png`.
- 292 pruebas en verde; clippy limpio.
