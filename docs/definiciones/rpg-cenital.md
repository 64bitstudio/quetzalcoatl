# Definición: Quetzalcóatl RPG — pivote a RPG de acción cenital

> Estado: **aprobado (VoBo del PO, 2026-11-30, incluye el VoBo de la regla 9 para el guardado v2 y las propuestas P1–P6)** · Proyecto: Quetzalcóatl (Rust + macroquad) · Fecha: 2026-11-30
>
> Sustituye a `roguelite-mictlan.md` como dirección del juego. El rediseño visual (`rediseno-visual.md`) se conserva como
> base de arte y se adapta a la vista cenital.

## Resumen ejecutivo

Quetzalcóatl deja de ser un plataformas lateral roguelite y pasa a ser un **RPG de acción cenital** (vista desde arriba en
3/4, combate en tiempo real, estilo Zelda / Secret of Mana). La historia guiada de la *Leyenda de los Soles* (8–12 horas)
lleva a Quetzalcóatl desde la superficie hasta el fondo del Mictlán. La aldea, la superficie y la historia son
**persistentes**. Los 9 niveles del Mictlán son **mazmorras generadas al azar** que se pueden repetir. El héroe conserva su
nivel y equipo al morir. Lo acompañan hasta **2 compañeros** con IA, y puedes tomar el control de cualquiera. Las
**decisiones** cambian misiones, compañeros y final.

## Objetivo de negocio

1. **Profundidad y apego:** pasar de partidas cortas a una aventura con personajes, decisiones y un mundo que recordar.
   La mitología mexica se vuelve historia jugable, no solo ambientación.
2. **Rejugabilidad sin perder la historia:** las mazmorras al azar y los dones de los dioses mantienen el "una vuelta más"
   del roguelite dentro de un RPG con progreso que no se pierde.
3. **Reaprovechar lo construido:** motor de arte procedural, luz, fuente, guardado, RNG con semilla, calendario,
   bendiciones y Códices.

**Usuarios:** jugador de PC que disfruta RPGs de acción 2D (Zelda, Secret of Mana, CrossCode, Hyper Light Drifter);
público hispanohablante interesado en la mitología mexica. **Product Owner:** Marco.

## Decisiones del PO (2026-11-30)

| Tema | Decisión |
|---|---|
| Tipo de RPG | Acción cenital, combate en tiempo real |
| Estructura | Híbrida: aldea, superficie e historia persistentes; mazmorras del Mictlán generadas al azar; al morir se conservan nivel y equipo |
| Narrativa | Alta: escenas, decisiones con consecuencias, secundarias ramificadas |
| Grupo | Compañeros reclutables; hasta 2 activos con IA y cambio de líder (estilo Secret of Mana) |
| Juego actual | Se reemplaza; antes se etiqueta `v-plataformas` en git para poder volver |
| Progresión | Niveles y atributos + equipo persistentes; bendiciones y Códices como poder temporal dentro de cada mazmorra |
| Duración v1 | 8–12 horas de historia principal |

## Alcance

### Incluye (versión 1)

- **Vista y movimiento:**
  - Vista cenital 3/4 (se ve el suelo desde arriba y la cara frontal de los muros) con la resolución actual (vista 384×216).
  - Movimiento en 8 direcciones y sprites en 4 direcciones.
  - Colisión contra muros, agua, abismos y objetos.
  - Las entidades se dibujan ordenadas por profundidad (y-sort).
- **Combate en tiempo real:**
  - Ataque direccional con combo de 3 golpes, carga, esquiva con invulnerabilidad, especial que gasta **tonalli** (energía) y empuje.
  - Telegrafía de ataques enemigos, como hoy.
  - Se conservan el "frenesí" y la esquiva perfecta.
- **Mundo persistente:**
  - **Tamoanchan** (aldea central) y **3 regiones de superficie** diseñadas a mano.
  - El mapa está hecho de zonas conectadas, con transiciones y altares de guardado.
- **Mazmorras del Mictlán:**
  - 9 mazmorras, una por nivel, con un bioma cada una (los del rediseño visual) y generadas por ensamblado de salas diseñadas, con semilla.
  - Llaves y puertas, cofres, salas de reto y un **guardián** al final de cada una. Los niveles 3, 6 y 9 tienen **jefe mayor**.
  - Una mazmorra superada se puede repetir con otra semilla (farmeo, secundarias).
