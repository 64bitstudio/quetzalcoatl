# Definición: Rediseño visual — "El guerrero serpiente en el Mictlán"

> Estado: **implementado** (tickets 015–025, PRs #17–#27; capturas en `docs/capturas/`). **Aprobado — VoBo del PO 2026-11-30** ("doy vobo dale hasta terminar"). Las preguntas P1–P3 no se contestaron por separado; se toman las opciones de menor riesgo indicadas abajo y quedan en `docs/PENDIENTES.md` para revisarlas al final.
> Referencia: el moodboard de 6 propuestas que trajo el PO (`Gemini_Generated_Image_4j6spu4j6spu4j6s.jpeg`, se guarda como `docs/definiciones/rediseno-visual-moodboard.jpeg`).

## Resumen ejecutivo

Las mecánicas ya funcionan, pero el juego se ve simple y "cuadrado": bloques rectos, pocos tonos, fondos planos y personajes chicos y rígidos. Se rehace todo el arte con un solo estilo de dibujo: sombreado rico, contorno oscuro, paleta amplia y luz con color. Cada bioma del Mictlán toma el ambiente de una de las propuestas del moodboard. Quetzalcóatl pasa a ser un guerrero serpiente. Entra una fuente pixel condensada. La vista se agranda 20%, y la física y el diseño del juego no cambian.

## Objetivo de negocio

- **Que la primera captura venda el juego.** Hoy el arte no está al nivel de las mecánicas, y el PO dice que "se ve muy simple, muy cuadrado".
- **Que cada nivel del Mictlán se reconozca a primera vista,** para reforzar la sensación de descenso, que es el núcleo del roguelite.
- **Que la identidad deje de recordar a Mario Bros:** nada de bloques rectos sobre fondo plano.

Rol involucrado: el jugador. El PO revisa el resultado con capturas antes de cada merge.

## Alcance

### Incluye

1. **Vista y resolución.** El render target pasa de 640×360 a 768×432 y la vista lógica de 320×180 a 384×216 (unos 24×13.5 bloques). Se mantienen 2 píxeles de arte por unidad. La UI se reacomoda.
2. **Fuente.** Una fuente pixel condensada con licencia OFL (candidatas: **Jersey 10** y **Pixelify Sans**) incrustada en el binario. Sustituye a la fuente 3×5 en títulos, HUD, menús, puertas, bendiciones y diálogos, y conserva las mismas funciones `font::draw/draw_centered/wrap`.
3. **Lenguaje visual común (kit de estilo).**
   - Paleta ampliada a rampas de 6 tonos.
   - Contorno oscuro de 1 píxel en personajes y objetos.
   - Mapa de luz con color: lava, antorchas, agua, el aura del jugador y los proyectiles.
   - Niebla y partículas de ambiente: ceniza, chispas, polvo, burbujas.
   - Paralaje de 3 a 5 capas, más una capa de primer plano.
4. **Escenario no cuadrado.**
   - Bordes de bloque orgánicos con autotiling: esquinas redondeadas, bordes irregulares y variaciones.
   - Salientes decorativos que rebasan la rejilla (estalactitas, raíces, huesos, cráneos incrustados, cadenas). Son solo visuales, sin colisión.
   - Plataformas con forma propia por bioma: puente de huesos, losa labrada, astilla de obsidiana.
   - Decoración de fondo grande: pilares, muros de cráneos, cascadas de lava, la pirámide.
5. **Ambiente por bioma.** Los 9 niveles, Tamoanchan y el prólogo, según la tabla de abajo.
6. **Protagonista guerrero serpiente.**
   - Rostro de serpiente emplumada, penacho verde grande, armadura de jade y macuahuitl.
   - Unos 32×56 píxeles de arte con penacho.
   - Se conservan las 3 ranuras × 4 sets de equipo con su aspecto propio y todas las animaciones actuales (correr, saltar, esquivar, golpes del combo, lanzar, recibir daño, morir).
7. **Enemigos rediseñados.** Esqueleto, murciélago, Tzitzimitl, jaguar, águila, escudo y arquero, más Xólotl, con más detalle y cuadros de animación.
8. **Jefes rediseñados.** Tezcatlipoca, ahora más grande como pide `PENDIENTES.md`, Itzpapálotl y Mictlantecuhtli como en la propuesta 4.
9. **Pantallas.** Título con marco ornamental (greca xicalcoliuhqui y cráneos, como el marco del moodboard), elección de puertas, bendiciones, resumen y Tamoanchan, todo con la nueva fuente y los nuevos marcos.

### No incluye

- **Cambios de física, de hitbox o de balance.** `PW`, `PH` y `TS` no cambian; las pruebas existentes deben seguir en verde sin tocarlas.
- **Pendientes en terreno (rampas) y colisión no rectangular.** Lo "no cuadrado" es visual; la rejilla de colisión sigue igual.
- **Arte hecho a mano en PNG o por un artista externo.** Todo sigue procedural en código, como hoy. Ver riesgo R1.
- **Audio y música nueva.**
- **Mecánicas nuevas, incluido Mictecacíhuatl.** Siguen en `PENDIENTES.md`.
- **Iluminación con shaders complejos** (normal maps, sombras proyectadas). La luz es un mapa aditivo y multiplicativo sencillo.

### Ambiente por bioma (propuesta, a confirmar en el VoBo)

| Nivel | Bioma actual | Propuesta del moodboard | Ambiente |
|---|---|---|---|
| Prólogo | selva y templo | 6 (atardecer dramático) | Atardecer con la pirámide de fondo; el último lugar con cielo |
| 1 | Río Apanohuaya | **5 cine-pixel** | Río de sangre, puente de huesos, calaveras sumergidas, niebla y reflejos |
| 2 | Cerros que chocan | **1 8-bit avanzado** | Cueva de roca cálida, derrumbes, polvo y grietas con brillo |
| 3 | Cerro de navajas | **3 retro-moderno** | Picos de obsidiana arriba y abajo, borde de jade luminoso y luz por píxel |
| 4 | Viento de obsidiana | **2 16-bit vibrante** | Noche abierta con nubes, cráneos flotando, paralaje profundo y humo |
| 5 | Donde ondean las banderas | 2 + 6 | Llanura nocturna con banderas de papel amate al viento y templos lejanos |
| 6 | Lugar de las flechas | **4 GBA** | Fortaleza de piedra, flechas clavadas, guarida de Itzpapálotl |
| 7 | Donde se comen los corazones | **1 8-bit avanzado** | Cueva de lava y sangre, cascadas de lava y luz roja |
| 8 | Aguas oscuras | **5 cine-pixel** | Agua negra, refracción, luz azul tenue y peces óseos |
| 9 | Sin salida para el humo | **4 GBA** | Templo de cráneos (tzompantli), pilares labrados y Mictlantecuhtli |
| Refugio | Tamoanchan | **6 arte conceptual** | Pirámide con portal luminoso, luz cálida y la aldea creciendo |

## Historias de Usuario

### HU-1: Ver más del nivel
Como jugador, quiero ver un poco más del nivel a mi alrededor, para anticipar enemigos y saltos.

Criterios de aceptación:
- Dado cualquier nivel, cuando juego, entonces la vista muestra 384×216 unidades (unos 24×13.5 bloques) a 2 píxeles de arte por unidad, escalada sin deformar (letterbox) a la ventana.
- Dado que la vista creció, cuando corro las pruebas existentes, entonces pasan las 111 sin cambiar física ni salas.
- Dado una sala más angosta que la vista, cuando entro, entonces la cámara la centra sin mostrar fuera del mapa.

### HU-2: Leer el texto con una fuente con estilo
Como jugador, quiero textos con una fuente pixel condensada y legible, para que menús y bendiciones se lean bien y tengan carácter.

Criterios de aceptación:
- Dado cualquier pantalla con texto, cuando se dibuja, entonces usa la fuente OFL incrustada (sin archivos externos) en tamaños enteros, sin borrosidad.
- Dado un texto en español con acentos, ñ, ¿ y ¡, cuando se dibuja, entonces todos los caracteres salen. Lo verifica una prueba que recorre todos los textos del juego.
- Dado una descripción de bendición larga, cuando se ajusta con `wrap`, entonces cabe en su tarjeta. Lo verifica una prueba que mide ancho real con la fuente.
- Dado que se distribuye el juego, entonces el archivo de licencia OFL acompaña la fuente en el repo.

### HU-3: Escenarios que no se ven cuadrados
Como jugador, quiero que el suelo, las paredes y las plataformas tengan bordes orgánicos y detalle, para sentir que estoy en el inframundo y no en una rejilla.

Criterios de aceptación:
- Dado un bloque sólido, cuando se dibuja, entonces su forma depende de sus 8 vecinos (autotiling): esquinas exteriores redondeadas o rotas, esquinas interiores y bordes con al menos 3 variantes. No se ven dos bloques iguales seguidos en una superficie larga.
- Dado una superficie, cuando se genera la sala, entonces aparecen salientes decorativos que rebasan la rejilla. No afectan la colisión: las pruebas de recorrido (`traversable`) siguen en verde.
- Dado cualquier bioma, cuando se dibuja el fondo, entonces tiene al menos 3 capas de paralaje y una capa de primer plano semitransparente.

### HU-4: Reconocer cada nivel del Mictlán
Como jugador, quiero que cada nivel tenga un ambiente propio según la tabla de biomas, para sentir el descenso.

Criterios de aceptación:
- Dado cada uno de los 9 niveles, Tamoanchan y el prólogo, cuando tomo una captura con `QZ_SCENE`/`QZ_SHOT`, entonces corresponde al ambiente de su fila en la tabla. El PO lo revisa con las capturas en el PR.
- Dado un nivel con fuente de luz (lava, antorchas, agua luminosa), cuando se dibuja, entonces el mapa de luz la ilumina con color y la oscuridad del bioma la rodea.
- Dado un nivel, cuando juego, entonces hay partículas de ambiente propias del bioma (ceniza, burbujas, polvo, plumas).

### HU-5: Jugar con un guerrero serpiente
Como jugador, quiero controlar a Quetzalcóatl como guerrero serpiente emplumado, para que el protagonista se vea como el dios y no como un humano genérico.

Criterios de aceptación:
- Dado el protagonista, cuando se dibuja, entonces tiene rostro de serpiente, penacho de quetzal, armadura de jade y macuahuitl, con contorno oscuro y sombreado de 6 tonos, en unos 32×56 píxeles de arte.
- Dado cada combinación de los 3 espacios × 4 sets, cuando cambio de equipo, entonces cambia su aspecto (la prueba de sprites existente sigue cubriendo las 64 combinaciones).
- Dado cada movimiento actual (correr, saltar, doble salto, esquivar, combo, lanzar, golpe aéreo, daño, muerte), cuando ocurre, entonces tiene animación propia y el hitbox de 8×20 no cambia.

### HU-6: Enemigos y jefes con presencia
Como jugador, quiero enemigos y jefes detallados y animados, para distinguirlos al instante y que los jefes impongan.

Criterios de aceptación:
- Dado cada tipo de enemigo y Xólotl, cuando se dibuja, entonces usa el kit de estilo (contorno, 6 tonos) y tiene animaciones de reposo, movimiento, ataque con anticipación visible, daño y muerte.
- Dado un ataque enemigo, cuando se prepara, entonces la anticipación se lee claramente: brillo o pose previa. La duración de la ventana de esquiva no cambia.
- Dado Tezcatlipoca, cuando aparece, entonces mide al menos 1.5 veces lo que mide hoy en pantalla. Su hitbox solo crece si el PO lo aprueba, porque cambia el balance.
- Dado Mictlantecuhtli, cuando aparece, entonces sigue la propuesta 4: esqueleto descarnado grande con tocado de plumas.

### HU-7: Pantallas con marco ornamental
Como jugador, quiero que título, menús y elecciones tengan marcos con grecas y cráneos como el moodboard, para que todo el juego tenga la misma identidad.

Criterios de aceptación:
- Dado la pantalla de título, cuando se muestra, entonces tiene marco con greca xicalcoliuhqui, cráneos en las esquinas y fondo animado del Mictlán.
- Dado las tarjetas de puertas y bendiciones, cuando se muestran, entonces usan marco ornamental con el color del dios y la nueva fuente.
- Dado el HUD, cuando juego, entonces vida, huesos, combo y numerales mexicas se leen sobre cualquier fondo de bioma (contraste comprobado en las capturas).

## Diseño técnico

**D1 — Vista 384×216 a 2 píxeles por unidad.**
- **Cambio:** `art.rs` pasa a `VW=384`, `VH=216`, `RW=768`, `RH=432`. La física (`TS=16`, `PW=8`, `PH=20`) no cambia.
- **Revisión de UI:** las coordenadas fijas en `ui.rs` (40 usos), `choice.rs`, `refuge.rs`, `run.rs` y `hazards.rs` se revisan; se anclan a `VW/VH` en vez de a números mágicos.
- **Alternativas descartadas:** 480×270, que bajaría la densidad actual, y 3 píxeles por unidad, que obliga a rehacer todo más grande y más lento.
- **Riesgo:** las salas angostas. Se cubre con la HU-1.

**D2 — Fuente TTF incrustada.**
- **Carga:** `include_bytes!` más `load_ttf_font_from_bytes`, dibujada en el render target a su tamaño de diseño o múltiplos enteros, con filtro `Nearest`.
- **API:** `font.rs` conserva su API pública (`draw`, `draw_centered`, `wrap`, `ADVANCE`); `wrap` pasa a medir en píxeles.
- **Elección:** Jersey 10 o Pixelify Sans se decide con una captura comparativa en el ticket de la fuente. La fuente 3×5 queda solo si una prueba demuestra que un tamaño muy chico (números del HUD) no se lee con la TTF.
- **Tradeoff:** más legible y con estilo, a cambio de unos 50–100 KB más en el binario.

**D3 — Kit de estilo en `canvas.rs`.**
- **Paleta:** `Ramp` pasa a 6 tonos (`Ramp6`), conservando `Ramp` para no romper el arte que aún no migra.
- **Primitivas nuevas:** contorno selectivo (más oscuro abajo y a la derecha, como en la luz arriba-izquierda actual), brillo de borde (rim light) y texturas de ruido para roca, hueso y obsidiana.
- **Por qué así:** todo se sigue "esculpiendo" en código, que es el método que ya probó escalar a 64 combinaciones de equipo.

**D4 — Autotiling de 47 casos ("blob").**
- **Cálculo:** cada bloque sólido se dibuja según la máscara de sus 8 vecinos, calculada una vez al construir la sala.
- **Caché:** las piezas se generan por bioma al arrancar, como hoy `scenery.rs`/`biomes.rs`.
- **Salientes:** son una lista de decoraciones con posición libre, sin entrar en la rejilla de colisión.
- **Alternativa descartada:** marching squares con colisión real. Toca física y salas, fuera de alcance.

**D5 — Mapa de luz.**
- **Funcionamiento:** un segundo render target a la mitad de resolución acumula luces (círculos con degradado y color, con mezcla aditiva) y se multiplica sobre el mundo antes del HUD.
- **Qué reemplaza:** la textura fija `darkness` de hoy.
- **Implementación:** se hace con `Material` y `BlendState` de macroquad; no hace falta shader propio salvo para la multiplicación.
- **Costo:** unas 30–80 luces por cuadro, despreciable.

**D6 — Sprites del protagonista y los enemigos.**
- **Base:** el esqueleto de poses actual (`sprites.rs`, partes con ángulos) se mantiene; se cambian las piezas: la cabeza pasa a cabeza de serpiente con mandíbula y el arma a macuahuitl con navajas.
- **Equipo:** cada set de equipo redefine piezas.
- **Animaciones nuevas:** son poses nuevas en la tabla de animación.
- **Caché:** las texturas se siguen generando al arrancar y se guardan en caché.

**D7 — Revisión visual reproducible.**
- **Capturas por PR:** cada ticket adjunta capturas `QZ_SCENE`/`QZ_SHOT` de antes y después. El PO aprueba lo visual con ellas.
- **Capturas como regresión:** se agrega un script que genera las 11 capturas de biomas con semilla fija.

## Diagramas

```mermaid
flowchart LR
  subgraph Arranque["Al arrancar (una vez)"]
    K[Kit de estilo<br/>Ramp6, contorno, ruido] --> S[Sprites: guerrero serpiente,<br/>enemigos, jefes, Xólotl]
    K --> B[Biomas: autotiles 47,<br/>salientes, paralaje, partículas]
    F[Fuente OFL incrustada]
  end
  subgraph Cuadro["Cada cuadro"]
    P[Paralaje 3-5 capas] --> W[Mundo: tiles autotile,<br/>salientes, entidades]
    W --> L[Mapa de luz ×<br/>render target ½]
    L --> FG[Primer plano + partículas]
    FG --> H[HUD y menús<br/>con fuente y marcos]
  end
  S --> W
  B --> P
  B --> W
  F --> H
  H --> RT[Render target 768×432] --> V[Ventana con letterbox]
```

Muestra qué se genera una sola vez al arrancar (como hoy) y el orden de dibujo de cada cuadro. Las piezas nuevas son el mapa de luz, que sustituye a la textura de oscuridad fija, y la capa de primer plano.

```mermaid
flowchart TD
  T15[015 Vista 384×216 + UI anclada] --> T16[016 Fuente OFL]
  T15 --> T17[017 Kit de estilo + mapa de luz]
  T17 --> T18[018 Autotiling y salientes]
  T18 --> T19[019 Biomas 1-3]
  T18 --> T20[020 Biomas 4-6]
  T18 --> T21[021 Biomas 7-9 + Tamoanchan + prólogo]
  T17 --> T22[022 Guerrero serpiente]
  T17 --> T23[023 Enemigos + Xólotl]
  T22 --> T24[024 Jefes]
  T16 --> T25[025 Pantallas y marcos]
```

Muestra el orden de los tickets. Los biomas, el protagonista y los enemigos pueden avanzar en paralelo una vez que existe el kit de estilo.

## Riesgos y preguntas abiertas

- **R1 — Fidelidad respecto al moodboard.**
  - **El riesgo:** las propuestas son ilustraciones generadas, no capturas de juego. El arte sigue siendo procedural en código, sin artista, así que se acercará en composición, paleta, luz y detalle, pero no será idéntico cuadro por cuadro.
  - **Mitigación:** el primer bioma que se termine (el nivel 1, propuesta 5) sirve de prueba piloto. Si el PO no queda conforme, se replantea antes de hacer los demás (p. ej. sprites PNG hechos a mano).
- **R2 — Cultural (P4 sigue abierto).** El guerrero serpiente, el tzompantli y las grecas son representación cultural sensible, y sigue sin haber revisor externo.
- **R3 — Rendimiento.** Más capas, más luces y más partículas. Se mide con el piloto automático: debe sostener 60 fps en la Mac del PO.
- **R4 — Ticket 013 abierto.** El rediseño no cambia la física, así que la medición de duración que hará el PO sigue valiendo. Se recomienda cerrar el 013 primero o en paralelo.
- **P1 — Tabla de biomas:** se aplica la tabla tal como está (aprobada con el VoBo del documento).
- **P2 — Hitbox de Tezcatlipoca:** solo crece el dibujo; el hitbox no cambia (no se toca el balance sin decisión explícita del PO).
- **P3 — Prólogo:** se redibuja con la propuesta 6 (atardecer con la pirámide), como dice la tabla.

## Impacto estimado

Tickets tentativos, en orden (se refinan con `nuevo-ticket` tras el VoBo):

| Ticket | Contenido | HU |
|---|---|---|
| 015 | Vista 384×216 y UI anclada a `VW/VH` | HU-1 |
| 016 | Fuente pixel condensada OFL | HU-2 |
| 017 | Kit de estilo (Ramp6, contorno, ruido) y mapa de luz | Base de HU-3 a HU-6 |
| 018 | Autotiling de 47 casos, salientes y paralaje con primer plano | HU-3 |
| 019 | Biomas 1–3. **El nivel 1 es el piloto de R1** | HU-4 |
| 020 | Biomas 4–6 | HU-4 |
| 021 | Biomas 7–9, Tamoanchan y prólogo | HU-4 |
| 022 | Protagonista guerrero serpiente con 64 combinaciones de equipo y animaciones | HU-5 |
| 023 | Los 7 enemigos y Xólotl | HU-6 |
| 024 | Los 3 jefes | HU-6 |
| 025 | Título, tarjetas, resumen y HUD con marcos ornamentales | HU-7 |
