# Definición: Descenso al Mictlán — pivote a roguelite con identidad mexica

> Estado: **sustituido por `rpg-cenital.md` (2026-11-30)**; antes aprobado (VoBo del PO, 2026-11-29) · Proyecto: Quetzalcóatl (Rust + macroquad)

## Resumen ejecutivo

El juego deja de ser un plataformas lineal (que hoy "se siente como Mario Bros") y se convierte en un **roguelite de acción**
basado en la *Leyenda de los Soles*: Quetzalcóatl desciende los **9 niveles del Mictlán** para robarle a Mictlantecuhtli los
huesos de la humanidad. Cada partida (20–30 min) arma salas al azar, el jugador elige puertas viendo la recompensa, construye
su build con **bendiciones de dioses** y **Códices** que rompen reglas, y al morir vuelve a **Tamoanchan**, una aldea que se
puebla con los huesos rescatados y donde avanza la historia. Se suman **Xólotl** (su gemelo perro), el **Tonalli del día**
(partida diaria con semilla del calendario de 260 días) y los **Cinco Soles** (dificultades). Se conserva el combate frenético
actual como núcleo.

## Objetivo de negocio

1. **Identidad propia:** que nada del ciclo, la estructura ni la estética remita a Mario; que la mitología mexica sea la
   mecánica, no un disfraz.
2. **Retención ("que vicie"):** ciclo de "una partida más" con decisiones significativas, sinergias de build, muerte que
   avanza la historia y motivos para volver cada día.

**Usuarios:** jugador de PC que disfruta acción 2D y roguelites (Hades, Dead Cells, Balatro); público hispanohablante
interesado en la mitología mexica. **Product Owner:** Marco.

### Base de la investigación (noviembre 2026)

- Roguelites y rejugabilidad siguen dominando las ventas indie; los mayores éxitos de 2026 son juegos de builds con
  sinergias (Slay the Spire 2, Mewgenics).
- Lo que retiene: núcleo de combate divertido por sí mismo, **decisiones** por encima del azar, desbloqueos que **amplían
  opciones** en vez de dar poder bruto, combinaciones que rompen reglas (Jokers de Balatro), muerte convertida en narrativa (Hades).
- Riesgo documentado: la meta-progresión de poder hace que ganar se sienta regalado → desbloqueos **horizontales**.
- La mitología mexica está poco explotada y los juegos que la tratan con voz propia y cuidado histórico son bien recibidos.

## Alcance

### Incluye (versión 1)

- Estructura de partida: 9 niveles × 5–7 salas, mapa de puertas con recompensa visible, jefes en los niveles 3, 6 y 9.
- Generador de salas a partir de bloques diseñados a mano (no generación libre) con semilla reproducible.
- Bendiciones de 5 deidades (Ehécatl, Tláloc, Xiuhtecuhtli, Coatlicue, pactos malditos de Tezcatlipoca), rarezas,
  bendiciones duales y una colección inicial de Códices.
- Tamoanchan: refugio entre partidas, aldea que crece con los huesos, NPCs con diálogos que avanzan con cada muerte,
  desbloqueos horizontales.
- Xólotl, compañero xoloitzcuintle con habilidades y mejoras.
- Tonalli del día (semilla + modificadores según el signo del día) con récord local.
- Cinco Soles: 4 niveles de dificultad adicionales tras la primera victoria, temáticos de los soles anteriores.
- Pase de identidad visual de códice (paleta, UI, marcos, numerales mexicas) y biomas de los 9 niveles.
- Guardado persistente del progreso.
- Reutilización del combate actual (combos, lanzador, clavado, esquiva perfecta, frenesí, enemigos telegrafiados,
  emboscadas como salas de combate) y del motor de arte procedural.

### No incluye (v1)

- Tablas de récords en línea, multijugador o cualquier backend (el récord diario es local; ver pregunta abierta P3).
- Doblaje o voces; música orquestal (se mantiene la síntesis procedural, ampliada por bioma).
- Versiones de consola o móvil; monetización.
- Generación procedural libre de terreno (solo ensamblado de bloques diseñados).
- Editor de niveles.

## Historias de Usuario

### HU-1: Descender por una partida
Como jugador, quiero iniciar un descenso desde Tamoanchan y atravesar los 9 niveles del Mictlán sala por sala, para vivir
una partida distinta cada vez.

Criterios de aceptación:
- Dado que estoy en Tamoanchan, cuando entro al portal del Mictlán, entonces empieza una partida en el nivel 1 con una
  semilla nueva (o la del día si elegí el Tonalli).
