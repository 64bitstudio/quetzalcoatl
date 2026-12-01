# Definición: Quetzalcóatl, mundo abierto del México antiguo

> Estado: **aprobado — VoBo del PO (2026-12-01)** sobre el alcance y el diseño, incluido el **VoBo dedicado del
> guardado v3 sin migración** (D9, regla 9). El estilo se revisó el mismo día tras los pilotos isométricos. Base documental:
> [`docs/investigacion/historia-mexica-para-el-rpg.md`](../investigacion/historia-mexica-para-el-rpg.md) y sus notas en
> `docs/investigacion/notas/`. Sustituye a [`rpg-cenital.md`](rpg-cenital.md) en lo narrativo y en el modelo de mundo;
> reusa sus sistemas.

## Resumen ejecutivo

El juego pasa de un RPG por zonas a un **RPG de acción de mundo abierto** sobre la historia del México prehispánico.
Quetzalcóatl, que creó a esta humanidad con los huesos del Mictlán y su sangre, **despierta en cada Fuego Nuevo** (cada
52 años) para ver qué ha sido de su creación, viaja como viento (Ehécatl) y tiene a su hermano Huitzilopochtli, dios de
los mexicas, como rival ambiguo.

- **El mundo:** la cuenca de México es fija y está hecha a mano, con Tenochtitlan como punto de inicio. Alrededor, las
  regiones se generan con una semilla distinta en cada partida.
- **El estilo:** **isométrico 2:1 inspirado en Age of Empires II** (perspectiva, densidad y color; sin copiar su arte
  ni su interfaz), con un mundo de vóxeles procedural, sol, sombras y agua con profundidad, personajes de vóxeles finos
  con indumentaria mexica, minimapa redondo, reloj del calendario y rastreador de misiones. El PO aprobó el piloto
  visual (ver D7).
- **El primer entregable** es un tramo jugable: el mundo abierto con semilla, el prólogo mítico (los huesos del Mictlán)
  y una era completa, la **fundación de Tenochtitlan (1325–1428)**.

## Objetivo de negocio

- Un juego que deje **recorrer la historia mexica** con respeto y rigor: de la fundación al imperio, con sus guerras,
  sus dioses, sus otros mundos y sus contradicciones.
- **Rejugable:** cada partida tiene otro mundo alrededor de una cuenca reconocible.
- **Crecer por eras:** después del tramo, cada era nueva es un paquete de contenido que se agrega sin rehacer el
  mundo.
- Reusar lo construido en los tickets 026–059 (motor, combate, compañeros, guion, escenas, misiones, finales, economía,
  audio, arte de personajes) para que el esfuerzo vaya al mundo y al contenido.

**Usuarios:** jugadores de RPG de acción y exploración (estilo Zelda / Secret of Mana / la referencia del PO) con
interés en la historia y la mitología de México. El PO revisa la narrativa por era.

## Decisiones ya tomadas por el PO (2026-12-01)

| # | Decisión | Elegido |
|---|---|---|
| P1 | Marco narrativo | Quetzalcóatl, creador que despierta en cada Fuego Nuevo; viaja como viento; Huitzilopochtli como hermano rival. |
| P2 | Qué es fijo y qué se genera | La cuenca de México (5 lagos, Tenochtitlan, ciudades, calzadas, volcanes) es fija; el resto se genera con semilla. |
| P3 | Primer entregable | Tramo jugable: mundo abierto + cuenca + Tenochtitlan + prólogo mítico + una era. |
| P4 | Combate | Contra humanos se somete y se captura; el rango y el atuendo cambian con cada cautivo. Contra dioses y criaturas se pelea como hoy. |
| P5 | Era del tramo | La fundación de Tenochtitlan (1325–1428). |
| P6 | Estilo visual | ~~Luminoso como la referencia~~ → **isométrico 2:1 inspirado en Age of Empires II**, arte procedural en código, con minimapa, reloj y rastreador. El PO aprobó el piloto visual tal como quedó; los detalles finos de los personajes se corrigen con el gameplay. |
| P7 | Llegada española | Solo una escena de contexto al final del juego, sin jefe español jugable y sin el mito Quetzalcóatl = Cortés. |
| P8 | El RPG actual | Se reusa el motor; la historia en 3 actos, Tamoanchan como aldea y los mapas por zonas se sustituyen (quedan en una etiqueta git). |

