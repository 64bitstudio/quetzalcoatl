# 071 — Combate por captura y rangos

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D6 y HU-6. Los enemigos humanos quedan Rendidos al perder la vida y se capturan; el contador de cautivos sube el rango y cambia el atuendo (`assets/datos/rangos.ron`). Criaturas y dioses no se rinden. Sin gore (salvaguardas).

## Criterios de aceptación (TDD)
- Un humano sin vida queda Rendido y puede capturarse; una criatura no (prueba).
- Los umbrales de rango y sus atuendos salen de datos y se ven en el héroe (prueba y captura).
- Pruebas y clippy en verde.

## Hecho
- **Captura:**
  - los enemigos humanos (`Foe::humano`) quedan **rendidos** de rodillas al perder la vida: no pelean, no se van y no se dibujan muertos;
  - con E junto a uno se le captura (sin gore: se lo llevan), y suben los cautivos, la experiencia y las bajas;
  - las criaturas y los dioses mueren como antes.
- **Rangos de datos** (`assets/datos/rangos.ron`, de la investigación): Telpochtli, Tlamanih (1), Cuextécatl (2), Papálotl (3), Cuauhtli (4) y Cuachic (6). La equivalencia varía entre autores y queda declarada.
- **Atuendos por rango** en el héroe, acumulables: manta con borde rojo, rayas rojo y negro en las piernas, estandarte de mariposa a la espalda, plumas de águila y rostro de cuachic mitad azul y mitad rojo.
- **En el mundo abierto:**
  - los guerreros se ven como jaguar o águila y los rendidos, de rodillas;
  - la interfaz muestra el rango junto al nombre (achicado si no cabe), los cautivos en el rombo y las etiquetas "Guerrero rendido · E Capturar" y "Altar del viento · E Orar";
  - el aviso cenital del altar ya no se encima en la barra.
- **Herramientas:** `QZ_GUERREROS`, `QZ_RENDIDOS` y `QZ_CAUTIVOS`.
- **Pruebas: 240 en verde** (2 nuevas) y clippy limpio:
  - un humano sin vida se rinde y se captura (cautivo, experiencia y aviso del rango Tlamanih), y una criatura muere y se va;
  - los rangos salen de datos y cada atuendo cambia el modelo del héroe.
- **Límites:**
  - los guerreros usan por ahora el comportamiento de los enemigos existentes (escudo o lancero) con el modelo de jaguar o águila;
  - los encuentros en el mundo (tepanecas, chichimecas) llegan con la era (074);
  - en una prueba con el piloto de pelea, el héroe quedó en 4/16 contra dos guerreros: hay que revisar el balance (076).
- **Captura:** `docs/capturas/071-captura-y-rango.png`.
