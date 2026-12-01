# 070 — Movimiento de viento: ráfaga, planeo y altares

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, HU-7. Ehécatl cruza rápido con la ráfaga, planea un trecho corto y viaja entre altares despiertos.

## Criterios de aceptación (TDD)
- La ráfaga y el planeo respetan la colisión y las alturas (prueba).
- Un altar despertado queda como destino de viaje y se guarda (prueba).
- Pruebas y clippy en verde.

## Hecho
- **Ráfaga (V):** un impulso de unas 4 casillas con la colisión normal, así que se detiene en la orilla. Gasta 8 de tonalli y se enfría en 1 s.
- **Planeo (B):** cruza agua angosta y baja bordes de risco no más altos que el punto de salida, en unas 6 casillas.
  - Tiene su propia vista de la colisión: árboles, casas y lo más alto estorban.
  - Si termina sobre algo no pisable, vuelve al último suelo firme y pierde 1 de vida.
  - Mientras planea no actualiza el punto seguro. Gasta 15 de tonalli y se enfría en 2 s.
- **Altares del viento:**
  - una pieza nueva: pedestal de piedra con franja de pluma verde y caracol;
  - hay 15 o más por mundo: uno por ciudad, isla, santuario y ruina de la cuenca, y uno por ancla;
  - orar despierta el altar (guarda, cura y marca la reaparición);
  - en uno ya despierto, con dos o más despiertos, se abre el menú "Viajar con el viento", y el viento lleva con un fundido al altar elegido, con el grupo;
  - los despiertos se guardan en `altares` (v3).
- **Interfaz:** la barra de habilidades muestra la ráfaga y el planeo con su recarga, y el README sus teclas.
- **Pruebas: 238 en verde** (3 nuevas) y clippy limpio:
  - el planeo cruza un canal de 3 casillas, no uno de 9 (vuelve a la orilla sin quedar en el agua) y gasta tonalli;
  - la ráfaga avanza, se detiene en la orilla y no sopla sin tonalli;
  - los altares despiertan, abren el viaje, llevan al destino y se guardan.
- **Corrección de registro:** en el 069 escribí "sigue a 60 fps" de noche. La medición real fue 59.5 fps de media con el peor cuadro en 31 ms; ya está corregido en `done/069`.
- **Límites:** al viajar lejos, el horneado de la zona nueva tarda un momento y el fundido lo cubre en parte. Antes del viaje no hay pantalla de carga que espere a que esté listo.
- **Captura:** `docs/capturas/070-altares-y-viento.png`, con los altares de Tenochtitlan y Tlatelolco en el islote.