- **Progresión:**
  - Experiencia y niveles (tope 30), atributos (vida, fuerza, tonalli, defensa, agilidad) y equipo persistente con 5 ranuras.
  - Las **bendiciones de los dioses** y los **Códices** se obtienen dentro de la mazmorra y se pierden al salir de ella, como hoy por partida.
- **Grupo:**
  - Hasta 4 compañeros reclutables por historia y decisiones; hasta 2 activos.
  - IA con órdenes (seguir, atacar, defender, mantener distancia) y una tecla para cambiar de líder.
  - Cada compañero sube de nivel, tiene equipo y 2–3 habilidades propias.
- **Narrativa:**
  - Guion principal en 3 actos.
  - Escenas con actores, cámara y diálogo.
  - Al menos 6 decisiones con consecuencias registradas.
  - 3 finales.
  - 15–20 misiones secundarias, varias ramificadas.
  - Diario de misiones.
- **Muerte híbrida:**
  - Al caer vuelves al último altar con nivel, experiencia, equipo e inventario.
  - Pierdes los dones y Códices de la mazmorra y el 50% del cacao sin gastar (propuesta, ver P1).
- **Economía:** cacao como moneda, tianguis (tienda) en Tamoanchan, mejora de equipo con materiales de mazmorra.
- **Interfaz:**
  - HUD de grupo (vida y tonalli de cada miembro).
  - Menús de inventario, equipo, grupo, diario y mapa.
  - Diálogo con retrato.
  - Todo con la fuente y los marcos del rediseño.
- **Guardado v2:**
  - Varias ranuras.
  - Guarda perfil del héroe y compañeros, inventario, banderas de historia, misiones, zona y altar.
- **Datos:** el guion, los diálogos, las misiones y los mapas a mano viven en archivos de datos versionados, validados por pruebas.
- **Audio:** se reaprovecha la síntesis procedural, con un tema por región o bioma y para jefes.
- **Controles:** teclado (como hoy).

### No incluye (v1)

- Multijugador local o en línea; cualquier backend.
- Doblaje o voces; arte dibujado a mano (sigue siendo procedural, ver riesgo R1).
- Mundo abierto continuo sin transiciones (se usan zonas conectadas).
- Combate por turnos o táctico.
- Editor de mapas o de guion con interfaz (se editan los archivos de datos).
- Mando o gamepad (P5); consola, móvil, monetización.
- Saltos y plataformas (no hay eje vertical jugable).
- Modo plataformas conviviendo con el RPG (queda en la etiqueta `v-plataformas`).

## Historias de Usuario

### HU-1: Moverme por un mundo visto desde arriba
Como jugador, quiero caminar en 8 direcciones por escenarios vistos desde arriba, para explorar con libertad.

Criterios de aceptación:
- Dado el teclado, cuando presiono dos direcciones a la vez, entonces el héroe se mueve en diagonal a la misma velocidad que en recto (velocidad normalizada).
- Dado un muro, agua profunda o un objeto sólido, cuando camino contra él, entonces me detengo y me deslizo por su borde sin atorarme en esquinas (prueba de colisión con casos de esquina).
- Dado un abismo, cuando caigo, entonces pierdo un poco de vida y reaparezco en el último suelo firme.
- Dadas entidades a distintas alturas de pantalla, cuando se dibujan, entonces la que está más abajo queda delante (y-sort).
- Dado el héroe, cuando camina en cada una de las 4 direcciones, entonces su sprite mira hacia esa dirección y anima el paso.

### HU-2: Pelear en tiempo real
Como jugador, quiero un combate cenital rápido y legible, para que pelear siga siendo el corazón del juego.

Criterios de aceptación:
- Dado que ataco, cuando encadeno 3 golpes, entonces cada golpe sale en la dirección en que miro y alcanza un arco frente a mí. El tercero empuja más.
- Dado que esquivo, cuando un golpe me alcanza dentro de la ventana de invulnerabilidad, entonces no recibo daño. Si fue en el último instante, cuenta como esquiva perfecta (ralentiza y bonifica).
- Dado que tengo tonalli suficiente, cuando uso el especial, entonces se gasta y el tonalli se recarga golpeando.
- Dado un enemigo que prepara un ataque, cuando entra en preparación, entonces se ilumina en rojo y su zona de daño se anticipa en el suelo.
- Toda la lógica de daño, empuje y ventanas de esquiva es pura y tiene pruebas.