- Dado que limpié una sala, cuando aparecen las puertas de salida (1–3), entonces cada puerta muestra el ícono de su
  recompensa (bendición de X dios, Códice, cacao, huesos, curación, tianguis, reto) antes de cruzarla.
- Dado un nivel, cuando lo recorro, entonces tiene entre 5 y 7 salas y termina en una sala de paso al siguiente nivel
  (o de jefe en 3, 6 y 9).
- Dada una misma semilla, cuando genero la partida dos veces, entonces la secuencia de salas y recompensas ofrecidas es idéntica.
- Toda sala generada es atravesable con el moveset base (sin doble salto); se verifica con pruebas automáticas.

### HU-2: Bendiciones de los dioses
Como jugador, quiero elegir entre bendiciones de distintos dioses durante la partida, para construir una build que cambie
cómo peleo.

Criterios de aceptación:
- Dado que tomo una recompensa de bendición, cuando se abre la elección, entonces veo 3 opciones del dios de esa puerta,
  con rareza (común, rara, épica, legendaria) y descripción del efecto.
- Cada dios modifica una acción distinta del moveset (ataque, especial, esquiva, lanzador/clavado, frenesí) con un tema
  propio: Ehécatl = viento/empuje, Tláloc = lluvia/rayo encadenado, Xiuhtecuhtli = fuego/quemadura, Coatlicue = tierra/serpientes/defensa.
- Dado que tengo bendiciones de dos dioses que forman pareja, cuando se cumplen sus requisitos, entonces puede aparecer
  una bendición dual con un efecto que combina ambos.
- Las bendiciones se pierden al terminar la partida (son poder de la partida, no permanente).

### HU-3: Pactos de Tezcatlipoca
Como jugador, quiero aceptar pactos malditos de Tezcatlipoca, para obtener mucho poder a cambio de un riesgo.

Criterios de aceptación:
- Dado que entro a una sala de reto de Tezcatlipoca, cuando acepto un pacto, entonces recibo una bendición potente y una
  maldición visible en el HUD (p. ej. "+50% daño / no puedes curarte en este nivel").
- Dado un pacto, cuando lo rechazo, entonces puedo salir sin penalización.

### HU-4: Códices que rompen reglas
Como jugador, quiero encontrar Códices que cambian las reglas del juego, para descubrir combinaciones sorprendentes.

Criterios de aceptación:
- Dado que obtengo un Códice, entonces cambia una regla del sistema (no solo un número), p. ej. "cada 3.er golpe del combo
  es un lanzador", "la esquiva perfecta duplica la próxima bendición", "el combo no se pierde al recibir daño pero curas la mitad".
- Los Códices son visibles en el HUD/menú de partida con su texto completo.
- La colección inicial tiene al menos 12 Códices.

### HU-5: Morir y volver a Tamoanchan
Como jugador, quiero que morir me regrese a Tamoanchan con lo que rescaté, para sentir que cada intento cuenta.

Criterios de aceptación:
- Dado que muero, cuando termina la animación de caída, entonces aparece el resumen de la partida (nivel alcanzado,
  tiempo, bajas, combo máximo, huesos rescatados) y vuelvo a Tamoanchan.
- Los huesos se conservan según la regla que defina el PO (ver P2).
- Mictlantecuhtli o algún NPC comenta la muerte (frase distinta según dónde/cómo morí).

### HU-6: Tamoanchan crece
Como jugador, quiero gastar huesos para crear habitantes que pueblan Tamoanchan, para desbloquear opciones nuevas.

Criterios de aceptación:
- Dado que tengo huesos suficientes, cuando creo un habitante, entonces aparece en la aldea y desbloquea algo **horizontal**:
  arma sagrada nueva o aspecto de arma, entradas nuevas al pool de bendiciones/Códices, truco de Xólotl, atavío cosmético.
- Ningún desbloqueo aumenta daño o vida base en más de un tope acordado (ver diseño técnico, "Regla de horizontalidad").
- La aldea cambia visualmente al crecer (casas, fogatas, milpa, mercado).

### HU-7: La historia avanza con cada muerte
Como jugador, quiero conversaciones nuevas en Tamoanchan después de cada partida, para querer volver a intentarlo.