## Alcance

### Incluye (tramo jugable)

- **Mundo abierto continuo** sin pantallas de carga entre regiones, dividido en trozos que se generan y se dibujan al
  acercarse.
- **La cuenca fija:**
  - los cinco lagos (Zumpango, Xaltocan, Texcoco, Xochimilco y Chalco), con agua salobre al centro y dulce al sur;
  - las ciudades del valle de 1325: Azcapotzalco, Tlacopan, Culhuacan, Texcoco, Xochimilco, Chalco y Coyoacán;
  - el cerro de Chapultepec, los volcanes y los pasos.
- **Tenochtitlan como punto de inicio:** el islote que crece por obras a lo largo de la era. Tlatelolco al lado.
- **El anillo generado con semilla:**
  - Regiones con su bioma: el semidesierto chichimeca al norte, los pinares del oeste, la tierra caliente al sur y las
    tierras altas del este, tras los volcanes.
  - **Anclas** que siempre aparecen en el mismo rumbo y a una distancia parecida: Teotihuacan en ruinas al NE, Tula en
    ruinas al N, Xochicalco al S y Cholula al E. La semilla varía lo demás: aldeas, caminos, cuevas, campamentos,
    recursos y enemigos.
- **Prólogo mítico, en la dimensión del Mictlán:** el robo de los huesos preciosos (el caracol sin agujeros, los gusanos
  y las abejas, las codornices, la caída de los huesos). Reusa el generador de mazmorras y la historia de los nueve pasos.
- **La era de la fundación (1325–1428):**
  - Quetzalcóatl despierta y encuentra a los mexicas llegando al islote.
  - Arcos: la fundación y las chinampas; el tributo a Azcapotzalco; la separación de Tlatelolco; Acamapichtli, el tlatoani
    de linaje culhua; la muerte de Chimalpopoca a manos de Maxtla.
  - Cierra con la guerra tepaneca, que abre la siguiente era: la Triple Alianza.
- **Combate por captura** contra humanos, con rangos y atuendos. Las criaturas y los dioses se pelean como hoy.
- **Movimiento de viento (Ehécatl):** ráfaga para cruzar rápido y planeo corto. Viaje rápido entre altares despiertos.
- **Reloj del mundo:**
  - el día y la noche, con la luz;
  - el día del tonalpohualli (número y signo), que se ve en el HUD;
  - los cinco días nemontemi y el Fuego Nuevo como cambio de era.
- **HUD de la referencia:**
  - minimapa redondo con niebla de lo no explorado;
  - mapa completo del mundo;
  - reloj del calendario;
  - rastreador de la misión activa;
  - vida y tonalli del héroe y del grupo.
- **Estilo isométrico (D7):** motor de render isométrico 2:1 con mundo de vóxeles (1 casilla = 8 vóxeles), luz solar,
  sombras proyectadas, oclusión ambiental y agua con profundidad, lirios y espuma; piezas procedurales de la cuenca
  (templos, casas de adobe y estuco, jacales, chinampas, calzadas, canales, ahuejotes, magueyes, tule); personajes de
  vóxeles finos (4 por vóxel del mundo) con animación.
- **Códice-glosario en el juego:** cada lugar, dios y suceso marcado como *arqueológico*, *tradicional* o *mítico*, y
  las libertades creativas declaradas como tales.
- **Guardado v3:**
  - la semilla del mundo;
  - la era y el año;
  - lo explorado;
  - los cambios del mundo (cofres abiertos, obras);
  - el resto de la aventura (héroe, grupo, misiones, banderas).

### No incluye (por ahora)

- Las otras eras: peregrinación (como recuerdo), Triple Alianza, la hambruna de 1 Conejo, Tlatelolco 1473, el Templo
  Mayor 1487 y el epílogo de 1519–1521. Llegan por tickets después del tramo.
