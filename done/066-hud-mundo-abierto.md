# 066 — HUD del mundo abierto

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D8 y HU-2, según la maqueta aprobada: retrato, vida, tonalli y cautivos; grupo; letrero de lugar; minimapa redondo orientado como la cámara con niebla y los cuatro rumbos de color; reloj; rastreador con distancia; barra de habilidades con recarga; avisos del códice; etiqueta "E · Hablar"; mapa completo del mundo con niebla.

## Criterios de aceptación (TDD)
- Lo explorado se marca en el minimapa y en el mapa y se conserva (prueba).
- El rastreador muestra el objetivo de la misión activa y la distancia (prueba).
- Captura `QZ_SHOT` comparable a la maqueta aprobada; todos los glifos existen en la fuente (validador).
- Pruebas y clippy en verde.

## Hecho
- **`src/iso/hud.rs`:** la interfaz de la maqueta, dibujada por el motor en la escena del mundo (`QZ_ISO=mundo`). Tiene:
  - retrato sacado del sprite del héroe, vida, tonalli y rombo de cautivos;
  - el grupo: Xólotl y el sacerdote;
  - letrero del lugar al llegar;
  - minimapa redondo orientado como la cámara, con niebla de lo no explorado, los cuatro rumbos de color, el objetivo (rombo dorado) y los lugares explorados;
  - reloj con el arco del sol y el día del tonalpohualli, que sale de `calendar.rs` para un día de 1325;
  - rastreador con objetivos y distancia;
  - barra de habilidades con recarga;
  - avisos del códice;
  - etiqueta "Tenoch · E Hablar" al acercarse;
  - mapa completo con M (`QZ_MAPA_ABIERTO=1` para capturas).
- **Explorado:** un bit por casilla, que se guarda compacto. El minimapa y el mapa lo usan. `Mundo::color_cenital` es el color común de los mapas.
- **Tenoch** espera frente al templo de 1325 en la escena del mundo, como objetivo del rastreador.
- **Pruebas: 241 en verde** (2 nuevas) y clippy limpio:
  - lo explorado se marca y sobrevive una ida y vuelta a bytes (compacto, menos de 4 KB);
  - el rastreador da la distancia y el rumbo mexicano, y "a unos pasos" de cerca;
  - el validador de glifos ya revisa los textos nuevos. "»" no existía en la fuente, así que ahora se usa ">".
- **Medición:** 60 fps caminando con la interfaz, con 0 de 871 cuadros sobre 20 ms.
- **Decisiones y límites:**
  - **Escala de distancias:** la escala geográfica de la cuenca (una casilla ≈ 385 m del mapa) no sirve de cerca, porque daba "1.6 km" para alguien a 4 casillas. A menos de 5 casillas el rastreador dice "a unos pasos".
  - **Datos de prueba:** la vida, los cautivos y la misión de la escena son de prueba. La veintena y el año son fijos (Tóxcatl, 2 Calli) hasta el reloj del mundo (069).
- **Captura:** `docs/capturas/066-interfaz.png`: arriba la escena y abajo el mapa completo.
