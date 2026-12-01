# Pendientes para revisar con el PO

Lista viva de cosas que salen durante el trabajo y que no bloquean el ticket en curso. Se revisan todas juntas al final.

## Personajes del piloto isométrico (2026-12-01, se corrigen con el gameplay, decisión del PO)

El PO aprobó el mundo y la interfaz del piloto (`tools/piloto-iso/`). Los personajes quedan para el ticket de
personajes de vóxeles finos, cuando ya haya animación:

- ~~**El héroe:** el gorro cónico amarillo pesa mucho y la cara negra con la máscara roja se lee poco de lejos.~~ 065: gorro más bajo y angosto, ojos blancos grandes y cejas doradas.
- ~~**Guerreros águila y jaguar:** de perfil se confunden.~~ 065: el águila lleva yelmo blanco con pico grande; el jaguar, más rosetas.
- **Lanzas y bastones:** con vóxeles finos ya no se leen como postes; falta verlo en movimiento con el combate (071).
- ~~**Tamaño:** en la vista completa la gente se ve pequeña.~~ 065: escala 3.2 → 2.85 (gente) y 2.7 → 2.5 (héroe), un ~12 % más grandes.
- ~~**Animación:** las figuras están quietas.~~ 065: quieto, caminar, atacar, capturar y rendido, en 8 direcciones (revisar la hoja `docs/capturas/065-hoja-personajes.png`).

## Para la revisión final (por prioridad, 2026-11-30)

1. **Duración de la historia (058) frente a la meta de 8–12 h.**
   - **Medición:** la prueba `the_main_story_duration_is_measured_and_logged` hace que el piloto, sin modo dios, limpie las 9 mazmorras subiendo de nivel solo con lo que gana. Un jugador perfecto tarda unos **87 min (1.5 h)** en la historia principal:
     - 13 min de combate;
     - 20 de caminar entre salas;
     - 9 de muertes;
     - 10 de lectura (9 184 caracteres);
     - 35 de superficie.

     Con un factor humano razonable (×2.5) y las secundarias, el estimado es de **4 a 5 h**, por debajo de la meta.
   - **Opciones (decide el PO):**
     - (a) aceptar una v1 más corta y ajustar la meta;
     - (b) alargar las mazmorras (más salas y oleadas en los niveles hondos, guardianes más duros);
     - (c) más contenido (secundarias que pidan repetir mazmorras, una región más, materiales que obliguen a volver);
     - (d) una combinación.

     No se infló la vida de los enemigos para llegar al número: sería alargar, no equilibrar.
   - **Decisión del PO (2026-12-01): playtest primero.** Nada cambia hasta tener los tiempos reales del registro de partida.
2. **Playtest del PO con el registro de partida (058).**
   - La pestaña Estado muestra el tiempo por acto; el JSON de la ranura guarda `registro`: tiempo por acto, en mazmorra, en superficie y en historia, y muertes por nivel.
   - Con eso se calibra el factor humano de arriba y se cierra el 058.
3. ~~**Retirar el código del plataformas.**~~ **Hecho en el ticket 059** (decisión del PO, 2026-12-01). Lo que sigue es el texto original.
   - El RPG ya es el juego por omisión (058); el plataformas solo se abre con `QZ_JUEGO=plataformas` y está completo en la etiqueta `v-plataformas`.
   - **Propuesta:** un ticket aparte para borrar sus módulos (`game`, `player`, `combat`, `level`, `rooms`, `descent`, `hazards`, `boss`, `run`, `village`, `refuge`, `xolotl`, `flow`, `ui`, `render`, `meta`, `dialogue`…) y sus pruebas. Se conservan los que usa el RPG.
   - No se hizo sin VoBo.
4. **Narrativa en borrador** (actos 1–3, secundarias, aldea y escenas): resúmenes en `docs/historia/`. Junto con el riesgo cultural P4 (no hay revisor externo).
5. **Escuchar el audio** (056): Claude no puede oírlo.
6. **Decisiones chicas:**
   - el nombre del artesano;
   - los modificadores del Tonalli del día;
   - la orden de inicio de los compañeros;
   - el arte reusado (macehual con tinte, templo rojo en Tollan y Teotihuacan);
   - la grafía Itztépetl/Iztépetl;
   - la trampa de lava.

   Todas están en la lista de abajo.

