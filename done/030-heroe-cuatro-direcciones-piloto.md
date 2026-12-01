# 030 — Héroe en 4 direcciones (piloto de arte R1)

## Objetivo
`docs/definiciones/rpg-cenital.md`. H1, D8, riesgo R1. Guerrero serpiente en 4 direcciones con quieto, caminar, atacar ×3, esquivar, daño y caer. Revisión del PO antes de producir el resto del arte.

## Criterios de aceptación (TDD)
- Prueba: las 4 direcciones × animaciones generan sprites distintos y no vacíos.
- Prueba: los 64 atavíos siguen viéndose distintos en vista cenital.
- Hoja de capturas del héroe en todas las direcciones.
- Revisión del PO del piloto anotada en el ticket (o en PENDIENTES si se continúa por instrucción de seguir).
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Nuevo módulo `src/rpg/hero_art.rs`:** guerrero serpiente en 4 direcciones.
  - **De lado:** reutiliza el personaje articulado del plataformas. La caminata es su carrera con menos inclinación y la izquierda es el espejo.
  - **De frente y de espaldas:** vistas nuevas con las mismas piezas y paletas.
    - De frente: cabeza de serpiente con dos ojos de reptil, labio dorado, colmillos y orejeras.
    - De espaldas: nuca con cresta de púas.
    - En ambas: penacho en abanico, capa (asoma por los costados de frente y cubre la espalda de espaldas) y el arma sagrada.
    - Por tocado: el de Viento lleva sombrero cónico y máscara de pico, Fuego el cuerno de la xiuhcóatl, Jade placas en el hocico.
- **Animaciones por dirección:**
  - quieto (4);
  - caminar (4 de frente/espaldas, 6 de lado);
  - 3 golpes del combo (2 cuadros de frente/espaldas, 3 de lado);
  - esquivar, daño y caer.
- **En el juego:** el héroe camina con su animación según hacia dónde mira y usa la pose de caída al caer a un abismo. `QZ_EQUIP` acepta un set o `cabeza,capa,arma`.
- **Pruebas nuevas:**
  - `every_direction_and_animation_has_distinct_non_empty_frames`: ningún cuadro vacío ni repetido entre direcciones y animaciones. Atrapó dos cuadros de caminata iguales, ya corregidos.
  - `all_64_outfits_look_different_from_the_front_and_from_behind`.
  - `the_front_view_shows_a_serpent_face_and_the_back_view_does_not`.
  - `the_feet_rest_on_the_anchor`.
  - Sigue en verde la de los 64 atavíos de lado.
- **Capturas:**
  - Hojas por dirección: `docs/capturas/030-hoja-frente.png`, `030-hoja-espaldas.png` y `030-hoja-lado.png`.
  - Los 4 sets de frente y espaldas: `030-atavios.png`.
  - En juego: `030-en-juego.png`.
- **Ajuste en la revisión de capturas:** las dos colas largas del penacho de quetzal se veían como el ala de un sombrero. Ahora caen detrás de los hombros.
- **Revisión del PO (riesgo R1):** el piloto de arte es el héroe más Tamoanchan (ticket 031). Se pide la revisión al terminar el 031, con las capturas de los dos.
- 158 pruebas en verde; clippy limpio.