- Las otras dimensiones (Tlalocan, la casa del Sol, Tamoanchan, Omeyocan y los 13 cielos, las ruinas de los cuatro
  soles) más allá del Mictlán del prólogo.
- El mundo maya. Si llega, será como otra tradición, con sus propios nombres (Kukulkán), nunca como "más Quetzalcóatl".
- Multijugador, control con gamepad (decisión de teclado vigente) y voces habladas.
- Un editor de mapas o de guion con interfaz.

## Historias de Usuario

### HU-1: Un mundo distinto en cada partida, con la cuenca de siempre
Como jugador, quiero que cada aventura nueva tenga un mundo distinto alrededor de una cuenca reconocible, para explorar
algo nuevo sin perder la geografía histórica.

Criterios de aceptación:
- Dado una semilla, cuando genero el mundo dos veces, entonces sale idéntico (prueba de determinismo).
- Dadas dos semillas distintas, cuando genero el mundo, entonces las regiones de fuera de la cuenca difieren y la cuenca
  es idéntica, celda por celda.
- Dada cualquier semilla, cuando reviso las anclas (Teotihuacan, Tula, Xochicalco y Cholula), entonces cada una está en
  su rumbo respecto a Tenochtitlan, ±20°, y dentro de su rango de distancia.
- Dada cualquier semilla, cuando hago un relleno por inundación desde Tenochtitlan, entonces toda ancla y toda aldea son
  alcanzables a pie o por calzada (prueba con 200 semillas).
- Dado el mundo abierto, cuando camino de una región a otra, entonces no hay pantalla de carga y el juego mantiene
  60 cuadros por segundo con un presupuesto de horneado de 8 ms por cuadro.

### HU-2: Saber dónde estoy y a dónde voy
Como jugador, quiero un minimapa, un mapa del mundo y un rastreador de misiones, para orientarme en un mundo grande.

Criterios de aceptación:
- Dado que exploro, cuando abro el mapa, entonces veo lo que ya recorrí y la niebla cubre lo demás. Lo explorado se
  guarda.
- Dada una misión activa, cuando la sigo, entonces el rastreador muestra su objetivo y el minimapa marca la dirección.
- Dado el minimapa, cuando me muevo, entonces queda orientado igual que la cámara isométrica, centrado en el héroe,
  con los cuatro rumbos en sus colores mexicas (oriente rojo, norte negro, poniente blanco, sur azul), y muestra agua,
  caminos, ciudades y anclas descubiertas.

### HU-3: El tiempo del mundo es el calendario
Como jugador, quiero ver el día y la noche y el día del tonalpohualli, para sentir el tiempo mexica.

Criterios de aceptación:
- Dado el reloj, cuando pasa un día de juego, entonces avanza el signo y el número del tonalpohualli (260 días) y el
  xiuhpohualli (365, con los 5 nemontemi). Prueba de la cuenta contra fechas conocidas.
- Dada la noche, cuando cae, entonces la luz del mundo baja y las antorchas y el aura del héroe alumbran.
- Dado el fin de un ciclo de 52 años, cuando llega el Fuego Nuevo, entonces corre la escena de cambio de era (en el
  tramo, al final de la era de la fundación).

### HU-4: Robar los huesos preciosos
Como jugador, quiero vivir el mito del robo de los huesos en el Mictlán, para entender quién es Quetzalcóatl y por qué
le importa esta humanidad.

Criterios de aceptación:
- Dado el inicio de una aventura, cuando empieza el prólogo, entonces bajo al Mictlán y cruzo sus pasos con Xólotl.
- Dado Mictlantecuhtli, cuando me pide tocar el caracol sin agujeros, entonces lo resuelvo con astucia (los gusanos y
  las abejas), no a golpes, y huyo con los huesos.
- Dada la caída de los huesos por las codornices, cuando termina el prólogo, entonces una escena muestra la creación de
  la gente del Quinto Sol y Quetzalcóatl duerme hasta su despertar en la cuenca.