Criterios de aceptación:
- Dado que vuelvo de una partida, cuando hablo con un NPC (Cihuacóatl, Xólotl, los primeros humanos, el eco de Ehécatl),
  entonces hay un diálogo nuevo si se cumplieron sus condiciones (nivel alcanzado, jefe visto, Códice encontrado, n.º de muertes).
- Hay un arco narrativo con final al vencer a Mictlantecuhtli por primera vez y epílogos al vencer cada Sol.

### HU-8: Xólotl, el guía de las almas
Como jugador, quiero que Xólotl me acompañe en el descenso, para tener ayuda y un vínculo con el personaje.

Criterios de aceptación:
- Xólotl sigue al jugador, recoge cacao/huesos cercanos y ataca a enemigos aturdidos (mordida que mantiene el malabar).
- Una vez por nivel, Xólotl puede revivir al jugador si cae (mitología: guía de los muertos), mejorable en Tamoanchan.
- Xólotl nunca bloquea al jugador ni proyectiles enemigos de forma que confunda la lectura del combate.

### HU-9: Jefes de los niveles 3, 6 y 9
Como jugador, quiero jefes memorables al cierre de cada tercio, para tener metas claras dentro de la partida.

Criterios de aceptación:
- Nivel 3: Tezcatlipoca / Itztlacoliuhqui (señor de la obsidiana), evolución del jefe actual.
- Nivel 6: jefe nuevo (propuesta: Itzpapálotl, la mariposa de obsidiana; ver P10).
- Nivel 9: Mictlantecuhtli (y Mictecacíhuatl), con fases y la trampa del mito (los huesos se caen y hay que recuperarlos).
- Cada jefe tiene al menos 2 fases y todos sus ataques están telegrafiados.

### HU-10: Tonalli del día
Como jugador, quiero una partida diaria con reglas especiales según el día del calendario mexica, para volver cada día y
compararme.

Criterios de aceptación:
- Dado el día de hoy, el juego calcula su fecha en el tonalpohualli (número 1–13 + uno de los 20 signos) con una
  correlación documentada, y genera una semilla igual para todos los jugadores ese día.
- El signo del día aplica un modificador temático (p. ej. día Ehécatl: ráfagas de viento en las salas; día Atl: suelos con agua).
- Se guarda el mejor resultado local del día y se muestra una línea de resultado copiable para compartir.
- Una sola partida "oficial" por día; las siguientes son de práctica.

### HU-11: Los Cinco Soles
Como jugador, quiero niveles de dificultad temáticos después de ganar, para seguir retándome.

Criterios de aceptación:
- Tras la primera victoria se desbloquea el 2.º Sol; cada Sol agrega modificadores acumulables inspirados en un sol de la
  leyenda (Jaguar: enemigos más agresivos; Viento: peligros de viento; Lluvia de fuego: meteoros; Agua: inundaciones).
- El Sol activo se muestra en la UI y en el resumen de la partida.

### HU-12: Identidad visual de códice
Como jugador, quiero que el juego luzca como un códice mexica en movimiento, para reconocerlo de inmediato.

Criterios de aceptación:
- Paleta base de códice (rojo, ocre, turquesa, negro, blanco hueso) aplicada a UI, marcos, íconos y biomas.
- Números de daño/contadores opcionalmente en numerales mexicas (puntos y barras), con opción de cambiar a arábigos.
- Cada uno de los 9 niveles tiene bioma, fondo y peligro propio basados en su descripción mitológica.
- Ninguna pantalla conserva el esquema "cielo azul + pasto verde + tuberías/plataformas flotantes" del plataformas clásico.

### HU-13: Progreso guardado
Como jugador, quiero que mi progreso se guarde automáticamente, para retomarlo otro día.

Criterios de aceptación:
- El progreso de Tamoanchan (huesos, habitantes, desbloqueos, Soles vencidos, diálogos vistos, récords diarios) se guarda
  al volver al refugio y al salir.
- Un archivo dañado o de versión anterior no hace fallar el juego: se respalda y se informa al jugador.

## Diseño técnico

### Decisiones clave (con tradeoffs)

1. **Máquina de estados de alto nivel**: `Título → Tamoanchan → Partida (Sala ↔ Elección ↔ Tienda ↔ Jefe) → Resumen → Tamoanchan`.
   Reemplaza el flujo actual (Título → Nivel único → Victoria). *Tradeoff:* refactor importante de `game.rs` (≈2 700 líneas);
   a cambio, cada escena queda aislada y testeable.
