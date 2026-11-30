# 020 — Biomas 4 a 6

## Objetivo
HU-4 de `docs/definiciones/rediseno-visual.md`. Nivel 4, viento de obsidiana: propuesta 2, noche con nubes y cráneos flotando. Nivel 5, donde ondean las banderas: propuestas 2 y 6, banderas de amate. Nivel 6, lugar de las flechas: propuesta 4, fortaleza de piedra.

## Criterios de aceptación (TDD)
- Captura de cada nivel que corresponda a su fila de la tabla.
- Luces y partículas propias de cada bioma.
- Pruebas existentes en verde.

## Hecho
- **Nivel 4, Viento de obsidiana (moodboard 2):**
  - Cielo nocturno azul con estrellas.
  - Mar de nubes al fondo; sustituye a los arcos de roca.
  - **Cráneos que flotan** y se mecen entre las nubes (`draw_sky_fx`, zona 7).
  - Ráfagas de viento y polvo de obsidiana.
  - Ambiente azulado.
- **Nivel 5, Donde ondean las banderas (moodboard 2 + 6):**
  - Cielo de atardecer violeta a naranja.
  - **Dos pirámides con el portal encendido** en el cielo fijo, detrás de los estandartes. Primero se pusieron en la capa lejana, pero quedaban tapadas por el piso.
  - Llanura con pasto seco en vez del ajedrezado.
  - Braseros nuevos que iluminan.
  - Papel de amate y ceniza que caen revoloteando.
- **Nivel 6, Lugar de las flechas (moodboard 4):**
  - Piedra gris azulada.
  - Muralla de sillares con **pilares de cráneos apilados**.
  - Antorchas de fuego frío (azul) que iluminan.
  - Polvo flotando en la luz.
- **Luces y ambiente:** `deco_light` suma los braseros y las antorchas; `light::ambient` tiene tinte para los niveles 4–6. Las pruebas cubren ambos.
- **Rendimiento con el piloto:** 60 fps de media en los tres niveles; peor cuadro de 20–28 ms.
- **Capturas** en `docs/capturas/020-nivel{4,5,6}.png`.
- 128 pruebas en verde; clippy limpio.