### HU-3: Subir de nivel y equiparme
Como jugador, quiero ganar experiencia, subir de nivel y mejorar mi equipo sin perderlo al morir, para sentir que avanzo.

Criterios de aceptación:
- Dado que derroto enemigos o completo misiones, cuando junto la experiencia necesaria, entonces subo de nivel y mis atributos crecen según una curva definida en datos (prueba de la curva 1→30).
- Dado el menú de equipo, cuando me pongo una pieza, entonces veo la comparación de atributos antes de confirmar.
- Dado que caigo en una mazmorra, cuando reaparezco en el altar, entonces conservo nivel, experiencia, equipo e inventario. Pierdo los dones, los Códices de esa mazmorra y el porcentaje de cacao acordado.
- Dados los dones de los dioses, cuando los obtengo en una mazmorra, entonces se acumulan con los atributos (no los reemplazan) y desaparecen al salir de ella.

### HU-4: Explorar mazmorras del Mictlán distintas cada vez
Como jugador, quiero que cada nivel del Mictlán sea una mazmorra con salas, llaves y secretos que cambian con cada visita, para que repetirlos valga la pena.

Criterios de aceptación:
- Dada una semilla, cuando genero una mazmorra dos veces, entonces la distribución de salas, llaves, cofres y enemigos es idéntica.
- Dada cualquier semilla, cuando se genera la mazmorra, entonces la sala del guardián es alcanzable desde la entrada y cada puerta con llave tiene su llave alcanzable antes (prueba sobre 1,000 semillas por nivel).
- Dada una mazmorra, cuando la recorro, entonces tiene entre 8 y 14 salas, al menos 1 sala de reto y 1 de don divino, y termina en el guardián (o jefe mayor en 3, 6 y 9).
- Dada una mazmorra ya superada, cuando vuelvo a entrar, entonces se genera con otra semilla y el guardián es una versión de repaso (no repite la escena).

### HU-5: Viajar con compañeros
Como jugador, quiero reclutar compañeros, llevar a dos conmigo y controlar a cualquiera, para pelear en equipo.

Criterios de aceptación:
- Dado que tengo compañeros activos, cuando camino, entonces me siguen esquivando obstáculos (búsqueda de ruta sobre la grilla) y nunca se quedan atorados más de 2 segundos. Si se atoran, aparecen junto al líder.
- Dado el menú de grupo, cuando doy una orden (seguir, atacar a mi objetivo, defender, mantener distancia), entonces la IA la obedece hasta nueva orden.
- Dado que presiono la tecla de cambio de líder, cuando hay otro miembro activo, entonces tomo su control al instante y Quetzalcóatl pasa a la IA.
- Dado que un compañero cae, cuando termina el combate, entonces se levanta con un poco de vida. Si cae el líder y queda alguien de pie, el control pasa a ese miembro. Solo hay derrota si cae todo el grupo.
- Dado un compañero, cuando gana experiencia, entonces sube de nivel aunque no esté activo (a un ritmo menor, definido en datos).

### HU-6: Vivir una historia con escenas
Como jugador, quiero escenas y diálogos que cuenten la Leyenda de los Soles con sus personajes, para involucrarme en la aventura.

Criterios de aceptación:
- Dado un disparador (entrar a una zona, hablar con alguien, vencer a un jefe), cuando se activa, entonces corre su escena: los actores se mueven, la cámara se desplaza y aparecen diálogos con retrato.
- Dado un diálogo, cuando avanzo, entonces puedo acelerar el texto y, si la escena ya la vi, saltarla.
- Dado el guion en archivos de datos, cuando corren las pruebas, entonces se verifica que todo nodo es alcanzable, toda referencia (actor, misión, bandera, zona) existe y todo texto tiene sus caracteres en la fuente.

### HU-7: Tomar decisiones que importan
Como jugador, quiero que mis decisiones cambien qué pasa después, para sentir que la historia es mía.

Criterios de aceptación:
- Dado un diálogo con opciones, cuando elijo, entonces queda registrada una bandera persistente y el juego lo indica sutilmente ("Cihuacóatl recordará esto").
- Dadas al menos 6 decisiones mayores, cuando juego, entonces cada una cambia al menos uno de estos: compañero disponible, misión abierta o cerrada, diálogo posterior, final.
- Dadas las banderas al final del acto 3, cuando llego al desenlace, entonces se elige uno de 3 finales según una regla pura con prueba.