### HU-5: La fundación de Tenochtitlan
Como jugador, quiero ver a los mexicas fundar su ciudad y crecer bajo Azcapotzalco, para recorrer ese siglo de su
historia.

Criterios de aceptación:
- Dado el despertar, cuando llego al islote, entonces veo a los mexicas fundar la ciudad. El águila sobre el nopal se
  presenta como símbolo, y el glosario lo dice.
- Dadas las misiones de la era, cuando las cumplo, entonces Tenochtitlan crece por obras visibles (chinampas, templo,
  calzada) y el año avanza por hitos: 1325, 1337 (Tlatelolco), 1376 (Acamapichtli) y 1426–1428 (Maxtla).
- Dadas al menos 3 decisiones mayores de la era, cuando decido, entonces cada una cambia un compañero, una misión, un
  diálogo o el estado de la ciudad en la siguiente era.
- Dado el fin de la era, cuando estalla la guerra tepaneca, entonces termina el tramo con el Fuego Nuevo y la escena de
  la siguiente era.
- Dado el piloto en modo dios, cuando juega la era de principio a fin, entonces llega al cierre (prueba de punta a
  punta).

### HU-6: Capturar en vez de matar
Como jugador, quiero someter y capturar a los guerreros enemigos, para subir de rango como un guerrero mexica.

Criterios de aceptación:
- Dado un enemigo humano sin vida, cuando cae, entonces queda rendido, no muerto, y puedo capturarlo con la tecla de
  acción.
- Dado un número de capturas, cuando alcanzo el umbral, entonces subo de rango y mi atuendo cambia. Los umbrales
  quedan en datos y se verifican con la fuente (Hassig) antes de cerrar.
- Dadas las criaturas y los dioses, cuando peleo, entonces el combate es el de hoy (derrotar).
- Dado un cautivo, cuando lo llevo a la ciudad, entonces el juego no muestra el sacrificio como espectáculo: lo
  menciona con su sentido religioso, fuera de cuadro.

### HU-7: Viajar como el viento
Como Quetzalcóatl-Ehécatl, quiero moverme como viento, para que recorrer un mundo grande sea parte del personaje.

Criterios de aceptación:
- Dado el movimiento, cuando uso la ráfaga, entonces avanzo rápido en línea recta con un enfriamiento.
- Dado un desnivel o el agua estrecha, cuando planeo, entonces cruzo una distancia corta.
- Dado un altar despierto, cuando lo activo, entonces puedo viajar a cualquier otro altar despierto.

### HU-8: Lo que es historia, lo que es mito
Como jugador, quiero un códice que me diga qué es arqueología, qué es tradición y qué es mito, para aprender sin
confundir la ficción con la historia.

Criterios de aceptación:
- Dado un lugar, dios o suceso nuevo, cuando lo encuentro, entonces se agrega al códice con su etiqueta y su fuente.
- Dado el validador de contenido, cuando corre, entonces toda entrada del códice tiene etiqueta y toda referencia del
  guion existe.

## Diseño técnico

### D1. Mundo por trozos
- El mundo es una cuadrícula de **casillas** dividida en **trozos de 32×32 casillas**. Tamaño propuesto: **1024×1024
  casillas**, con la cuenca en el centro en unos **256×192**. Cada casilla tiene tipo de suelo y altura; lo que se
  dibuja son vóxeles (8 por casilla de lado) que las **piezas** (templo, casa, chinampa, árbol…) generan a partir de
  las casillas (ver D7). La colisión y el A* siguen siendo por casilla, con altura.
- **Generación pura por trozo:** `trozo(semilla, cx, cy) -> celdas`. El mismo trozo sale siempre igual, sin depender
  del orden de visita. Lo que el jugador cambia (cofres abiertos, obras) se guarda aparte, como diferencias.
- **Por qué:** generar todo al inicio costaría memoria y segundos de espera; por trozos, el costo es de lo que se ve.
  **Tradeoff:** las estructuras que cruzan trozos (ríos, caminos, ciudades) tienen que decidirse a escala de región
  antes del trozo. Por eso la generación tiene dos pasos: primero un **plan de región** (biomas, anclas, caminos y ríos
  en una rejilla gruesa) y después el **detalle por trozo**.
