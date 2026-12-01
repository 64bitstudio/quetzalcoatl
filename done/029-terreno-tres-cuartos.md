# 029 — Terreno 3/4: tapas, caras frontales y suelos

## Objetivo
`docs/definiciones/rpg-cenital.md`. H1, D1/D8. Adaptar `terrain` al autotiling de tapas en vista cenital, caras frontales de muros por bioma, suelos con variación; luz y paralaje adaptados.

## Criterios de aceptación (TDD)
- Prueba: cada muro con suelo debajo dibuja su cara frontal; sin cara cuando hay muro debajo.
- Prueba: la variación de suelo no repite el mismo patrón en vecinos (como `no_repeat`).
- Horneado por zona dentro del presupuesto de rendimiento (≤ 60 ms en transición, 60 fps sostenidos).
- Capturas de un bioma de prueba y de la superficie.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Nuevo módulo `src/rpg/ground.rs`:** terreno 3/4 horneado en trozos de 8×8 tiles a 32 px de arte por tile.
  - **Muros:** la tapa es roca natural del bioma. La cara frontal solo aparece en la fila de muro que tiene suelo debajo. Lleva labrado o roca según el bioma, ceja de luz y base oscura. Tienen bordes irregulares, esquinas redondeadas, contorno con luz y brillo de borde.
  - **Suelo:** losas o tierra continuas, con 4 variantes de detalle (lisa, grieta, piedritas, mata) y sombra de contacto al pie de los muros.
  - **Abismo y agua:** el abismo tiene acantilado en su borde de arriba y el agua, orilla. El brillo del agua se anima encima.
- **Biomas:** la cabecera `bioma:` de cada zona elige la paleta.
  - `superficie`: plaza de losas, muros labrados con pasto encima.
  - `mictlan1`: tierra oscura, roca rojiza y agua de sangre.
- **Luz y paralaje adaptados:**
  - El bucle cenital usa el `LightMap` del rediseño, con el ambiente del bioma, el aura del héroe y el brillo de las salidas.
  - Fuera del mapa se ve el fondo del bioma con neblina en paralaje.
- **Rendimiento:** `Ground::step` hornea con un presupuesto de 8 ms por cuadro, primero lo visible. El fundido de entrada espera a que el terreno visible esté listo.
  - **Medición con el registro de depuración:** 60 fps de media; peor horneado en un cuadro, 11.6 ms; peor cuadro al cruzar de zona, 27 ms. El criterio era ≤ 60 ms.
- **Pruebas nuevas:**
  - `walls_with_floor_below_show_their_face`: clasifica las partes y revisa en el horneado que la cara salga con la rampa de cara y la tapa no.
  - `floor_details_never_repeat_their_left_or_upper_neighbor`: además se usan las 4 variantes.
  - `baking_a_chunk_fits_the_frame_budget`: un trozo tarda menos de 60 ms en el perfil de pruebas.
- **Ajuste visual en la revisión de capturas:** en `mictlan1` el suelo era muy ruidoso y la tapa de los muros se confundía con él. Ahora el suelo tiene manchas grandes de dos tonos y la tapa es más clara.
- **Capturas:** `docs/capturas/029-mictlan1.png`, `029-mictlan1-luz.png` y `029-superficie.png`.
- **Pendiente (otros tickets):** pilares y vasijas siguen siendo provisionales (llegan con las zonas reales, 031/041). El héroe llega en el 030.
- 154 pruebas en verde; clippy limpio.
