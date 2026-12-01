# 036 — Estadísticas, experiencia y niveles

## Objetivo
`docs/definiciones/rpg-cenital.md`. H3, HU-3. Atributos (vida, fuerza, tonalli, defensa, agilidad), curva de experiencia en datos, tope 30.

## Criterios de aceptación (TDD)
- Prueba de la curva 1→30 (monótona, sin saltos absurdos).
- Prueba: subir de nivel aumenta atributos según datos.
- Prueba: los dones se suman a los atributos y desaparecen al salir de la mazmorra.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/stats.rs`:** atributos (vida, fuerza, tonalli, defensa, agilidad), curva de experiencia y crecimiento por nivel. Los valores viven en el archivo de datos **`assets/datos/progresion.ron`**, que se lee con el crate `ron` y va incluido en el binario. El tope es el nivel 30.
- **Curva:** `round(24 × N^1.55)`. Llegar al nivel 30 pide en total del orden de miles de puntos de experiencia, pensado para 8–12 h. El ajuste fino queda para el balance (058).
- **Héroe:**
  - **Atributos:** salen de nivel + equipo (lugar listo para el 037) + dones de la mazmorra.
  - **Derivados:** vida máxima, fuerza (entra a la fórmula de daño), defensa, tonalli máximo y velocidad según la agilidad.
  - **Experiencia:** cada enemigo da la suya al morir (de 5 a 18).
  - **Subir de nivel:** cura y llena el tonalli, con el texto "¡Nivel N!".
- **Mazmorras:** cabecera de zona `mazmorra: si`. Al entrar a una zona que no es mazmorra, los dones se pierden.
- **HUD:** nivel y barra de experiencia.
- **Pruebas:**
  - `the_curve_from_1_to_30_grows_smoothly`: siempre sube, sin saltos de más del ×3 y, desde el nivel 5, de más del 40%. Revisa el tope 30 y el total razonable.
  - `levelling_up_raises_attributes_as_the_data_says`.
  - `boons_add_to_attributes_and_are_lost_when_leaving_the_dungeon`.
  - `defeating_enemies_gives_experience_and_levelling_up_heals`.
- **Ajuste:** `fight::gain` ahora recibe el tonalli máximo del héroe en lugar de una constante.
- **Captura:** `docs/capturas/036-nivel-y-experiencia.png`.
- 195 pruebas en verde; clippy limpio.