- La colisión, el A* de los compañeros y el piloto usan el mismo `trait Grid` de hoy, ahora sobre el mundo por trozos.

### D2. La cuenca fija
- La cuenca es un mapa a mano en `assets/mundo/cuenca.txt` (el formato de zona actual ampliado) que se estampa en el
  centro del mundo antes de cualquier detalle generado.
- **Lo que cambia con la era:** el estado de las ciudades sale de **obras condicionadas por era**, el mecanismo `obra`
  del ticket 055. Así, el islote de 1325 crece hasta la ciudad.
- **Tradeoff:** hacerla a mano cuesta horas de diseño, pero garantiza la geografía histórica que pide el PO y es lo que
  el jugador reconocerá.

### D3. Anclas y regiones
- Las anclas tienen rumbo y rango de distancia en datos (`assets/mundo/anclas.ron`), sacados de la tabla de la
  investigación. La semilla mueve cada ancla dentro de su margen y genera su entorno.
- **Regiones:** cada una con su bioma, enemigos, recursos y tema musical.
- **Caminos:** las rutas pochtecas son los caminos principales que la generación traza entre la cuenca y las anclas.

### D4. Dimensiones e interiores
- El Mictlán y los interiores (templos, cuevas) son **mundos aparte**, con el sistema actual de zonas y mazmorras
  generadas. Se entra por un portal del mundo abierto.
- **Tradeoff:** mantener las zonas para las dimensiones permite reusar todo lo de los tickets 040–044 en vez de meter
  mazmorras dentro del mundo continuo.

### D5. Tiempo y eras
- Un **reloj del mundo** dentro de `World`:
  - un minuto real equivale a una hora de juego (ajustable en datos);
  - el día del calendario se calcula con la cuenta de `calendar.rs`.
- **Eras:** una era es un paquete de datos con su año de inicio, sus obras, sus misiones, sus escenas y sus enemigos.
  El Fuego Nuevo es la transición: guarda, cambia de era y corre su escena.
- El año avanza por hitos de la historia de la era, no con el reloj diario, para respetar las fechas de la crónica.

### D6. Combate por captura
- Los enemigos humanos tienen un estado **Rendido** al quedarse sin vida.
- **Capturar:** una acción cerca del rendido lo captura y suma al contador.
- **Rangos:** los umbrales y atuendos van en datos (`assets/datos/rangos.ron`). El arte del héroe recibe el atuendo por
  rango con el sistema de sets del ticket 037.
- Las criaturas y los dioses no tienen estado Rendido.

### D7. Arte isométrico de vóxeles (piloto aprobado por el PO, 2026-12-01)
- **Referencia:** el piloto en `tools/piloto-iso/` (programa aparte, no forma parte del juego) y sus capturas en
  `docs/definiciones/img/`. El PO aprobó el mundo y la interfaz tal como están; los detalles de los personajes se
  corrigen con el gameplay (anotado en `docs/PENDIENTES.md`).
- **Proyección:** isométrica 2:1, cámara fija. Resolución interna 960×540 escalada ×2 a 1920×1080. Un vóxel del mundo
  mide 8×4 px en su cara superior (interna).
- **Mundo:** vóxeles con material; luz de sol con sombras proyectadas, oclusión ambiental, cielo frío en las sombras,
  contorno suave en los cambios de profundidad, agua con color por profundidad, destellos, espuma en la orilla y lirios.
- **Personajes:** modelos de vóxeles finos (4 por vóxel del mundo), construidos en código por piezas (cuerpo, pelo,
  tilmatli, máxtlatl, huipil, cueitl, yelmos de jaguar y águila, chimalli, macuahuitl…), con contorno oscuro para
  separarse del fondo. El héroe se dibuja algo más grande que el resto.
