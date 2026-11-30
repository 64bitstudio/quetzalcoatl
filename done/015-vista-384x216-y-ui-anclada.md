# 015 — Vista 384×216 y UI anclada

## Objetivo
HU-1 de `docs/definiciones/rediseno-visual.md` (decisión D1): ver un 20% más de nivel. El render target pasa a 768×432 y la vista lógica a 384×216, a 2 píxeles de arte por unidad. La física no cambia y la UI deja de usar coordenadas mágicas.

## Criterios de aceptación (TDD)
- `VW=384`, `VH=216`, `RW=768`, `RH=432`; `TS`, `PW` y `PH` sin cambio.
- Prueba: la cámara nunca muestra fuera del mapa en salas más angostas o más bajas que la vista (las centra).
  - *Ajuste al implementar:* las salas miden 12 bloques (192 px), menos que los 216 de la vista, así que no se puede evitar ver por encima del mapa. La cámara alinea la sala al piso y el excedente queda arriba (fondo del bioma); nunca se ve bajo el suelo ni más allá de las paredes.
- Capturas de título, Tamoanchan, puertas, bendiciones, HUD en combate y resumen sin elementos cortados ni amontonados.
- Las 111 pruebas existentes en verde sin tocarlas, y clippy limpio.

## Hecho
- `art.rs`: `VW=384`, `VH=216`, `RW=768`, `RH=432`. `TS`, `PW` y `PH` no cambian.
- `run::clamp_cam` (función pura) sustituye los `clamp` sueltos de `update_camera`, `run.rs` y `descent.rs`. Antes había un riesgo de pánico: `f32::clamp` con mínimo mayor que el máximo en salas más chicas que la vista. Ahora centra las salas angostas y alinea al piso las bajas. Prueba: `camera_never_shows_below_the_floor_or_past_the_walls`.
- `render::fit_scale`: con la ventana por defecto de 1280×720, la escala entera (1×) dejaba el juego en un recuadro chico con 40% de borde negro. Ahora usa la escala fraccionaria cuando la entera desperdicia más del 20%, y la entera en pantalla completa 1920×1080 (2×). Prueba: `the_game_fills_the_window`.
- Las capas fijas del cielo (pintadas para 320×180) se estiran a la vista (`scenery::static_size`) y la textura de oscuridad del nivel 8 se genera al tamaño nuevo.
- UI: el título y el refugio se reacomodaron a la vista más ancha (el panel del refugio quedó anclado a la derecha y el piso lo acompaña). Las coordenadas de depuración de `main.rs` usan `VW/VH`. El resto de las pantallas ya se centraba con `VW/VH`; se revisó con capturas.
- Nuevo `tools/capturas.sh` (D7): toma las 23 escenas con semilla fija y un guardado temporal. Documentado en `docs/README.md`; `docs/ARQUITECTURA.md` está actualizado.
- 113 pruebas en verde (111 existentes sin tocar más 2 nuevas) y clippy limpio.
- Hallazgo (no es regresión): en la escena `jefe3` se encimaban dos letreros de nivel ("Nivel 3…" y "Nivel 1…") porque la escena de depuración salta directo al nivel 3. Se revisa en el ticket 025 (pantallas).