## Vigente tras el pivote a RPG (2026-11-30)

- ~~**Tianguis:** ahora entra en el ticket 055~~ hecho en el 055; ~~Mictecacíhuatl compañera condicional~~ hecho (047/053).
- **Audio (056):** los 11 temas y los efectos del RPG están hechos y probados por código (cobertura, que no sean mudos ni iguales, fundido sin cortes), pero **nadie los ha escuchado**. Claude no puede oírlos: falta que el PO los escuche y diga si suenan bien.
- **Balance de dones:** se adaptaron en el 042. El balance fino depende del playtest (punto 2 de arriba).
- **Visual del rediseño por revisar jugando** (sección "Rediseño visual"): sigue aplicando a la fuente, la luz y los marcos. Los biomas laterales se rehacen en cenital (029/041).
- **Narrativa de Tamoanchan (007):** migrada al motor de guion (048). Se revisa con los actos (punto 4 de arriba).

- **Compañeros (047):** con la orden "seguir" (la de inicio) se defienden de lo que tengan a menos de 36 px; antes no peleaban nunca. Revisar si se prefiere otra orden de inicio.
- **Guion (048):**
  - Diálogos nuevos en borrador para revisar: la primera decisión con Cihuacóatl (`c08`: pedir los huesos con respeto o arrebatarlos, bandera `trato_mictlan`) y lo que dice Xólotl de cada rama (`x06`, `x07`).
  - Se ajustó una línea migrada: `x01` decía "dime: Q" (controles del plataformas); ahora menciona G (órdenes) y Q (mando).
  - ~~Nadie escribe la bandera `habitantes`~~: la escriben las escenas finales (053). Los primeros humanos y `c03`, `x05`, `m01` y `m02` salen después del final, y en Tamoanchan se levantan sus casas (055).
  - `Victorias` solo llega a 1 (vencer a Mictlantecuhtli), así que `e04` ("dos veces") no sale.

- **Acto 1 (051):** borrador completo para revisar en `docs/historia/acto1.md`. Incluye las regiones Tollan y Tlalocan, tres decisiones mayores y las escenas. Las regiones usan arte existente: el templo de Tollan es el mismo templo rojo de Tamoanchan y no hay atlantes con arte propio (son estelas).
- **Acto 2 (052):** borrador para revisar en `docs/historia/acto2.md`. En Teotihuacan, los templos menores reusan la casa de paja y las pirámides el templo rojo de Tamoanchan.
- **Acto 3 y finales (053):** borrador para revisar en `docs/historia/acto3.md`, con la regla de los 3 finales y el peso de cada decisión. Revisar también la grafía "Itztépetl" (texto) frente a "Iztépetl" (nombre del nivel 3).
- **Secundarias (054):** borrador para revisar en `docs/historia/secundarias.md`. Los habitantes nuevos (viejo tolteca, tlaloque, sacerdote) reusan la figura del macehual con tinte.
- **Piloto contra Mictlantecuhtli (054):** con algunas semillas de mazmorra el piloto de pruebas no vence al guardián del nivel 9 en 10 minutos de juego. Pasó una vez en las pruebas de historia, que ahora fijan la semilla. En la medición del 058, sin modo dios y con la semilla 21, el piloto sí lo vence. Queda abierto si es el piloto o la sala con otras semillas.
- **Mejora (regla 10):** una prueba que entra a una mazmorra sin fijar `semilla` toma la del reloj y se vuelve aleatoria. Se puede vigilar con un `debug_assert` en `base_seed` cuando corre en pruebas, o con un grep en el gate de QA.
- **Economía (055):**
  - El "herrero" de la definición es un **artesano de obsidiana**, más fiel al mundo mexica; revisar el nombre.
  - Las mejoras se guardan por id de pieza: dos copias de la misma pieza comparten nivel.
  - Precios, stock por acto y costos de mejora en `objetos.ron` y `economy.rs`, para el balance (058).
  - Los habitantes nuevos (pochteca y artesano) reusan la figura del macehual con tinte.