- **Tiempo real (decisión técnica clave):** el piloto traza rayos en CPU y tarda ~1.5 s por cuadro, así que **no** se
  traza en vivo. Se hace como los juegos isométricos clásicos, con **horneado**:
  - cada trozo se hornea una vez (con su luz y sombras) a una textura de color y otra de profundidad, en segundo plano
    y con el presupuesto de 8 ms por cuadro;
  - cada personaje se hornea a sprites (color + profundidad) por dirección (8) y cuadro de animación al cargar;
  - un shader de macroquad compone trozos y sprites comparando profundidad, para que un personaje detrás de un templo
    quede tapado (y se dibuje su silueta, como ayuda de lectura);
  - el día y la noche tiñen la imagen horneada y suman la luz de antorchas y braseros (`light.rs`); las sombras del sol
    quedan fijas en el horneado.
- **Tradeoff:** el horneado da calidad de trazado a 60 cuadros por segundo, a cambio de memoria (unas pocas texturas
  por trozo visible) y de sombras de sol fijas. Cambiar una obra rehornea solo su trozo.
- **Riesgo:** R1 (volumen de piezas) y R2 (memoria y tiempo de horneado); el ticket del motor mide ambos antes de
  producir el resto del arte.
- **Sin copiar AoE2:** se toma la perspectiva, la densidad y la saturación; los edificios, la gente, la flora y la
  interfaz son propios y siguen la investigación (la cuenca tiene ahuejotes, magueyes y tule, no palmeras).

### D8. HUD (según la maqueta aprobada)
- **Paleta:** paneles de obsidiana translúcidos con marco de oro, acentos jade y almagre; fuente Jersey 10.
- **Arriba a la izquierda:** retrato del héroe, vida, tonalli y el rombo de cautivos; debajo, el grupo.
- **Arriba al centro:** el letrero del lugar al entrar a una región o ciudad.
- **Arriba a la derecha:** minimapa redondo, orientado como la cámara, con niebla y los cuatro rumbos de color;
  debajo, el reloj (arco del sol, día del tonalpohualli, veintena y año) y el rastreador de misiones con la distancia
  al objetivo.
- **Abajo:** barra de habilidades con tecla y recarga; avisos del códice a la izquierda; etiqueta con nombre y
  "E · Hablar" sobre el personaje cercano.
- **Minimapa y mapa:** se dibujan desde el plan de región y los trozos explorados, en una textura que se actualiza al
  explorar.

### D9. Guardado v3 (rompe compatibilidad, regla 9)
- **Qué guarda:** semilla, era y año, trozos explorados (un mapa de bits), diferencias del mundo y lo demás de la
  aventura.
- **Las aventuras v2** (las del RPG por zonas) **no se migran**: su mundo y su historia ya no existen. Se respaldan
  como `.v2.bak`, igual que se hizo con las v1.
- Este punto pide **VoBo dedicado del PO**.

### D10. Qué se reusa y qué se retira
- **Se reusa:**
  - el combate, los enemigos y los guardianes;
  - los compañeros y su IA;
  - el guion, las escenas, las misiones, los finales y el validador;
  - el inventario, la economía y el tianguis (se mudan a Tlatelolco);
  - la música y los efectos;
  - la luz de antorchas y braseros (`light.rs`) para la noche;
  - el generador de mazmorras para el Mictlán;
  - el guardado (estructura).
- **Se retira:**
  - la historia en 3 actos;
  - Tamoanchan como aldea;
  - las zonas `tollan`, `tlalocan`, `teotihuacan`, `sala5` y similares como mapas;
  - las 17 secundarias atadas a esas zonas (se reescriben en el mundo nuevo).

  - el arte cenital de personajes, terreno y escenario (se sustituye por el isométrico de D7).

  Todo eso queda en la etiqueta git `v-zonas`.

### D11. Pruebas
- Determinismo de la generación, anclas en su rumbo y alcanzabilidad desde Tenochtitlan con 200 semillas.
- La cuenta del calendario contra fechas conocidas, el combate por captura y los rangos.
- El piloto en modo dios por la era completa y por el prólogo.
- Rendimiento: medición del presupuesto de horneado, la memoria de texturas y los cuadros por segundo.
- Arte: el horneado de un trozo es determinista (mismo resultado con la misma semilla) y la composición por
  profundidad tapa bien a un personaje detrás de un edificio (prueba con imagen de referencia).
