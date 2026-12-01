# 076 — Balance y piloto del tramo

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`. Medir el tramo completo (prólogo + era) con el registro de partida y el piloto, ajustar el balance con datos y dejar la medición para la revisión del PO.

## Criterios de aceptación (TDD)
- El piloto recorre el tramo sin trabas con 3 semillas y queda el registro de duración.
- Los cambios de balance se justifican con mediciones; lo que no cumpla la meta se reporta al PO.
- Pruebas y clippy en verde.

## Hecho
- **Piloto del tramo completo** (`QZ_AUTO=tramo`, `World::auto_tramo`): prólogo, despertar y era hasta el Fuego Nuevo. Lo acompañan la línea `[tramo]` con la duración del registro de partida, un vigilante de trabas (código 2) y `QZ_LENTOS` para los cuadros lentos.
- **Recorre el tramo sin trabas con 3 semillas** (21, 7 y 1325): una prueba lo hace en modo dios y `medir_tramo` mide con y sin él. La medición está en `docs/mediciones/076-tramo.md`:
  - **duración:** unos 2.5 minutos de piloto (piso), estimados de 12 a 15 para una persona que lee;
  - **dificultad:** sin modo dios, 0 muertes; la vida más baja fue 10/16, en la huida del prólogo;
  - **rendimiento:** 59.9 fps de media.
- **Balance:** no se cambió ningún número, porque la definición no fija una meta de duración ni de dificultad y cambiarlos sería suponer (regla 1). Se reporta al PO con las palancas posibles (`docs/PENDIENTES.md`).
- **Arreglos con datos:**
  - **tirones:** la vista se rehacía entera cada vez que crecía la ciudad y el modelo de cada rango se armaba en plena captura. Ahora la vista cambia de mundo conservando sus personajes y lo horneado (`cambiar_mundo` y `cambiar_sala`), y los atuendos y guerreros se arman en otro hilo. El peor cuadro bajó de 428 a 220 ms, y ese único cuadro queda con la pantalla en negro;
  - **escala del héroe:** con atuendo de rango se dibujaba en la escala de la gente común, un 12 % más chico. Ahora conserva su escala, con prueba.
- **Pruebas: 253 en verde** (2 nuevas más la medición ignorada) y clippy limpio.
- **Captura:** `docs/capturas/076-heroe-cuachic-a-escala.png`.