### HU-8: Misiones secundarias y diario
Como jugador, quiero misiones secundarias con ramas y un diario que las registre, para tener motivos de explorar y volver a las mazmorras.

Criterios de aceptación:
- Dado que acepto una misión, cuando abro el diario, entonces veo su objetivo actual y dónde se dio.
- Dada una misión ramificada, cuando cumplo un objetivo de una forma u otra, entonces avanza por la rama correspondiente y la otra se cierra.
- Dado el contenido v1, cuando cuento las misiones, entonces hay entre 15 y 20 secundarias, y al menos 5 tienen ramas.

### HU-9: Volver a Tamoanchan
Como jugador, quiero una aldea que crece con la historia, con tienda, herrero y gente con quien hablar, para tener un hogar entre mazmorras.

Criterios de aceptación:
- Dado que estoy en Tamoanchan, cuando hablo con el tianguis, entonces compro y vendo con cacao.
- Dado el herrero, cuando le doy materiales de mazmorra y cacao, entonces mejora una pieza de equipo.
- Dado el avance de la historia, cuando vuelvo a la aldea, entonces aparecen nuevos habitantes, edificios y diálogos según las banderas.

### HU-10: Guardar y continuar
Como jugador, quiero guardar en altares y continuar donde lo dejé, en varias ranuras, para no perder mi aventura.

Criterios de aceptación:
- Dado un altar, cuando lo activo, entonces se guarda toda la partida (héroe, grupo, inventario, banderas, misiones, zona) con escritura atómica, como hoy.
- Dadas 3 ranuras, cuando elijo una en el título, entonces veo nombre de zona, nivel del héroe y tiempo jugado.
- Dado un guardado del juego de plataformas (formato v1), cuando abro el juego, entonces se respalda sin borrarlo y se ofrece empezar una aventura nueva. **Es un cambio que rompe compatibilidad, ver la sección de Diseño técnico, D7.**

## Diseño técnico

### D1. Vista, cámara y resolución
- **Resolución:** se conservan la vista 384×216 y el render a 768×432 del rediseño.
- **Tiles:** la cuadrícula es de 16 px.
- **Perspectiva 3/4:** cada tile de muro tiene "tapa" (vista desde arriba) y "cara" (frente visible, 1 tile de alto).
- **Cámara:** sigue al líder con zona muerta y se acota a los bordes del mapa. Se reaprovecha `run::clamp_cam`.
- **Tradeoff:** la 3/4 es más rica que la cenital pura y es la de la referencia (Zelda, Mana), pero obliga a ordenar el dibujo por profundidad y a resolver oclusión: el héroe detrás de un muro se dibuja en silueta.

### D2. Movimiento y colisión
- **Movimiento:** sin gravedad. El movimiento en 8 direcciones se resuelve por ejes separados (x y luego y) contra los tiles sólidos, con el mismo patrón AABB de hoy.
- **Esquinas:** al chocar de canto, la caja se desliza hacia el hueco libre ("corner nudge").
- **Caja de colisión:** solo los pies (unos 10×6 px). La caja de daño cubre el cuerpo.
- **Física vieja:** la del plataformas (gravedad, saltos, plataformas de un sentido, escaleras) se retira.

### D3. Mundo: zonas a mano + mazmorras generadas
- **Zona:** el mundo es un grafo de zonas. Cada zona es un mapa de tiles con capas: suelo, muros, decoración y objetos/disparadores.
- **Zonas a mano (superficie, Tamoanchan):** se escriben en archivos de texto en `assets/mapas/`, con una cuadrícula de caracteres más una cabecera de entidades, legibles y versionables. Se cargan con `include_str!` para que el juego siga siendo un solo binario.
- **Mazmorras:**
  - Primero se genera un grafo de salas en cuadrícula de N×M celdas con la técnica de "llave y candado": árbol de recorrido más ciclos y puertas con llave.
  - Después se pinta cada sala con un bloque diseñado a mano, elegido por bioma y por tipo de sala.
  - Se reaprovechan la semilla y `rng.rs`, la idea de bloques de `rooms.rs` y la prueba de alcanzabilidad (`rooms::reachable`, ahora en 2D sin gravedad).
- **Tradeoff:** sin generación libre de terreno se pierde variedad, pero cada sala queda jugable y bonita, que es la misma razón que en la definición anterior.