- **Mazmorra del día (057):** no aplica los modificadores de los 20 signos del Tonalli del plataformas (más vida a los enemigos, ráfagas, etc.). Solo nombra el día. Decidir si se quieren. El récord es local, sin línea para compartir.
- **Misiones (050):** la misión de ejemplo "La ofrenda del metate" (`c09`, `c10`; ofrecer maíz o cacao) es borrador. Hay 17 secundarias desde el 054.
- **Escenas (049):** la escena de inicio (`inicio`, aventura nueva) es borrador para revisar. ~~El comando `Sonido` aún no suena~~: suena desde el 056.

- **Trampa de "lava que crece" (035):** no se hizo; la fumarola cubre el peligro de fuego. Decidir si se quiere aparte.

## Decisiones abiertas de la definición

- ~~P7, P8, P9~~ resueltas el 2026-11-29 (teclado en v1; narrativa borrador de Claude; prólogo jugable corto).
- **Revisar la narrativa** escrita para Tamoanchan (ticket 007) — es borrador.
- **P4 — Revisión cultural:** no hay revisor externo de nombres/representación; sigue como riesgo.

## Infra y proceso

- **SonarQube:** bloqueado hasta que se genere `SONARQUBE_CLI_TOKEN_VM` en `~/dev-infra/.env`.
- **CI/Jenkins:** decidido "sin CI ni infra" por ahora; reconsiderar `bootstrap-project-branches.sh` + Jenkinsfile más adelante.
- **Mejora de hook (regla 10):** el QA post-merge avisa "no hay CI en main" en cada PR aunque no tener CI fue decisión del PO.
  Propuesta: que el hook lea un indicador del repo (p. ej. archivo `.no-ci`) y omita ese aviso. Es infra compartida, no se tocó.