- Los validadores actuales (guion, escenas, misiones, glifos), más el del códice.

## Diagramas

```mermaid
flowchart TD
    S[Semilla de la aventura] --> P[Plan de región<br/>biomas, anclas, ríos, caminos pochtecas]
    C[(cuenca.txt<br/>fija, hecha a mano)] --> M[Mundo]
    P --> T[Detalle por trozo 32×32<br/>pura: semilla + coordenadas]
    T --> M
    E[(Era actual<br/>obras, misiones, enemigos)] --> M
    D[(Diferencias guardadas<br/>cofres, obras, explorado)] --> M
    M --> R[Horneado del terreno<br/>8 ms por cuadro]
    M --> G[Colisión y A*<br/>trait Grid]
    M --> H[Minimapa y mapa]
    M -. portal .-> X[Dimensiones e interiores<br/>Mictlán, templos: zonas actuales]
```
De dónde sale el mundo. La cuenca y la era son fijas, la semilla solo decide lo de alrededor y el jugador solo deja
diferencias. Las dimensiones siguen el sistema de zonas actual.

```mermaid
flowchart LR
    PR[Prólogo<br/>Mictlán: los huesos] --> F1[Despertar en la cuenca<br/>1325]
    F1 --> A1[Fundación<br/>chinampas, templo]
    A1 --> A2[Tributo a Azcapotzalco<br/>Tlatelolco 1337]
    A2 --> A3[Acamapichtli 1376]
    A3 --> A4[Maxtla y Chimalpopoca<br/>1426–1428]
    A4 --> FN[Fuego Nuevo<br/>fin del tramo]
    FN -. siguientes eras .-> N[Triple Alianza, hambruna,<br/>Tlatelolco 1473, Templo Mayor,<br/>epílogo de contexto]
```
El recorrido del tramo jugable y cómo se conecta con las eras que vienen después.

```mermaid
stateDiagram-v2
    [*] --> Peleando
    Peleando --> Rendido: humano sin vida
    Peleando --> Derrotado: criatura o dios sin vida
    Rendido --> Capturado: acción de captura
    Rendido --> Huye: tiempo sin capturar
    Capturado --> [*]: +1 captura, rango y atuendo
    Derrotado --> [*]
```
El combate por captura contra humanos frente al combate de siempre contra criaturas y dioses.

## Salvaguardas culturales (requisitos)

Vienen de la investigación (sección 6 del informe) y se tratan como criterios de aceptación de todos los tickets:

1. Decir **mexica** y el nombre de cada altépetl, no "azteca" a secas.
2. El sacrificio aparece con su **sentido religioso y sin gore**. Las cifras son las arqueológicas, no las de los
   cronistas.
3. **No mezclar** lo maya con lo mexica.
4. **No hay un arco de conquistador** ni destrucción de templos como diversión.
5. El mito **Quetzalcóatl = Cortés** no se reproduce. Si aparece, es como propaganda dentro de la ficción.
6. Se muestra la **pluralidad de pueblos**: tepanecas, culhuas, tlatelolcas, chichimecas.
7. Se busca **asesoría externa** (INAH/UNAM, hablantes de náhuatl) antes de dar por buena la narrativa (riesgo P4,
   vigente).

## Riesgos y preguntas abiertas

- **R1. Volumen de arte.** El estilo isométrico pide rehacer todo el arte del mundo y de los personajes como piezas de
  vóxeles. Se mitiga con el piloto ya aprobado (las piezas de la cuenca existen como referencia) y con piezas
  reutilizables y parametrizadas por semilla.
- **R2. Rendimiento del mundo abierto** en macroquad. El trazado del piloto no es de tiempo real (~1.5 s por cuadro);
  se mitiga con el horneado por trozos y de sprites (D7) y con presupuesto y prueba de cuadros por segundo. Si el
  horneado de un trozo no cabe en el presupuesto, se baja la resolución del horneado lejano o se precalcula al
  generar el mundo.