### D4. Combate
- **Mecánica nueva:** el combate se reescribe para la vista cenital, con cajas de golpe en arco o rectángulo orientadas a la dirección.
- **Se conserva el diseño, no el código:**
  - telegrafía y halo rojo;
  - esquiva perfecta;
  - frenesí y rangos de combo;
  - golpe con pausa ("hitstop");
  - números de daño.
- **Fórmula de daño:** pura, con atributos. `daño = base_arma × (1 + fuerza/20) × mult_dones − defensa_objetivo/2`, con mínimo 1. Los valores finales salen del balance (último ticket).
- **Dones:** los enganches puros de `boons.rs` (`on_hit`, `on_dodge`, `on_kill`, `on_hurt`) se conservan.
- **Lanzar y clavar:** dependían del eje vertical, así que Coatlicue pasa a gobernar la **carga** y la defensa.
- **Códices:** se revisan uno por uno; los que dependen de la gravedad se reemplazan (lista en el ticket correspondiente).
- **Enemigos:** se reconvierten los tipos actuales (esqueleto, escudo, arquero, murciélago, Tzitzimitl) con IA cenital, una máquina de estados con persecución por ruta. Se agregan 4–6 tipos nuevos repartidos por bioma.

### D5. Grupo e IA de compañeros
- **Grupo:** `Party { miembros: Vec<Miembro>, activos: [Option<id>; 2], lider }`. Quetzalcóatl siempre está en el grupo, aunque no sea el líder.
- **IA:** una máquina de estados por compañero (seguir, combatir, defender, distancia, levantarse) con búsqueda A* sobre la cuadrícula. El A* es puro y probado, con caché por sala y un recálculo cada 0.25 s como máximo.
- **Cambio de líder:** cambia qué miembro lee el teclado. La cámara pasa al nuevo líder con un barrido corto.
- **Xólotl:** su código actual se reescribe como el primer compañero.
- **Tradeoff:** la IA de compañeros es la pieza de mayor riesgo técnico (R2). Se limita a órdenes simples y se mide con un piloto automático que juega una sala con compañeros y cuenta atascos.

### D6. Narrativa como datos
- **Guion:** vive en archivos `assets/historia/*.ron`, un formato de datos de Rust legible y con serde. Cada nodo de diálogo tiene:
  - actor y retrato;
  - texto;
  - opciones;
  - condiciones (banderas, misión en curso, compañero activo);
  - efectos (poner bandera, dar objeto, abrir misión, reclutar, iniciar escena).
- **Escenas:** una lista de comandos con tiempos: `mover actor`, `mirar`, `decir`, `esperar`, `cámara a`, `fundido`, `sonido`. Las ejecuta un intérprete puro y probado.
- **Banderas:** un `BTreeMap<String, i32>` persistente. Las misiones son máquinas de estados en datos (pasos, ramas, recompensas).
- **Validador:** una prueba recorre todo el guion y comprueba referencias, alcanzabilidad y glifos.
- **Contenido:** Claude lo escribe en borrador, como pasó con Tamoanchan, y el PO lo revisa. Un hito de revisión por acto.
- **Revisión cultural:** sigue pendiente (P4 de la definición anterior) y se vuelve más importante (R4).

### D7. Guardado v2 (rompe compatibilidad)
- **Archivo:** `meta.rs` pasa a `SAVE_VERSION = 2`, con 3 ranuras más un archivo global de opciones.
- **Se conserva:** la escritura atómica, el respaldo de archivos dañados y `QZ_SAVE`.
- **Rompe compatibilidad:** el progreso del plataformas (huesos, habitantes, récords del Tonalli) **no se migra**, porque sus conceptos no existen en el RPG.
- **Política al encontrar un v1:** se respalda como `*.v1.bak` y se empieza una aventura nueva.
- **VoBo dedicado de la regla 9: dado por el PO el 2026-11-30.**

### D8. Arte
- **Se reaprovecha:** el kit del rediseño (Ramp6, contornos, borde de luz, mapa de luz con color, fuente Jersey 10, marcos de códice). El terreno horneado por sala con autotiling de 47 casos también sirve en cenital, aplicado a las tapas de los muros.
- **Nuevo:**
  - caras frontales de muros por bioma;
  - suelos con variación;
  - sprites en 4 direcciones (abajo, arriba, lado, y lado en espejo) para el héroe, los compañeros y los enemigos;
  - retratos de diálogo (64×64) procedurales para personajes con nombre.
