# 072 — Dimensiones como mundos aparte con portales

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, D4. El Mictlán y los interiores son mundos aparte (zonas y mazmorras generadas existentes) a los que se entra por portales del mundo abierto, con el arte isométrico.

## Criterios de aceptación (TDD)
- Entrar y salir por un portal conserva la posición en el mundo abierto (prueba).
- El generador de mazmorras del Mictlán funciona con el render isométrico.
- Pruebas y clippy en verde.

## Hecho
- **Boca del Mictlán en el mundo abierto:**
  - está en la cueva de Cincalco, al pie de Chapultepec, como portada de basalto con la oscuridad detrás (`Dibujo::Boca`, `piezas::boca_mictlan`);
  - el sitio se busca llano y accesible desde el sur (`llano_cerca`);
  - se entra caminando o con E, con la etiqueta "Boca del Mictlán · E Entrar".
- **Ida y vuelta:** al bajar se guarda la zona abierta y la posición. Al salir por la entrada de la mazmorra se vuelve al mismo mundo (el mismo `Arc<Mundo>`, con sus cambios), junto a la boca.
- **Mazmorras en isométrico:**
  - el generador de salas del Mictlán (040–044) se dibuja con el motor isométrico mediante `iso/zona.rs` (`ZonaVox`): piso de basalto con huesos, muros de piedra (bajos los del frente), pilares con franjas rojas, candados, trampas, agua, abismo, altar y salidas doradas;
  - una sola `Vista` sirve para el mundo y las salas (`Fuente`), con penumbra, braseros, minimapa de la sala y objetos del suelo.
- **Modelos de vóxeles del Mictlán** (16 nuevos):
  - esqueletos (lancero, de chimalli y arquero), murciélago, tzitzimitl, perro, jaguar, ahuízotl, Itztli y remolino;
  - Mictlantecuhtli, Tezcatlipoca (con el espejo humeante) e Itzpapálotl;
  - cofre, llave de jade y ofrenda;
  - los guardianes van en escala mayor. Ya no quedan enemigos con modelo provisional.
- **Efectos del combate en isométrico** (`PlanoCenital`): los avisos de ataque, trampas, flechas, golpes y dones se proyectan al piso con una cámara afín. No hubo que reescribirlos. Sin esto, el combate de las mazmorras y del mundo abierto (071) no mostraba los avisos de los guardianes.
- **Pruebas: 243 en verde** (3 nuevas) y clippy limpio:
  - la boca se pisa, lleva al Mictlán y la vuelta deja al héroe en el mismo mundo junto a la boca;
  - una sala del Mictlán se convierte en vóxeles y se hornea, con el muro del frente bajo;
  - los 16 modelos se construyen, caben en su caja y cada tipo de enemigo tiene modelo.
- **Límites (anotados en `docs/PENDIENTES.md`):**
  - la ubicación de la boca (Cincalco) es una decisión para revisar;
  - los efectos del combate quedan a la altura del suelo del héroe, y los números de daño se ven inclinados;
  - la etiqueta de Xólotl aparece casi siempre (venía de antes).
- **Capturas:** `docs/capturas/072-boca-del-mictlan.png`, `072-sala-del-guardian.png` y `072-pelea-en-sala.png`.