2. **Salas por ensamblado de bloques diseñados a mano** (plantillas en texto con anclas de puertas, spawns y peligros),
   elegidas con RNG con semilla. *Tradeoff:* menos variedad que la generación libre, pero se garantiza que se pueden jugar y que se leen bien
   (riesgo principal del plataformas procedural). El sistema de emboscadas actual se vuelve el "motor de sala de combate".
3. **RNG propio con semilla** (PCG/xorshift) separado del `macroquad::rand` global: uno para el mapa y las recompensas (determinista,
   requisito del Tonalli del día) y otro para efectos y combate (no determinista). *Tradeoff:* hay que pasar el RNG explícitamente.
4. **Bendiciones y Códices orientados a datos**: catálogo de `enum` + parámetros, aplicados en **puntos de enganche** del
   combate (`al_golpear`, `al_esquivar`, `al_matar`, `al_recibir_daño`, `al_lanzar`, `periódico`) y en el cálculo de `Stats`.
   *Tradeoff:* menos flexible que trait objects o scripting, pero se puede testear, serializar y balancear con tablas.
5. **Persistencia**: archivo de guardado JSON versionado (agregar `serde` + `serde_json`) en el directorio de datos del usuario
   (`dirs`). *Tradeoff:* 3 dependencias nuevas; a cambio el formato es legible, se puede migrar y depurar.
6. **Calendario**: cálculo del tonalpohualli con la correlación GMT (584283) a partir del día juliano; la semilla diaria es
   `hash(año, día del año)`. Totalmente offline. *Tradeoff:* sin validación de récords en servidor (aceptado en v1).
7. **Regla de horizontalidad** (contra la meta-progresión "regalada"): los desbloqueos de Tamoanchan agregan **opciones**
   (armas, aspectos, entradas al pool, trucos de Xólotl, cosméticos). El único poder permanente permitido es un tope bajo
   (p. ej. ≤ +1 vida y +1 revivir de Xólotl), a confirmar en balance.
8. **Destino de sistemas actuales** (recomendación, requiere decisión del PO, ver P1):
   - *Combate* (combos, lanzador, clavado, esquiva perfecta, frenesí, enemigos, telegrafía): **se conserva** como núcleo.
   - *Armas (4)*: pasan a ser **Armas sagradas** que se eligen en Tamoanchan antes de partir; se desbloquean y tienen aspectos.
   - *Cabeza y capa*: pasan a **atavíos cosméticos** y además el penacho cambia de color según el dios dominante de la build.
   - *Árbol de habilidades y niveles/XP*: **se retiran**; sus habilidades (Serpiente de fuego, Torbellino, Fuego Nuevo,
     escudo, Renacer, doble salto) se redistribuyen como bendiciones de su dios correspondiente.
   - *Nivel lineal actual*: se convierte en el **prólogo/tutorial** (descenso a la entrada del Mictlán).
9. **Arte**: se reutiliza el rasterizador procedural (`canvas.rs`, `sprites.rs`, `scenery.rs`); se agrega una paleta de
   códice global y nuevos generadores por bioma. *Tradeoff:* el tiempo de arranque crece; se mitiga generando por nivel bajo demanda.
10. **Pruebas**: unitarias para determinismo de semilla, calendario, transitabilidad de salas generadas y acumulación de
    bendiciones; el piloto automático (`QZ_AUTO`) se extiende para completar partidas completas como prueba de humo.

### Contenido mitológico (propuesta, sujeta a revisión cultural — ver P4)

| Nivel | Nombre | Peligro / mecánica de bioma |
|---|---|---|
| 1 | Itzcuintlan / río Apanohuaya | Cruce del río: corrientes; Xólotl ayuda a cruzar |
| 2 | Tepeme Monamictlan | Cerros que chocan: paredes que se cierran |
| 3 | Itztépetl | Cerro de navajas de obsidiana: suelos cortantes · **Jefe: Tezcatlipoca/Itztlacoliuhqui** |
| 4 | Itzehecayan | Viento de obsidiana: ráfagas que empujan y cortan |
| 5 | Pancuetlacalaya | Donde ondean las banderas: estandartes que dan escudo a enemigos |
| 6 | Temiminaloyan | Lugar de las flechas: lluvia de flechas · **Jefe: Itzpapálotl** (propuesta) |
| 7 | Teyollocualoyan | Donde se comen los corazones: jaguares, robo de vida |
| 8 | Apanohualoyan | Aguas oscuras: visibilidad reducida |
| 9 | Chiconahualoyan / Izmictlan Apochcalocan | Sin salida para el humo · **Jefe: Mictlantecuhtli** |

