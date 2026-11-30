# 012 — Pase de identidad visual de códice

## Objetivo
Paleta de códice, UI, marcos e íconos, y numerales mexicas opcionales (HU-12 de docs/definiciones/roguelite-mictlan.md). Requiere resolver antes P7 (plataforma y soporte de control).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Paleta de códice aplicada a UI, marcos e íconos.
- Opción para mostrar números en numerales mexicas (puntos y barras) o arábigos; test del convertidor.
- Ninguna pantalla conserva el esquema cielo azul + pasto verde.
- P7 resuelta; si entra gamepad, todos los menús se pueden usar con control.

## Hecho
- `src/codice.rs`: **paleta de códice** (rojo, ocre, turquesa, negro de humo, hueso y amate). `frame` dibuja los marcos con banda roja, filete y grecas escalonadas turquesa. `ui::panel` y `ui::bar` ya la usan, así que todos los paneles (título, Tamoanchan, Resumen, elecciones) quedaron con marco de códice.
- **Numerales vigesimales:** `to_glyphs` y `draw_glyphs` (bolsa = 8000, pluma = 400, bandera = 20, barra = 5, punto = 1).
  - La tecla N en Tamoanchan cambia `opciones.numerales`. `draw_count` los usa en los huesos del HUD y del refugio, y en las bajas y el combo del Resumen.
  - Pruebas: conversión, ida y vuelta hasta 20 000, y que las unidades nunca pasen de 19.
- **Sin cielo azul ni pasto verde:** el cielo de la selva (título y prólogo) es ahora un amanecer color amate, y el pasto, las nubes, los montes y las hojas van en ocre y turquesa. En la revisión visual, la línea del suelo de Tamoanchan todavía era verde brillante y se cambió a ocre. El texto del título todavía contaba la historia vieja y se reescribió con la premisa del Mictlán.
- **P7:** resuelta el 2026-11-29: v1 es solo con teclado, así que el gamepad no entra.
- **Revisión visual:** capturas del título, Tamoanchan, la aldea con numerales (427 se ve como pluma, bandera, barra y dos puntos) y el Resumen.
- **Nota cultural para el PO** (en PENDIENTES): el ticket pide barras y puntos, que es la forma maya. Las fuentes del centro de México suelen usar solo puntos.