- **R6. Parecido con Age of Empires II.** La inspiración es de perspectiva y densidad; nada de su arte, unidades ni
  interfaz se reproduce. La arquitectura y la indumentaria salen de la investigación.
- **R3. Protagonista pasivo.** En una era histórica, Quetzalcóatl atestigua más que gobierna. Las misiones deben darle
  agencia propia: proteger, guiar con el viento, pelear con dioses y con Huitzilopochtli.
- **R4. Volumen narrativo.** Cada era es un paquete grande. El tramo tiene una sola para medir antes de seguir.
- **R5. Fuentes coloniales y contradictorias.** Se declara qué versión se usa (por ejemplo, Chapultepec y Tizapán en
  1299) y el códice lo dice.
- **Preguntas abiertas para el PO (no bloquean el VoBo del alcance; se resuelven en los tickets de contenido):**
  1. **El despertar.** ¿Quetzalcóatl despierta en la fundación (1325) aunque el Fuego Nuevo más cercano sea el de 1351?
     *Propuesta:* el primer despertar es la fundación (libertad creativa declarada en el códice) y los siguientes son en
     cada Fuego Nuevo.
  2. **Compañeros de la era.** *Propuesta:* Xólotl, el gemelo, desde el prólogo; un sacerdote mexica, Quetzalcóatl
     Tlamacazqui, como compañero humano; Huitzilopochtli no es compañero.
  3. **Huitzilopochtli.** *Propuesta:* rival ambiguo, con un enfrentamiento simbólico en la era, sin derrotarlo, porque
     es el dios del pueblo que el jugador acompaña.
- **Gamepad:** sigue fuera (decisión de teclado vigente).

## Impacto estimado (tickets tentativos)

> Desglosado tras el VoBo en los tickets **060–076** de `pending/`. El orden cambia respecto a esta lista: el retiro de
> las zonas (067) va después del mundo nuevo, para que el juego nunca quede sin algo jugable.

1. **Etiqueta `v-zonas`** y retiro de la historia y las zonas actuales (D10).
2. **Mundo por trozos:** plan de región, detalle por trozo y colisión en el mundo continuo (D1).
3. **La cuenca fija** a mano, con las ciudades de 1325 y las obras por era (D2).
4. **Anclas, regiones, biomas y caminos pochtecas** con semilla, con las pruebas de alcanzabilidad (D3).
5. **Motor isométrico:** mundo de vóxeles, horneado de trozos (color + profundidad) con luz, sombras y agua, cámara,
   composición por profundidad con shader y colisión con alturas (D7). Mide memoria y cuadros por segundo.
6. **Piezas de la cuenca y de los biomas** en vóxeles: terreno, agua, vegetación, templos, casas, chinampas, calzadas
   (D7), a partir del piloto aprobado.
7. **Personajes de vóxeles finos:** modelos por piezas, horneado a sprites en 8 direcciones y animación (caminar,
   atacar, capturar), más las correcciones pendientes del piloto (D7).
8. **HUD:** minimapa, mapa del mundo con niebla y rastreador de misiones, según la maqueta (D8).
9. **Reloj del mundo:** día y noche, tonalpohualli, xiuhpohualli y el Fuego Nuevo (D5).
10. **Movimiento de viento:** ráfaga, planeo y viaje entre altares (HU-7).
11. **Combate por captura** y rangos con atuendos (D6).
12. **Dimensiones como mundos aparte**, con portales desde el mundo abierto (D4).
13. **Prólogo mítico** en el Mictlán: los huesos preciosos (HU-4).
14. **Era de la fundación:** guion, escenas, misiones y obras de Tenochtitlan (HU-5), con revisión del PO.
15. **Códice-glosario** con etiquetas y su validador (HU-8).
16. **Guardado v3** con respaldo de las v2 (D9), con VoBo dedicado del PO.
17. **Balance y piloto del tramo**, con medición de la duración con el registro de partida.
