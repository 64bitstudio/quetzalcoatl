# 069 — Reloj del mundo: día, noche y calendario

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D5 y HU-3. Reloj dentro de `World` (un minuto real = una hora, en datos), día y noche que tiñen el horneado con antorchas y braseros, tonalpohualli y xiuhpohualli con los nemontemi, y el Fuego Nuevo como transición de era.

## Criterios de aceptación (TDD)
- La cuenta del calendario coincide con fechas conocidas (prueba).
- De noche baja la luz y alumbran antorchas, braseros y el aura del héroe (captura).
- El Fuego Nuevo guarda, cambia de era y corre su escena (prueba).
- Pruebas y clippy en verde.

## Hecho
- **Reloj del mundo:** `assets/datos/reloj.ron`, `World::minutos/hora/jdn`.
  - Un minuto real es una hora de juego, y corre salvo en escenas y conversaciones.
  - El día cuenta desde el 20 de junio juliano del año de la historia.
  - El año avanza por hitos con el efecto `Anio`, no con el reloj.
  - Los minutos se guardan (v3).
- **Calendario (`calendar.rs`):**
  - conversión juliana;
  - xiuhpohualli con 18 veintenas y 5 nemontemi;
  - portador del año y años de Fuego Nuevo.
  - **Convención declarada:** Atlcahualo empieza el 2 de febrero juliano (Sahagún), porque las correlaciones están en disputa. El códice del 075 lo dirá.
- **Día y noche:**
  - la luz baja al atardecer y de noche se tiñe de azul;
  - alumbran los braseros de los templos (de piedra y de tule, de las obras y de las anclas) y el aura del héroe;
  - el reloj de la interfaz muestra el sol o la luna, el día del tonalpohualli, la veintena (o "nemontemi") y el año, por ejemplo "Tecuilhuitontli · 2 Calli (1325)".
- **Fuego Nuevo:** el efecto `FuegoNuevo` guarda, pasa a la era siguiente y corre la escena `fuego_nuevo` (borrador para el PO), que tiene su disparador nuevo.
- **Herramienta:** `QZ_HORA=h` pone el reloj a esa hora.
- **Pruebas: 235 en verde** (4 nuevas) y clippy limpio:
  - **portadores contra años conocidos:** 1325 = 2 Calli, 1507 = 2 Ácatl, 1519 = 1 Ácatl, 1521 = 3 Calli, y los Fuegos Nuevos cada 52 años;
  - **xiuhpohualli:** 18×20 + 5 nemontemi, ida y vuelta juliana, y el 13 de agosto de 1521 juliano es el 23 gregoriano;
  - **reloj:** una hora por minuto real, un día por cada 24 minutos y la luz de noche menor que la de día, y el reloj se guarda;
  - **Fuego Nuevo:** guarda, era 2, su escena y el efecto `Anio`.
- **Medición:** de noche, con las luces, el juego corre a 59.5 fps de media con el peor cuadro en 31 ms (el cálculo de luz por píxel cuesta). *Corregido en el 070: el registro original decía "sigue a 60 fps".*
- **Captura:** `docs/capturas/069-noche.png`, con el atardecer (19 h) y la noche (23 h).
- **Pendiente del PO:** la convención del calendario solar (Sahagún) y el texto de la escena del Fuego Nuevo.