> Los nombres y el orden de los niveles varían según la fuente; la tabla es una propuesta de trabajo.

## Diagramas

### Ciclo de juego

```mermaid
flowchart TD
    T[Título] --> H[Tamoanchan<br/>aldea y diálogos]
    H -->|elige arma sagrada,<br/>Sol y modo| M{¿Modo?}
    M -->|Descenso normal| S[Semilla aleatoria]
    M -->|Tonalli del día| D[Semilla del calendario<br/>+ modificador del signo]
    S --> R[Sala de combate]
    D --> R
    R -->|sala limpia| P[Puertas con<br/>recompensa visible]
    P --> B[Bendición / Códice /<br/>cacao / huesos / tianguis / pacto]
    B -->|siguiente sala| R
    P -->|fin de nivel 3, 6 o 9| J[Jefe]
    J -->|vencido y nivel menor que 9| R
    J -->|vence a Mictlantecuhtli| V[Victoria:<br/>se desbloquea el siguiente Sol]
    R -->|muerte| X[Resumen de la partida]
    J -->|muerte| X
    V --> X
    X -->|huesos, récord diario,<br/>condiciones de diálogo| H
```

Muestra el ciclo de "una partida más": cada intento termina en Tamoanchan con recursos y narrativa nuevos, y la elección
de puertas mete decisiones dentro de cada partida.

### Estados del juego

```mermaid
stateDiagram-v2
    [*] --> Titulo
    Titulo --> Tamoanchan
    Tamoanchan --> Partida : entrar al portal
    state Partida {
        [*] --> Sala
        Sala --> Eleccion : sala limpia
        Eleccion --> Sala : cruzar puerta
        Eleccion --> Tianguis
        Tianguis --> Sala
        Eleccion --> Jefe : fin de tercio
        Jefe --> Sala : jefe vencido
    }
    Partida --> Resumen : muerte o victoria
    Resumen --> Tamoanchan
    Tamoanchan --> Titulo : salir (guarda)
```

### Módulos nuevos y su relación con los actuales

```mermaid
flowchart LR
    main[main.rs] --> flow[flow.rs<br/>máquina de estados]
    flow --> hub[hub.rs<br/>Tamoanchan, diálogos]
    flow --> run[run.rs<br/>estado de partida, mapa de puertas]
    run --> rooms[rooms.rs<br/>plantillas y ensamblado]
    run --> rng[rng.rs<br/>RNG con semilla]
    run --> boons[boons.rs<br/>bendiciones, pactos, Códices]
    run --> daily[daily.rs<br/>tonalpohualli, Soles]
    run --> combat[combat.rs<br/>actual + enganches]
    combat --> boons
    run --> xolotl[xolotl.rs<br/>compañero]
    hub --> meta[meta.rs<br/>guardado JSON]
    run --> meta
    combat --> sprites[sprites.rs / scenery.rs<br/>+ paleta de códice]
```

### Datos persistentes

```mermaid
classDiagram
    class SaveData {
        version: u32
        huesos: u32
        habitantes: Vec~HabitanteId~
        desbloqueos: Set~UnlockId~
        soles_vencidos: u8
        dialogos_vistos: Set~DialogoId~
        xolotl: XolotlProgreso
        estadisticas: Estadisticas
        diario: Map~Fecha, RecordDiario~
        opciones: Opciones
    }
    class RecordDiario {
        nivel_alcanzado: u8
        tiempo_s: u32
        combo_max: u32
        oficial: bool
    }
    class Estadisticas {
        partidas: u32
        muertes: u32
        victorias: u32
        mejor_combo: u32
    }
    SaveData --> RecordDiario
    SaveData --> Estadisticas
```

## Decisiones del Product Owner (VoBo 2026-11-29)

- **P1 — Sistemas actuales:** se aprueba la propuesta: armas → Armas sagradas elegidas en Tamoanchan; cabeza/capa →
  atavíos cosméticos + color del penacho según el dios dominante; árbol de habilidades y XP se retiran y sus habilidades
  pasan a ser bendiciones; el nivel lineal actual se reaprovecha.
- **P2 — Huesos al morir:** se conserva el **50%** ("los huesos se rompen al caer", fiel al mito).
- **P3 — Récords:** v1 solo local + línea copiable; tabla en línea queda fuera de alcance.
- **P4 — Revisión cultural:** el autosacrificio se trata de forma simbólica; no hay revisor externo por ahora (sigue como riesgo).
- **P5 — Xólotl:** automático + **una tecla de orden** (atacar al enemigo marcado / traer objeto).
- **P6 — Duración:** partida completa de 20–30 min.
- **P10 — Jefe del nivel 6:** Itzpapálotl.

