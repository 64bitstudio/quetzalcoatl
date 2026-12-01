# 075 — Códice-glosario con etiquetas y validador

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, HU-8. Cada lugar, dios y suceso con su entrada marcada como arqueológica, tradicional o mítica, y las libertades creativas declaradas.

## Criterios de aceptación (TDD)
- El validador exige etiqueta y fuente en cada entrada y que todo lo nombrado en el guion tenga entrada (prueba).
- El aviso del códice aparece al descubrir algo nuevo.
- Pruebas y clippy en verde.

## Hecho
- **61 entradas** en `assets/historia/codice.ron`: dioses y seres, personas, pueblos y conceptos, sucesos (los huesos, el Quinto Sol, la fundación, el tributo, la Triple Alianza, el Fuego Nuevo) y todos los lugares de la cuenca y las anclas. Cada una dice si es arqueológica, tradicional o mítica, con su fuente y la libertad creativa que se toma el juego. Por ejemplo, que el mito de Cortés como Quetzalcóatl no se usa, que el águila sobre el nopal es un símbolo y qué decisiones son del jugador.
- **Descubrimiento en el juego:** al acercarse a un lugar, al oír a alguien o un nombre en una conversación o escena, al abrirse una misión o al cumplirse una bandera. Saltar una escena descubre lo mismo que verla. Se guarda con la partida (banderas `codice:<id>`, sin cambio de formato).
- **Aviso del códice** en la interfaz al descubrir algo nuevo ("Tenochtitlan · Arqueológico"; las entradas iniciales entran sin aviso) y **pestaña Códice** en el menú con la etiqueta, el texto, la libertad y la fuente.
- **Validador** (`rpg/codice.rs`):
  - etiqueta, fuente y texto en cada entrada, y cada entrada se puede descubrir;
  - entrada para cada actor que habla, cada lugar y ancla, cada misión y toda palabra náhuatl de lo que se lee;
  - cada entrada cabe completa en la pestaña.
- **Pruebas: 251 en verde** (4 nuevas) y clippy limpio:
  - el validador (3);
  - descubrir avisa, no repite el aviso y se guarda con la partida.
- **Pendiente:** la revisión del PO y de asesoría externa (salvaguarda 7), anotada en `docs/PENDIENTES.md`.
- **Capturas:** `docs/capturas/075-avisos-del-codice.png` y `075-codice-en-el-menu.png`.