- **Animaciones por personaje:** quieto, caminar, atacar (3), esquivar, daño, caer. Si el arte procedural no da la calidad, el plan B es pasar a arte a mano (R1).

### D9. Qué módulos se conservan, adaptan o reemplazan

| Se conserva | Se adapta | Se reemplaza / retira | Nuevo |
|---|---|---|---|
| `art`, `canvas`, `font`, `light`, `codice`, `rng`, `calendar`, `audio`, `debug` | `render` (y-sort, capas 3/4), `terrain` (tapas/caras), `scenery`/`biomes` (cenital), `sprites` (4 direcciones), `boons`, `codex`, `items` (5 ranuras + atributos), `meta` (v2), `ui`/`choice` (menús RPG), `dialogue`/`village`/`refuge` (Tamoanchan cenital), `xolotl` (→ compañero), `boss` (jefes cenitales) | `player` (física de plataformas), `combat` (mecánica vertical), `level` (plataformas, escaleras), `rooms`/`descent` (salas laterales y puertas de recompensa), `hazards` (aplastadores y viento verticales → trampas de suelo) | `world` (zonas y transiciones), `dungeon` (generador llave y candado), `party` + `ai` (A*), `stats` (niveles y atributos), `inventory`, `script` (diálogos, escenas, banderas), `quests`, `menus` |

### D10. Calidad
- Se mantienen el criterio de merge (`cargo test` + `cargo clippy --all-targets -- -D warnings` pegados en el PR), las capturas por ticket y el piloto automático (`QZ_AUTO`), adaptado a cenital.
- Las variables de depuración (`QZ_SCENE`, `QZ_SEED`, `QZ_GOD`…) siguen existiendo con escenas nuevas por zona.

## Diagramas

### Ciclo de juego

```mermaid
flowchart LR
    T[Título<br/>3 ranuras] --> A[Tamoanchan<br/>aldea persistente]
    A <--> S[Regiones de superficie<br/>a mano]
    S --> E{Entrada al<br/>nivel N del Mictlán}
    A --> E
    E --> M[Mazmorra generada<br/>semilla nueva]
    M -->|dones y Códices<br/>temporales| M
    M -->|vence guardián / jefe| H[Escena de historia<br/>banderas + decisiones]
    H --> A
    M -->|cae todo el grupo| D[Muerte híbrida<br/>conserva nivel y equipo<br/>pierde dones, Códices, 50% cacao]
    D --> AL[Último altar]
    AL --> A
    H -->|acto 3 terminado| F{Regla de finales}
    F --> F1[Final 1]
    F --> F2[Final 2]
    F --> F3[Final 3]
```
Muestra la estructura híbrida: lo persistente (aldea, superficie, historia) y lo que se reinicia (cada visita a una mazmorra).

### Módulos del juego

```mermaid
flowchart TB
    subgraph Datos["Datos versionados (assets/)"]
        MAP[mapas/*.txt]
        HIS[historia/*.ron<br/>diálogos, escenas, misiones]
    end
    subgraph Logica["Lógica pura y probada"]
        WORLD[world<br/>zonas y transiciones]
        DUN[dungeon<br/>llave y candado + semilla]
        SCRIPT[script<br/>intérprete + banderas]
        QUEST[quests]
        STATS[stats + inventory]
        PARTY[party + ai A*]
        COMBAT[combat cenital<br/>+ boons + codex]
    end
    subgraph Presentacion["Presentación (reutilizada del rediseño)"]
        RENDER[render y-sort 3/4]
        LIGHT[light]
        TERRAIN[terrain tapas/caras]
        SPR[sprites 4 dir + retratos]
        UI[ui / menús / font / codice]
    end
    SAVE[(meta v2<br/>3 ranuras)]
    MAP --> WORLD
    HIS --> SCRIPT --> QUEST
    WORLD --> DUN
    DUN --> COMBAT
    PARTY --> COMBAT
    STATS --> COMBAT
    SCRIPT --> PARTY
    WORLD --> RENDER
    COMBAT --> RENDER
    RENDER --> LIGHT & TERRAIN & SPR
    SCRIPT --> UI
    STATS & PARTY & SCRIPT & QUEST & WORLD <--> SAVE
```
Separa los datos editables, la lógica pura (donde viven las pruebas) y la presentación que se reaprovecha del rediseño.

