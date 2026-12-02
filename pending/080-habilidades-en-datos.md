# 080 — Habilidades en datos, indicadores y barra

## Objetivo
`docs/definiciones/combate-mouse-y-build.md`, HU-3 y D4. `assets/datos/habilidades.ron` con tipo, alcance, enfriamiento, costo y efectos (daño, aturdir, ralentizar, empujar, curar, someter). Mantener la tecla muestra el indicador y soltarla lanza hacia el cursor (P1). Barra Q W E R D F 1 2 con enfriamientos. Los dones de los dioses modifican habilidades en las mazmorras (P6).

## Criterios de aceptación (TDD)
- Cada tipo de habilidad (proyectil, cono, área, embestida, objetivo, mejora propia) hace lo suyo (pruebas).
- En enfriamiento o sin tonalli no sale, y la barra lo muestra (prueba).
- Someter deja rendido a un humano, nunca muerto (prueba).
- Un don modifica la habilidad que dice dentro de la mazmorra y no fuera (prueba).
- Pruebas y clippy en verde.
