# 061 — Mundo continuo por trozos con plan de región

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D1 y HU-1. Mundo de 1024×1024 casillas en trozos de 32×32: plan de región (biomas, anclas, caminos y ríos en rejilla gruesa) y detalle puro por trozo `trozo(semilla, cx, cy)`. Colisión y A* por casilla con altura sobre el `trait Grid`; cambios del jugador guardados aparte como diferencias.

## Criterios de aceptación (TDD)
- Mismo trozo con la misma semilla sale idéntico sin importar el orden de visita (prueba).
- Dos semillas distintas dan regiones distintas.
- El héroe camina de un trozo a otro sin pantalla de carga; la colisión respeta alturas (prueba con el piloto).
- El A* de los compañeros funciona a través del borde entre trozos (prueba).
- Pruebas y clippy en verde.

## Hecho
- **Módulo `src/mundo/`:** el mundo de 1024×1024 casillas en trozos de 32×32.
  - `Plan` es un plan de región puro de la semilla, con una celda por trozo, bioma y altura base. La cuenca queda al centro; alrededor, el norte chichimeca, el sur caliente, el poniente de pinares y el oriente de tierras altas. La semilla tuerce los límites.
  - `casilla_pura(tx, ty)` es el detalle puro de cada casilla.
  - `Trozo` guarda sus casillas y la altura de cada columna de vóxeles. Los trozos se generan bajo demanda (`OnceLock`) y desde cualquier hilo.
  - `cambios` y `con_cambio` aplican los cambios del jugador; el mundo nuevo comparte los trozos que no tocan el cambio.
- **Colisión y A\*:**
  - `Pisada` implementa el `Grid` del RPG, con agua y subidas de más de 4 vóxeles como sólidas.
  - `path::astar_steps` es el A* con regla por paso, y `astar` lo usa por dentro sin cambiar su comportamiento.
- **Motor:**
  - `Mundo` implementa `iso::Voxels`;
  - hay suelos nuevos para los biomas: seco, hojarasca, selva y roca;
  - `QZ_ISO=mundo` recorre el mundo, `QZ_INICIO` cambia el punto de aparición y `QZ_AUTO=recto` hace una caminata recta;
  - un hilo precarga los trozos vecinos.
- **Pruebas: 218 en verde** (7 nuevas) y clippy limpio:
  - el mismo trozo sale igual sin importar el orden de visita;
  - dos semillas dan regiones distintas;
  - cada región queda en su rumbo y hay lago en la cuenca;
  - el borde entre trozos no tiene costura (casillas y columnas);
  - el héroe cruza el borde de un trozo pero no sube un risco;
  - el A* cruza trozos y respeta la altura;
  - un cambio solo regenera los trozos que toca.
- **Medición (release):**
  - con el circuito corto, 60 fps sin cuadros sobre 20 ms en 3 corridas;
  - con una caminata recta de 30 s cruzando 5 trozos, 60 fps y 0 cuadros sobre 20 ms en 4 de 5 corridas. La otra tuvo 14 de 1770 (peor, 27.6 ms); la repetí 4 veces con medición por partes y no volvió a pasar, así que **queda sin causa confirmada**;
  - cada unidad pesa entre 1.2 y 1.5 MB y toma entre 460 y 550 ms de CPU; en el perfil de desarrollo también hay 60 fps;
  - al triple de la velocidad de caminata el horneado no alcanza y aparecen huecos un momento. El viaje rápido (070) necesitará una transición.
- **Decisiones y hallazgos sobre la marcha:**
  - **El relieve con ruido fino llenaba la vista de rayas oscuras.** Cada escalón de un vóxel daba un costado sombreado, oclusión y una sombra propia. Lo resolví de dos formas:
    - el ruido es más suave y las casillas vecinas casi nunca difieren en más de un escalón;
    - en suelos naturales, un escalón de un vóxel se ilumina como pendiente. Edificios, árboles y riscos siguen proyectando sombra.
  - Bajo el agua el fondo siempre se suaviza, porque no hay riscos.
  - El horneado usa `núcleos − 2` hilos, para dejar libres el hilo principal y la precarga.
- **Alcance movido, explícito:** los **ríos** del plan de región pasan al 064, junto con las anclas y los caminos que ya estaban ahí, porque necesitan ambos para no cortarlos. Ya agregué el criterio de ríos al ticket 064. Los riscos como relieve dramático pasan a piezas (062).
- **Captura:** `docs/capturas/061-biomas.png` muestra los cuatro biomas con la semilla 21.