### Modelo del guardado v2

```mermaid
erDiagram
    RANURA ||--|| HEROE : contiene
    RANURA ||--o{ COMPANERO : recluto
    RANURA ||--|| INVENTARIO : tiene
    RANURA ||--o{ BANDERA : registra
    RANURA ||--o{ MISION : sigue
    RANURA ||--|| UBICACION : esta_en
    RANURA ||--o{ MAZMORRA : progreso
    HEROE ||--|{ RANURA_EQUIPO : lleva
    COMPANERO ||--|{ RANURA_EQUIPO : lleva
    HEROE { int nivel int xp int vida int fuerza int tonalli int defensa int agilidad }
    COMPANERO { string id int nivel int xp bool activo }
    INVENTARIO { int cacao map objetos map materiales }
    BANDERA { string clave int valor }
    MISION { string id string paso string rama bool terminada }
    UBICACION { string zona string altar }
    MAZMORRA { int nivel bool superada int visitas }
    RANURA_EQUIPO { string ranura string objeto int mejora }
```
Lo que persiste entre sesiones. Los dones y Códices no aparecen porque viven solo durante una visita a una mazmorra.

## Contenido propuesto (borrador, sujeto a revisión del PO y cultural)

- **Acto 1 — El Quinto Sol sin gente:**
  - Se desarrolla en Tamoanchan y en las regiones de superficie: Tollan en ruinas y la selva del borde de Tlalocan.
  - Se reclutan Xólotl y Cihuacóatl.
  - Termina con la bajada a los niveles 1–3 del Mictlán y el jefe Tezcatlipoca.
- **Acto 2 — El reino de los descarnados:**
  - Niveles 4–6 y la región de superficie de Teotihuacan, donde se prepara el Quinto Sol.
  - Se recluta un guerrero águila (macehual).
  - Jefa: Itzpapálotl.
- **Acto 3 — Los huesos preciosos:**
  - Niveles 7–9.
  - Mictecacíhuatl puede volverse aliada o enemiga según las decisiones.
  - Jefe final: Mictlantecuhtli.
  - Incluye la caída de los huesos, según el mito, y los 3 finales.
- **Compañeros v1:**
  - **Xólotl:** cuerpo a cuerpo, rastrea y revive.
  - **Cihuacóatl:** magia y curación; en el mito muele los huesos.
  - **Guerrero águila:** a distancia, con atlatl.
  - **Mictecacíhuatl:** condicional; maldiciones.

## Riesgos y preguntas abiertas

**Riesgos**
- **R1 — Volumen de arte procedural.**
  - Sprites en 4 direcciones con 6+ animaciones para unos 4 compañeros, unos 12 enemigos y jefes, más retratos y 12+ biomas o regiones, todo hecho por código.
  - El rediseño mostró que es posible, pero lento.
  - Mitigación: un piloto de arte cenital (héroe + Tamoanchan) con revisión del PO antes de producir el resto.
  - Plan B: arte a mano.
- **R2 — IA de compañeros.** Se mitiga con órdenes simples, teletransporte al atorarse y un piloto automático que mide atascos.
- **R3 — Volumen narrativo (8–12 h).**
  - Escribir, probar y revisar 3 actos, 15–20 secundarias y 3 finales es el grueso del esfuerzo.
  - Lo escribe Claude en borrador y la revisión del PO es el cuello de botella. Se mitiga con revisión por acto.
- **R4 — Fidelidad cultural.** Más historia significa más riesgo de errores. La revisión cultural (P4 anterior) se vuelve necesaria antes de publicar.
- **R5 — Reescritura grande.**
  - Se retiran o reescriben unas 6,500 de las 18,000 líneas actuales (`combat`, `player`, `level`, `rooms`, `descent`, `hazards` y partes de `render`).
  - Mitigación: hitos jugables y la etiqueta `v-plataformas`.
- **R6 — Esfuerzo multi-semana.** El volumen es varias veces el del pivote anterior: unos 30 tickets.

