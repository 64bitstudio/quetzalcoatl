# 017 — Kit de estilo y mapa de luz

## Objetivo
Base de HU-3 a HU-6 de `docs/definiciones/rediseno-visual.md` (D3 y D5): rampas de 6 tonos, contorno selectivo, brillo de borde y texturas de ruido en `canvas.rs`. Además, un mapa de luz con color que sustituye a la textura fija `darkness`.

## Criterios de aceptación (TDD)
- `Ramp6` con pruebas: tonos ordenados por luminancia, sombras frías y luces cálidas.
- Prueba del contorno: todo píxel opaco que toca un transparente recibe el tono de contorno, más oscuro abajo y a la derecha.
- El mapa de luz acumula luces de color con mezcla aditiva y se multiplica sobre el mundo antes del HUD; lava, antorchas, proyectiles y el aura del jugador emiten luz.
- 60 fps sostenidos con el piloto automático (medido).

## Hecho
- **Kit de estilo en `canvas.rs`:**
  - `Ramp6::of/hex6` con `ramp4()` para las primitivas existentes y `shade6`.
  - `outline_lit`, `rim` y `grain`.
  - Pruebas: `ramp6_goes_from_dark_to_bright_with_cool_shadows_and_warm_lights` (7 colores base, luminancia ascendente, sombras frías y luces cálidas medidas en proporción de color), `lit_outline_wraps_the_shape_darker_on_the_shadow_side` y `rim_light_only_touches_the_exposed_edge`.
  - Los elementos del kit que aún no se usan fuera de sus pruebas llevan `#[allow(dead_code)]` con una nota: los consumen los tickets 018–024, y ahí se quita.
- **Mapa de luz en `light.rs`:**
  - Render target de 384×216 con materiales GLSL aditivo y multiplicativo al doble.
  - `gather_lights` aporta el aura de Quetzalcóatl, los proyectiles por tipo (fuego, viento, cráneo, obsidiana, ola, lluvia) y las recompensas.
  - **Sustituye a la textura de oscuridad:** se quitaron `hazards::draw_darkness`, `biomes::darkness` y `Scenery::darkness`. El nivel 8 usa ambiente casi negro con aura de radio 78.
  - Pruebas: `neutral_ambient_leaves_the_scene_untouched`, `a_light_brightens_and_tints` y `falloff_is_stepped_and_never_grows_outward`.
- **Error encontrado con las capturas:** el mapa salía invertido en vertical; en el nivel 8 la luz quedaba lejos del personaje. Se corrigió con `flip_y` al componer. Ninguna prueba lo hubiera detectado.
- **Rendimiento:** la salida de depuración ahora reporta `fps_medio` y `peor_cuadro`. Con el piloto peleando 1 800 cuadros:
  - Nivel 2: 60.0 fps de media, peor cuadro de 22.8 ms.
  - Nivel 8: 60.0 fps de media, peor cuadro de 25.0 ms.
  - Los picos aislados vienen de los cambios de sala y del caché de sprites.
- Documentación: `ARQUITECTURA.md` (luz y kit), `COMPONENTES.md` (oscuridad) y `README.md` (línea de rendimiento).
- 122 pruebas en verde; clippy limpio.