- **P7 — Plataforma y control** (2026-11-29): PC (Steam/itch), **solo teclado en v1**; gamepad después.
- **P8 — Narrativa** (2026-11-29): la escribe Claude en español con términos en náhuatl; queda como **borrador para revisión del PO**.
- **P9 — Tutorial** (2026-11-29): el nivel lineal se recorta a un **prólogo jugable corto** (selva + templo), que se juega una vez antes del primer descenso y se puede saltar.

## Riesgos y preguntas abiertas

### Preguntas abiertas (requieren decisión del PO)

- **P1 — Sistemas actuales:** ¿apruebas el destino propuesto (armas → Armas sagradas; cabeza/capa → cosmético + color
  por dios; árbol de habilidades y XP → se retiran y sus habilidades pasan a ser bendiciones; nivel lineal → prólogo)?
- **P2 — Huesos al morir:** ¿se conservan todos, un porcentaje (p. ej. 50% como "los huesos se rompen al caer", fiel
  al mito) o solo los de niveles completados?
- **P3 — Récords:** v1 solo local + línea copiable para compartir. ¿Más adelante quieres tabla en línea (requiere backend,
  fuera de alcance)?
- **P4 — Revisión cultural:** ¿contamos con alguien (historiador/a, hablante de náhuatl) que revise nombres, grafías y
  representación? El mito incluye el autosacrificio de Quetzalcóatl; propuesta: tratarlo de forma simbólica ("ofrenda de sangre"), sin gráficos explícitos.
- **P5 — Control de Xólotl:** ¿totalmente automático o con una tecla de orden (atacar/traer)?
- **P6 — Duración objetivo:** ¿confirmas 20–30 min por partida completa?
- **P7 — Plataforma:** ¿objetivo Steam/itch en PC? Define si el soporte de control (gamepad) entra en v1.
- **P8 — Narrativa:** ¿la escribo yo en español con términos en náhuatl, o tienes guion/tono de referencia?
- **P9 — Tutorial:** ¿convertir el nivel actual en prólogo jugable, o empezar directo en Tamoanchan con un tutorial corto?
- **P10 — Jefe del nivel 6:** ¿Itzpapálotl te parece bien o prefieres otra figura?

### Riesgos

- **Alcance:** es un esfuerzo de varias semanas; mitigación: entregar por fases jugables (núcleo de partida primero).
- **Calidad de salas generadas:** combinar bloques puede producir salas injustas; mitigación: plantillas hechas a mano +
  pruebas automáticas de transitabilidad + piloto automático.
- **Balance de builds:** combinaciones rotas o inútiles; mitigación: tablas de datos, telemetría local de partidas, pasadas de balance.
- **Exactitud y respeto cultural:** las fuentes sobre el Mictlán varían; mitigación: P4 y notas de fuentes en el juego.
- **Rendimiento del arte procedural:** más sprites y biomas aumentan el arranque; mitigación: generar por nivel bajo demanda.
- **Refactor grande de `game.rs`:** riesgo de regresiones en el combate; mitigación: mantener pruebas y escenas `QZ_SCENE`.

## Impacto estimado (tickets tentativos)

1. Arquitectura base: máquina de estados de alto nivel, `rng.rs` con semilla, separación de `game.rs`.
2. Guardado persistente versionado (`meta.rs`, serde).
3. Generador de salas por plantillas + mapa de puertas con recompensa visible (incluye pruebas de transitabilidad).
4. Sistema de bendiciones v1 (5 dioses, rarezas, duales, pactos) con enganches en el combate.
5. Códices v1 (≥ 12).
6. Migración de sistemas actuales según P1 (Armas sagradas, cosméticos, retiro del árbol y XP).
7. Tamoanchan: escena, aldea que crece, NPCs y sistema de diálogos con condiciones.
8. Xólotl: compañero, IA, revivir, mejoras.
9. Biomas y peligros de los 9 niveles (arte + mecánicas).
10. Jefes: Tezcatlipoca renovado, Itzpapálotl (o P10), Mictlantecuhtli.
11. Tonalli del día + Cinco Soles.
12. Pase de identidad visual de códice (paleta, UI, numerales).
13. Balance, QA y piloto automático de partida completa.