**Preguntas abiertas: resueltas con el VoBo del 2026-11-30 (se aceptaron las propuestas)**
- **P1:** al morir, ¿se pierde el 50% del cacao sin gastar? *Propuesta: sí*, igual que la regla de huesos anterior. La alternativa es no perder nada.
- **P2:** ¿qué pasa con el **Tonalli del día** y los **Cinco Soles**? *Propuesta:* el Tonalli queda como "mazmorra del día" opcional (misma semilla para todos, sin afectar la historia) desde el acto 2. Los Cinco Soles pasan a dificultades de Nuevo Juego+, **fuera de v1**.
- **P3:** ¿te sirven las regiones de superficie (Tollan, el borde de Tlalocan, Teotihuacan) y los compañeros propuestos? *Propuesta: los de arriba, como borrador.*
- **P4:** ¿se cierra el **ticket 013** (balance del plataformas) como obsoleto, sin el playtest? *Propuesta: sí.* Su balance ya no aplica.
- **P5:** ¿mando en v1? *Propuesta: no*, solo teclado. La arquitectura de entrada se deja lista para agregarlo.
- **P6:** ¿qué del `docs/PENDIENTES.md` anterior sigue vivo? *Propuesta:* lo que dependa del plataformas (ajuste de físicas, el Escudo en la cornisa, el balance de salas) se marca obsoleto al cerrar el primer ticket. Lo demás (revisión cultural, narrativa, audio, CI) se conserva.

## Impacto estimado

Lista tentativa; se refina con `nuevo-ticket` después del VoBo. Va por hitos y cada hito termina jugable.

**H0 — Preparación**
1. Etiqueta `v-plataformas`, cierre del ticket 013 como obsoleto y limpieza de PENDIENTES.

**H1 — Base cenital (jugable: caminar por Tamoanchan)**

2. Movimiento 8 direcciones, colisión por ejes con deslizamiento en esquinas, cámara y y-sort.
3. Zonas a mano: formato de mapa, cargador, transiciones entre zonas y disparadores.
4. Terreno 3/4: tapas con autotiling y caras frontales de muros; suelo con variación; adaptar luz y paralaje.
5. Héroe en 4 direcciones (quieto, caminar, atacar, esquivar, daño, caer). **Piloto de arte con revisión del PO (R1).**
6. Tamoanchan cenital (mapa, habitantes actuales, diálogos existentes portados).

**H2 — Combate (jugable: pelear en una sala)**

7. Combate cenital del héroe: combo, carga, esquiva y esquiva perfecta, especial con tonalli, hitstop, frenesí.
8. Enemigos cenitales: IA con ruta, los 5 tipos actuales reconvertidos y telegrafía en el suelo.
9. Enemigos nuevos por bioma (4–6 tipos).
10. Trampas de suelo cenitales (sustituyen a `hazards`).

**H3 — RPG (jugable: subir de nivel y equiparse)**

11. Estadísticas, experiencia y niveles con curva en datos.
12. Inventario y equipo en 5 ranuras con comparación; objetos consumibles.
13. Menús RPG: inventario, equipo, estado, opciones.
14. Guardado v2 con 3 ranuras, altares y muerte híbrida (respaldo del v1, **VoBo de la regla 9**).

**H4 — Mazmorras (jugable: el Mictlán completo sin historia)**

15. Generador de mazmorras llave y candado con semilla y pruebas de alcanzabilidad.
16. Bloques de salas por bioma para los 9 niveles; cofres, salas de reto, sala de don.
17. Dones y Códices adaptados a cenital (revisión uno por uno).
18. Guardianes de los 9 niveles.
19. Jefes mayores cenitales: Tezcatlipoca, Itzpapálotl, Mictlantecuhtli.

**H5 — Grupo**

20. Grupo, IA de compañeros con A* y órdenes; Xólotl como primer compañero.
21. Cambio de líder, caída y levantada, reglas de derrota; HUD de grupo.
22. Cihuacóatl, el guerrero águila y Mictecacíhuatl: sprites, habilidades y progresión.

**H6 — Narrativa**

23. Motor de guion: diálogos con ramas, banderas y validador.
24. Motor de escenas (intérprete de comandos), retratos y saltar o acelerar.
25. Misiones y diario.
26. Acto 1: guion, escenas y regiones Tollan y borde de Tlalocan (revisión del PO).
27. Acto 2: guion, escenas y Teotihuacan (revisión del PO).
28. Acto 3: guion, escenas y 3 finales (revisión del PO).
29. Misiones secundarias (15–20, 5+ ramificadas).

**H7 — Cierre**

30. Tianguis, herrero y economía de cacao y materiales.
31. Audio por región y jefe.
32. Mazmorra del día (Tonalli), si se acepta P2.
33. Balance y piloto de 8–12 h; documentación final.
