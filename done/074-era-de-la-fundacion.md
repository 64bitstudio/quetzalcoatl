# 074 — Era de la fundación de Tenochtitlan (1325–1428)

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, HU-5. Guion, escenas, misiones y obras de la era: fundación y chinampas, tributo a Azcapotzalco, Tlatelolco, Acamapichtli, Chimalpopoca y Maxtla, hasta la guerra tepaneca y el Fuego Nuevo. Con al menos 3 decisiones mayores. Revisión del PO.

## Criterios de aceptación (TDD)
- El año avanza por hitos (1325, 1337, 1376, 1426–1428) y la ciudad crece con obras visibles (prueba).
- Cada decisión mayor cambia un compañero, una misión, un diálogo o la ciudad (prueba).
- El piloto en modo dios llega al cierre de la era (prueba de punta a punta).
- Se cumplen las salvaguardas culturales del documento.
- Pruebas y clippy en verde.

## Hecho
- **Seis misiones encadenadas** (`assets/historia/misiones.ron`): la fundación, sembrar sobre el agua (Xochimilco), el tributo de Azcapotzalco, el islote del norte (Tlatelolco), un señor de linaje tolteca (Acamapichtli, Culhuacan) y la guerra tepaneca (Itzcóatl, Nezahualcóyotl). Cada paso dice a quién ir (`hacia`) y el rastreador da su rumbo y distancia.
- **El año avanza por hitos:** 1325, 1337, 1376, 1426 y 1427 (la muerte de Chimalpopoca, en escena y sin detalle), luego 1428 (la Triple Alianza). El cierre lleva al Fuego Nuevo de 1455 y a la era II, con la que termina el tramo.
- **La ciudad crece con obras visibles:**
  - chinampas de Tenochtitlan;
  - el templo de piedra en su etapa de tres cuerpos (`TemploEtapa`, pieza nueva: el de cuatro no cabía en el islote y lo dejaba sin paso);
  - más casas en 1376;
  - mercado y chinampas de Tlatelolco si se eligió la hermandad.
  - Las obras siguen a las banderas en vivo (`World::actualizar_obras`) y los habitantes se recolocan sobre el mundo nuevo.
- **Tres decisiones mayores:**
  - **el tributo:** cumplir con astucia o desafiar. Desafiar cambia la rama de la misión, trae una pelea con captura y suma al guerrero águila;
  - **Tlatelolco:** hermanos o rivales. Cambia la ciudad (mercado) y los diálogos;
  - **Acamapichtli:** revelarse o callar. Callar suma a Cihuacóatl, patrona de Culhuacan, y cambia los diálogos.
- **Infraestructura:**
  - habitantes por era en datos (`habitantes.ron`, con condiciones de presencia; Tenoch sale en 1376);
  - el efecto `Guerreros(n)` con el contador `capturas_mision`;
  - escenas encoladas cuando las pide otra escena;
  - piloto de la era (`rpg/piloto.rs`, `QZ_AUTO=era`, `piloto_opcion`).
- **Pruebas: 247 en verde** (2 nuevas, de punta a punta) y clippy limpio:
  - el piloto en modo dios juega la era hasta el Fuego Nuevo, con los años exactos [1325, 1337, 1376, 1426, 1427, 1428, 1455], la era II, las obras en el mundo y las capturas;
  - jugando con la primera y con la segunda opción de cada decisión cambian la rama del tributo, el guerrero águila, el mercado de Tlatelolco, los diálogos del tlatelolca y de Acamapichtli y Cihuacóatl en el grupo. Los dos caminos llegan al cierre.
- **Salvaguardas:**
  - se dice "mexica" y se nombra a cada pueblo: tepanecas, culhuas, xochimilcas, tlatelolcas, acolhuas;
  - las muertes se cuentan sin detalle y el águila sobre el nopal se presenta como señal;
  - el glosario (075) lo explicará.
- **Hallazgos:**
  - el templo de piedra del 063 encerraba el islote;
  - el piloto se trababa en las esquinas y oscilaba entre casillas;
  - las casas nuevas tapaban a los habitantes.
  - Los tres están corregidos.
- **Pendiente del PO:** la revisión del guion y de las licencias (anotada en `docs/PENDIENTES.md`).
- **Capturas:** `docs/capturas/074-tenochtitlan-1325.png`, `074-tenochtitlan-crecida.png`, `074-rastreador-chinampas.png` y `074-guerra-tepaneca.png`.
