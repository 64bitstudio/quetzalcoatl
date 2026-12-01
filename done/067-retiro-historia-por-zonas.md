# 067 — Retiro de la historia y las zonas actuales (etiqueta v-zonas)

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D10 y P8. Cuando el mundo abierto ya es jugable, la partida nueva arranca en él; se retiran la historia en 3 actos, Tamoanchan como aldea, las zonas a mano y sus secundarias. Todo queda en la etiqueta git `v-zonas`.

## Criterios de aceptación (TDD)
- Existe la etiqueta `v-zonas` y la documentación explica cómo volver a ella.
- Una partida nueva empieza en Tenochtitlan en el mundo abierto.
- No quedan datos ni código sin uso de la historia por zonas; se conservan los sistemas reusados (D10).
- Pruebas y clippy en verde.

## Hecho
- **La etiqueta `v-zonas`** (sobre `main`, ya enviada al repositorio) guarda el RPG por zonas completo. La documentación (README y BASE_DE_DATOS) explica cómo volver a él.
- **Una partida nueva empieza en el mundo abierto**, en Tenochtitlan frente al templo de tule, con Xólotl en el grupo y Tenoch esperando. Las posiciones salen de las casillas pisables más cercanas, porque las casas del islote dependen del mapa.
- **`Zone::abierta`:** las celdas salen del `Mundo`.
  - agua y ríos son `Agua`; troncos y magueyes, `Arbol`; casas, `Casa`; el borde alto de un risco, `Muro`;
  - los habitantes van en `extra`;
  - con eso el movimiento, la colisión, la IA del grupo, el A*, el combate, los diálogos, las escenas y las misiones funcionan sin cambios.
- **Dibujo:** `iso::vista::Vista` dibuja el `World` con el motor isométrico.
  - personajes animados (héroe, grupo, habitantes y enemigos con un modelo provisional);
  - la interfaz del 066 con datos reales: vida, tonalli, grupo, misión activa con distancia a quien la dio y etiqueta del habitante al alcance;
  - los diálogos, menús y tiendas existentes, encima;
  - las flechas, giradas 45°.
- **Mazmorras:** al bajar se guarda el punto del mundo abierto y al salir se vuelve ahí. Las salas de prueba también salen al mundo abierto.
- **Guardado:** zona `mundo`, semilla en `banderas.semilla` y la casilla del héroe en `altar` (provisional hasta el v3, 068). Una partida en una zona retirada se abre en el mundo abierto.
- **Retiro (en `v-zonas`):** los mapas de Tamoanchan, Tollan, Tlalocan y Teotihuacan; la historia `tamoanchan.ron`, `acto1`–`acto3.ron`, `secundarias.ron` y `aldea.ron`; y `story_tests.rs`, las pruebas de la historia retirada.
- **Contenido nuevo (borrador para el PO):**
  - `fundacion.ron`: Tenoch, con una elección entre presentarse como dios o quedarse como testigo;
  - la escena de inicio, en la que despierta y habla con Xólotl;
  - la misión "La fundación", con ramas.
- **Pruebas: 228 en verde** y clippy limpio.
  - Bajan de 241 porque se retiraron 13 pruebas de la historia por zonas junto con su contenido: la historia completa con el piloto, los diálogos migrados de Tamoanchan y los primeros humanos de la aldea.
  - Las pruebas de sistemas que usaban Tamoanchan se reescribieron sobre el mundo abierto con la misma intención:
    - hablar con Tenoch;
    - una elección que deja su bandera y Tenoch "recordará esto";
    - la escena de inicio que corre una vez;
    - saltar una escena vista;
    - la misión que abre, avanza por la rama elegida y se cumple;
    - el islote se recorre hasta Tenoch;
    - el guardado devuelve la semilla y la casilla.
  - En pruebas la semilla de `World::new()` es fija (21).
- **Medición:** el juego en el mundo abierto corre a 60 fps de media (peor cuadro de 19.7 ms con el piloto caminando). Las mazmorras siguen en su vista cenital.
- **Decisiones y límites declarados:**
  - **`sala5` se conserva:** la definición la listaba para retirar, pero es la sala de prueba del combate con los cinco enemigos y la usan sus pruebas. No es historia.
  - **El tianguis y el artesano** salieron con la aldea y vuelven en Tlatelolco con la era (074). El sistema de tiendas se conserva.
  - **Lo que queda cenital:** las mazmorras del Mictlán siguen en su vista cenital hasta el 072, y los enemigos del mundo abierto usan un modelo provisional hasta el combate por captura (071).
  - **Contenido mínimo:** la escena y la misión son un borrador; la era completa es del 074.
- **Capturas:** `docs/capturas/067-partida-en-el-mundo-abierto.png` y `067-escena-y-mision.png`.
