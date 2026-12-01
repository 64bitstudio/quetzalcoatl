# 063 — La cuenca de México fija

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D2 y P2. La cuenca hecha a mano en `assets/mundo/cuenca.txt` (formato de zona ampliado): los cinco lagos, Tenochtitlan y Tlatelolco, las ciudades de 1325, Chapultepec, volcanes y pasos; las obras condicionadas por era hacen crecer el islote.

## Criterios de aceptación (TDD)
- La cuenca es idéntica celda por celda con cualquier semilla (prueba con varias semillas).
- Tenochtitlan es el punto de inicio de toda partida nueva.
- Una obra condicionada a una bandera de la era cambia la ciudad al cumplirse (prueba).
- El validador de mapas revisa el formato nuevo.
- Pruebas y clippy en verde.

## Hecho
- **La cuenca de México fija:**
  - **Relieve:** `assets/mundo/cuenca.txt`, de 64×64 caracteres, cubre 256×256 casillas en el centro del mundo. Tiene los cinco lagos (Zumpango, Xaltocan, Texcoco salobre, Xochimilco y Chalco dulces), la laguna dulce al poniente de la isla, la península de Iztapalapa, el dique de Cuitláhuac, la sierra de Guadalupe, el salitre de la orilla este, las sierras de pino y encino y la alta montaña.
  - **Lugares y obras:** `assets/mundo/cuenca.ron` reúne 21 lugares con rumbo y distancia de la investigación (escala 1 km ≈ 2.6 casillas), incluidos 3 volcanes nevados, más las obras condicionadas por bandera.
  - **El mismo mapa en toda partida:** relieve y plantas usan una semilla fija y solo el borde se funde con el terreno generado.
- **Obras (`Obras`) y su efecto:**
  - cambian el terreno: chinampas y calzadas;
  - dibujan el templo de piedra, el templo de tierra y tule, y casas y jacales;
  - ocupan casillas (sólidas) y quitan plantas.
  - En 1325 Tenochtitlan es un islote con jacales y el templo de tule. Las banderas `templo_de_piedra`, `chinampas_tenochtitlan` y `calzada_tepeyac`/`iztapalapa`/`tlacopan` la hacen crecer.
  - `Mundo::con_banderas` regenera los trozos de la cuenca.
- **Inicio:** toda partida nueva empieza en Tenochtitlan (`Mundo::inicio`), y la escena `QZ_ISO=mundo` arranca ahí.
- **Herramientas:** `QZ_BANDERAS` pone banderas de la era en la escena y `QZ_MAPA=archivo.png` exporta la vista cenital del mundo.
- **Suelos nuevos:** nieve, chinampa y calzada. La flora de la cuenca sigue al mapa (`bioma_flora`): pinares en las sierras, alta montaña en los volcanes y nada en el salitre.
- **Pruebas: 229 en verde** (7 nuevas, 1 corregida) y clippy limpio:
  - **validador del mapa:** 64×64, solo clases conocidas, borde `#` de 2 caracteres;
  - **lugares:** rumbo ±22.5° y distancia ±25 % (±37 % para volcanes y paso) contra la investigación; nombres únicos; islas sobre `o`, ciudades en tierra; obras con lugares y banderas válidas;
  - **lagos:** cada uno en su lugar, y el Popocatépetl nevado;
  - **semillas:** la cuenca, con sus plantas, es idéntica con 3 semillas, y fuera de la cuenca las semillas sí cambian el mundo;
  - **inicio:** en la isla, con tierra pisable junto al templo;
  - **obras:** la calzada aparece con su bandera y el templo de tule pasa a ser de piedra.
  - La prueba de flora nativa ahora usa `bioma_flora`.
- **Decisiones y hallazgos:**
  - **Volcanes más cerca:** Popocatépetl e Iztaccíhuatl quedan un 10 % más cerca de lo que dice la investigación, para que quepan en el mapa. La prueba les da más tolerancia, y está declarado en el `.ron`.
  - **Texcoco se movió al este** porque la orilla lo dejaba en el agua; conserva su rumbo ENE y está a unos 28 km.
  - **Cómo se hizo el mapa:** no se dibujó carácter por carácter. Primero salió un borrador de formas (`tools/cuenca_borrador.py`: elipses de los lagos, sierras y volcanes) y después se ajustó contra las posiciones de la investigación. El archivo vigente es el `.txt`, que se puede editar a mano.
  - **Las calzadas** son en diagonal sobre la rejilla de casillas y se ven escalonadas en isométrico. Se puede pulir en las obras de las eras siguientes.
- **Medición:** caminata recta por la cuenca a 60 fps, con 0 de 1171 cuadros sobre 20 ms.
- **Capturas:**
  - `docs/capturas/063-cuenca-cenital.png`
  - `063-mundo-cenital.png`
  - `063-tenochtitlan-1325-y-obras.png`: arriba 1325, abajo con las banderas de obras.
