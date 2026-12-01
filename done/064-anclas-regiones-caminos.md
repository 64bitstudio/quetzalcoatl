# 064 — Anclas, regiones, biomas y caminos pochtecas con semilla

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D3 y HU-1. Anclas con rumbo y distancia en `assets/mundo/anclas.ron` (Teotihuacan, Tula, Xochicalco, Cholula…), regiones con bioma, enemigos, recursos y música, caminos pochtecas trazados entre la cuenca y las anclas, y los **ríos** del plan de región (pasaron del 061 a este ticket: necesitan las anclas y los caminos para no cortarlos).

## Criterios de aceptación (TDD)
- Con 200 semillas, cada ancla queda en su rumbo respecto a Tenochtitlan ±20° y en su rango de distancia (prueba).
- Con 200 semillas, toda ancla y toda aldea son alcanzables desde Tenochtitlan a pie o por calzada (prueba).
- Cada región tiene su tema musical y sus enemigos en datos.
- Los ríos bajan de las sierras hacia el agua (nunca suben) y los caminos los cruzan por vados o puentes (prueba con 200 semillas).
- Pruebas y clippy en verde.

## Hecho
- **Anclas:**
  - Las de fuera de la cuenca están en `assets/mundo/anclas.ron`: Tula (NNO, 73 km), Cuauhnáhuac (S, 58), Xochicalco (SSO, 72), Malinalco (SO, 66), Cholula (ESE, 97) y Tlaxcala (E, 95), con datos de la tabla de la investigación. La semilla las mueve hasta ±12° y ±12 %; siempre quedan fuera de la cuenca, en tierra y sobre una explanada.
  - Teotihuacan (NE, 41) y Otumba (NE, 49) caen dentro de la cuenca a esta escala, así que van como lugares fijos de `cuenca.ron`.
- **Ruinas como piezas:**
  - pirámide en talud-tablero con musgo;
  - Teotihuacan: Sol, Luna, Calzada de los Muertos y la Ciudadela con el templo azul y sus conchas;
  - Tula: Pirámide B, atlantes, coatepantli y columnas rotas;
  - Xochicalco: terrazas y friso de plumas;
  - Cholula: el Tlachihualtépetl como cerro cubierto de pasto, más el templo de la ciudad.
- **Caminos pochtecas:**
  - Dentro de la cuenca son 8, fijos: de las ciudades a las puertas, a Teotihuacan y a Otumba. Fuera, un A* sobre una malla de 4 casillas los lleva de la puerta o de otra ancla hasta cada ancla, sin pisar el interior fijo de la cuenca.
  - Se tallan en el terreno sin escalones de más de 3 vóxeles; cruzan el agua en alto, con calzada en los lagos y puente en los ríos. Las calzadas de la era también se tallan ahora y llegan a tierra sin escalón.
- **Ríos:** nacen en lo alto, bajan sin subir nunca y corren a su propia altura sobre el cauce. Salen unos 50 por mundo.
- **Aldeas:** de 7 a 10 por mundo, junto a los caminos, sin pisar ninguno.
- **Regiones:** `assets/mundo/regiones.ron` da a cada bioma su nombre, su música (temas existentes) y sus enemigos.
- **Herramientas:**
  - `QZ_LUGAR=nombre` aparece junto a un lugar o ancla;
  - `Mundo::sin_red` da el terreno sin la red, para calcularla y para pruebas.
- **Pruebas: 236 en verde, más 3 ignoradas** (de medición), y clippy limpio:
  - regiones con música y enemigos válidos;
  - **anclas con 200 semillas:** rumbo ±20°, distancia ±15 %, fuera de la cuenca y en tierra;
  - caminos 4-conexos que se pueden caminar en ambos sentidos y llegan a su ancla: 3 semillas en la suite normal y **200 semillas en `cargo test --release roads_are_walkable_with_200_seeds -- --ignored`, en verde**;
  - los ríos nunca suben y ningún camino pisa agua;
  - una ruta sobre un río se vuelve puente sin escalones;
  - `sin_lazos` corta las vueltas de una ruta;
  - con las calzadas, desde Tenochtitlan se llega a pie al arranque de cada camino de la cuenca y a sus puertas.
  - La prueba de cuenca idéntica ahora excluye 16 casillas de borde, por donde salen los caminos.
- **Hallazgos reales (los encontró la prueba de 200 semillas):**
  1. Una aldea ponía casas sobre otro camino.
  2. Dos caminos que compartían casillas las volvían a tallar con otra altura.
  3. Una ruta que volvía sobre sí misma tallaba dos veces la misma casilla.
  - Los tres están corregidos.
  - Además, al principio la suite del mundo tardaba 4.5 minutos. Con la malla gruesa y sin reconstruir mundos de más baja a unos 2 segundos.
- **Límites declarados:**
  - **1325 sin calzadas:** Tenochtitlan no tiene calzadas en 1325, así que el criterio "a pie o por calzada" se prueba con las calzadas de la era. Antes de eso, la laguna se cruza con el viento (070) o en canoa.
  - **Caminos y ríos casi no se cruzan:** los ríos nacen en lo alto y los caminos van por los llanos. En las semillas medidas ningún camino cruzó un río; el puente se prueba como mecanismo.
- **Capturas:** `docs/capturas/064-anclas.png` y `064-mundo-cenital.png`.