- **Mejora de hook (regla 10):** `qa-review-pr-create.sh` es PostToolUse y **no corre si el comando de Bash termina con error**,
  aunque `gh pr create` sí haya creado el PR (pasó con el PR #7, encadenado a un script que falló). Se detectó y se corrió a
  mano. Propuesta: registrarlo también en PostToolUseFailure, o que `qa-review-pr-merge.sh` bloquee el merge si el PR no
  tiene comentario de QA.

- **Mejora continua (regla 10, del QA de 008–012):** (1) convención del equipo: no guardar índices de `Vec`s que se compactan con `retain` en estado que dura más de un cuadro (causó que Xólotl pudiera traer un pacto); se puede vigilar en el gate de QA con un grep. (2) Las pruebas de salas deben recorrer las combinaciones de opciones (ya se agregó una). (3) Extraer a funciones puras la lógica con criterios TDD que vive en `Game` (se hizo con los récords del Tonalli).

## Decisiones tomadas sobre la marcha (revisar)

- **Boca del Mictlán (072):** la entrada a la mazmorra se puso en la cueva de **Cincalco**, al pie de Chapultepec, que
  las crónicas (Durán) presentan como entrada al inframundo. La forma de la portada es creativa. Revisar con el riesgo
  cultural y confirmar si el PO prefiere otro lugar o bocas en otros sitios.
- **Combate en isométrico (072):** los avisos de ataque, flechas, trampas, golpes y dones se dibujan con la lógica
  cenital, proyectada al piso isométrico a la altura del héroe. En terreno con desnivel pueden verse un poco
  desplazados, y los números de daño quedan inclinados. Revisar al jugar (076).
- **Etiqueta "Xólotl · Hablar" (072):** como Xólotl acompaña siempre al héroe, su etiqueta aparece casi todo el
  tiempo en el mundo abierto y en las salas. Viene de antes del 072. Desde el 073 los compañeros ceden el turno a
  cualquier otro habitante al alcance (antes Xólotl tapaba a Mictlantecuhtli). Propuesta: no mostrar la etiqueta de
  los compañeros salvo que tengan algo nuevo que decir.
- **Duración y dificultad del tramo (076), decisión del PO:** la medición está en `docs/mediciones/076-tramo.md`.
  - El piloto termina el tramo en unos 2.5 minutos de juego, sin muertes y con la vida llena al final. Una persona, leyendo, tardaría unos 12 a 15 minutos (estimado, no medido).
  - La definición no fija una meta de duración ni de dificultad, así que no se tocó el balance. Las palancas posibles están en el documento.
  - La nota del 071 ("el héroe quedó en 4/16 contra dos guerreros") era del piloto de pelea a nivel 1. En el tramo, los guerreros llegan cuando el héroe ya es nivel 4.
- **Retrato del héroe:** el retrato de la interfaz no muestra el atuendo del rango; el modelo del mundo sí.
- **Códice (075), revisión del PO y de asesoría externa pendiente:**
  - `assets/historia/codice.ron` tiene 61 entradas con su etiqueta, fuente y libertad creativa;
  - varias dicen "por verificar" (Tepeyac, Xaltocan) o citan solo la investigación del proyecto (Paso de los volcanes, Ajusco, Otumba, Cuauhnáhuac, Tlaxcala);
  - la salvaguarda 7 (asesoría de INAH/UNAM y de hablantes de náhuatl) sigue abierta: el códice es el lugar natural para esa revisión.
- **Guion de la era de la fundación (074), revisión del PO pendiente:** `assets/historia/fundacion.ron`,
  `misiones.ron` (seis misiones), `escenas.ron` (`acamapichtli`, `chimalpopoca`, `fin_era`, `fuego_nuevo`) y
  `habitantes.ron`. Decisiones tomadas para revisar:
  - **Las tres decisiones mayores son creativas:**
    - el tributo: cumplir o desafiar; desafiar trae una pelea y suma al guerrero águila;
    - Tlatelolco: hermanos, con mercado y chinampas, o rivales;
    - Acamapichtli: revelarse o callar; callar suma a Cihuacóatl, patrona de Culhuacan.
  - **El tributo imposible** (la chinampa que flota y la garza que empolla) es la leyenda que recoge Durán; en el juego se cuenta como lo que "cuentan los viejos".
  - **Saltos de tiempo:** de 1337 se pasa a 1376, y Tenoch "ya murió" (c. 1363). Huitzilíhuitl solo se menciona.
  - **Nezahualcóyotl** espera "en las afueras de Texcoco". En la crónica andaba exiliado; es una licencia.
  - **El cierre** (1428) duerme a Quetzalcóatl hasta el Fuego Nuevo de 1455, siguiente año 2 Ácatl, y no hay contenido de la era II: termina el tramo.
- **Templo de Tenochtitlan en 1376 (074):** el templo doble de cuatro cuerpos (063) no cabía en el islote y lo
  dejaba sin paso de tierra; ahora la etapa de 1376 es de tres cuerpos (`TemploEtapa`). El grande queda para las
  eras siguientes, cuando el islote crezca con chinampas y calzadas.
- **Guion del prólogo (073), revisión del PO pendiente:** `assets/historia/prologo.ron` y las escenas `prologo`,
  `apanohuaya` y `codornices` de `escenas.ron`. Sigue la Leyenda de los Soles. El autosacrificio de la creación se
  cuenta sin detalle ("me punzo y dejo caer mi sangre"). Los pasos del Mictlán del mapa (Apanohuaya, Tepeme
  Monamictlan, Itzehecayan) son una selección de los nueve. Revisar el texto, el tono y si se quieren más pasos.

- ~~**Pregunta del QA (HU-10)**~~ **resuelta por el PO (2026-11-30): la partida diaria ignora la aldea** (ticket 014). Texto original: la partida diaria tiene la misma semilla para todos, pero las mejoras de la aldea (3 puertas, más Códices, más duales, +1 vida, revivir extra de Xólotl) la cambian entre jugadores. ¿El Tonalli del día debe ignorar la aldea? Y "mejor resultado del día": hoy se guarda el oficial completo y de las prácticas solo el mejor nivel.
- **Numerales (012):** el criterio pide "puntos y barras"; las unidades usan barras de 5 y puntos (convención maya/mixteca), aunque en las fuentes mexicas suelen ser solo puntos. Banderas (20), plumas (400) y bolsas (8000) sí son mexicas. Revisar con el riesgo cultural P4.

- **Hora del Tonalli del día (011):** el día cambia a medianoche del centro de México (UTC−6, sin horario de verano), igual para todos los jugadores. Alternativa: hora local de cada jugador (pero entonces la semilla no sería la misma a la misma hora en todo el mundo).
- **Récord del día (011):** se guarda el intento oficial (el primero del día) y el mejor nivel de práctica; la línea copiable sale en el resumen (tecla C) y también se imprime en la terminal.
- **Partida diaria y Soles (011):** el Tonalli del día siempre se juega en el Sol 1 para que sea comparable; desde el 014 tampoco aplican las mejoras de la aldea.
- **Modificadores de los 20 signos (011):** propuesta de diseño (p. ej. Miquiztli −1 vida y huesos ×2, Ácatl lluvia de flechas); revisar en el balance 013.
- ~~**Sin pantalla durante parte del trabajo (008–011):**~~ las capturas y pruebas del piloto se hicieron antes de fusionar (PRs #9–#13).

## Rediseño visual (definición aprobada 2026-11-30, implementado en los tickets 015–025)

- **Mejora de hook (regla 10, visto en los PRs #17–#27):** cuando `gh pr create` se ejecuta dentro de un script, el gate `qa-review-pr-create.sh` no se dispara, porque el hook busca el texto literal del comando. Se corrió a mano en cada PR (`merge_pr.sh` lo detecta). Propuesta: que `qa-review-pr-merge.sh` corra el chequeo si el PR no tiene comentario de QA, así no depende de cómo se creó el PR.
- **Visual por revisar jugando:**
  - La vista más grande con escala fraccionaria en la ventana de 1280×720.
  - La fuente Jersey 10.
  - La oscuridad del nivel 8, ahora con hongos que alumbran.
  - El tamaño de los jefes.

- **P1–P3 tomadas por defecto** al dar el VoBo sin contestarlas: tabla de biomas tal cual, Tezcatlipoca crece solo en dibujo (hitbox igual) y prólogo redibujado con la propuesta 6. Revisar.
- **Riesgo R1 (piloto, revisar):** el arte sigue procedural. El nivel 1 (río de sangre, cráneos tallados, puente de huesos) quedó en `docs/capturas/019-nivel1.png`; como el VoBo fue "dale hasta terminar", se siguió con los demás biomas sin esperar la revisión del piloto. Si no convence, replantear (p. ej. PNG a mano).

## Obsoleto por el pivote a RPG cenital (decisión P6, 2026-11-30)

Se conserva como historia. Aplicaba al plataformas roguelite, que queda en la etiqueta git `v-plataformas`; el ticket 013 se cerró como obsoleto (P4). Lo que sigue vivo se reubicó arriba, en "Vigente tras el pivote".

### Alcance diferido del roguelite

- **Recompensas de las puertas:** bendiciones y pactos listos (004); Códices listos (005); el tianguis (tienda) no está en ningún ticket — decidir si se agrega.
- **Balance de bendiciones:** valores iniciales sin prueba manual (p. ej. Espejo humeante +60%, Corazón de jaguar 20% crítico); revisar en el ticket 013.
- ~~**Jefes 6 y 9:**~~ Itzpapálotl y Mictlantecuhtli implementados en el 010.
- **Mictecacíhuatl (HU-9 la menciona entre paréntesis):** el 010 implementa solo a Mictlantecuhtli; no aparece su consorte. Decidir si se agrega (p. ej. como tercera fase o invocación).
- ~~**Huesos:**~~ se guardan desde el 007 (la mitad al caer).
- **Nivel lineal anterior:** convertido en prólogo (006); el mapa completo sigue para escenas de depuración.
- **Armas y atavíos:** desde el 007 se desbloquean con habitantes de la aldea (costos 20–150 huesos; revisar en el balance 013).
- ~~**Biomas:**~~ cada nivel tiene su bioma, forma de sala y peligro desde el 009.

### Juego (plataformas)

- **Salas con islas entre huecos:** el piloto automático cae seguido en el bloque de huecos de 2 tiles; para un jugador es un salto normal, pero conviene revisarlo al balancear (ticket 013).
- **Balance sin prueba manual:** el combate frenético y las emboscadas solo se probaron con el piloto automático; falta jugarlo.
- ~~**Jefe:** Tezcatlipoca se ve algo delgado frente al personaje.~~ Resuelto en el 024: se dibuja 1.5 veces más grande (hitbox igual, decisión P2).
- ~~**Fuente:** la fuente pixel 3×5 se ve gruesa.~~ Resuelto en el 016: Jersey 10 (OFL), trazo fino y mayúsculas/minúsculas reales.
- **Audio:** carga sin errores pero nunca se escuchó en una sesión de prueba.
- ~~**Título:** la primera línea de controles se salía de la pantalla.~~ Resuelto en el 008 (tres líneas, con Q: Xólotl).

### Balance y piloto (ticket 013)

Medición con el código final del 013: `QZ_SPEED=16` y azar fijo por `QZ_SEED`. Se repitió dos veces y salieron cifras idénticas.

- **Duración de partida (P6, meta 20–30 min) — sin cumplir, decisión del PO:**
  - **Qué se midió:** el piloto en modo invencible, desde Tamoanchan, hizo 4 corridas (semillas 11, 21, 31 y 41) con un límite de 300 000 actualizaciones cada una. Completaron **13 partidas** (niveles 1→9) de entre 15.2 y 21.9 min de juego, con una **media de 17.8 min**.
  - **Cómo terminó cada corrida:** las semillas 11 y 31 terminaron por `TRABA` después de 3 y 1 victorias. Las semillas 21 y 41 llegaron al límite de actualizaciones a media partida.
  - **Qué no incluye:** el reloj se detiene en las elecciones de puerta y bendición y en los menús, y el piloto nunca muere ni duda.
  - **Qué falta:** una persona probablemente tarda más, pero **no se ha medido jugando**. No se cambiaron números de balance sin esos datos. Si al jugar sale corto, la palanca más directa es sumar una sala por nivel (hoy hay entre 5 y 7).
- **Dificultad con el piloto que sí muere:** 22 partidas (semillas 7 y 8, 150 000 actualizaciones cada una, medidas con el código del 013; la prueba de humo del 008 cita estas mismas corridas).
  - Siempre cayó en el nivel 2 o 3, en unos 2–4 min, aun con Xólotl reviviéndolo 1 o 2 veces.
  - El piloto pelea mucho peor que una persona, así que esto no mide la dificultad real. Sirve de referencia para comparar cambios.
- **Trabas detectadas (abierto, confirmar jugando):** las 2 `TRABA` son el mismo caso. Un enemigo Escudo quedó en una cornisa entre 66 y 70 px (más de 4 tiles) arriba del piloto: en el nivel 8, sala 4, con la semilla 11, y en el nivel 9, sala 3, con la semilla 31.
  - La prueba `traversable` garantiza que cada aparición de las oleadas se alcanza con el salto del jugador, encadenando plataformas.
  - El piloto solo salta en vertical bajo el enemigo, así que lo más probable es que sea un límite del piloto. Falta confirmar jugando que una persona llega a esa cornisa.
  - Para reproducirlo: `QZ_SCENE=refugio QZ_GOD=1 QZ_AUTO=1 QZ_SEED=11 QZ_SPEED=16 QZ_FRAMES=300000`.
- **Otro límite conocido del piloto:** solo camina en horizontal hacia una emboscada que no se ha activado. Si la zona está en otro piso, no llega y el vigilante lo marca como `TRABA`.
- **Prólogo:** antes de fijar el azar, un enemigo volador empujó varias veces al piloto al mismo foso del prólogo. Por eso las mediciones arrancan desde Tamoanchan.
- **Mejora continua (regla 10):** el vigilante sale con código 2 aunque no haya `QZ_SHOT`, y `QZ_SEED` fija también el azar del combate. Propuesta: un script de humo con 3 semillas como paso fijo antes de cerrar tickets que toquen salas o enemigos. El script guardaría las líneas `[partida]` y `TRABA` en un archivo, para que las cifras se puedan comprobar.
