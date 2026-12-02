# Definición: combate con mouse, habilidades por equipo y panel de inventario

> Estado: **aprobado por el PO (VoBo del 2026-12-01)**, con las preguntas P1–P6 resueltas en la tabla de decisiones.

## Resumen ejecutivo

El combate deja el teclado y pasa al mouse, como en League of Legends: clic derecho para caminar y para atacar,
y habilidades **Q W E R** que se lanzan hacia el cursor. Las habilidades salen del **equipo**, como en Albion Online:
el arma da Q, W y E, y cada pieza de armadura da la suya, así que la *build* que el jugador arma con lo que encuentra
define cómo pelea. El menú de pestañas se sustituye por un **panel de inventario** al estilo de Albion, con casillas de
equipo, bolsa y botones, en el arte del juego: obsidiana, oro, papel amate y grecas.

## Objetivo de negocio

- El PO no está conforme con el combate actual. Quiere el control de un ARPG/MOBA con mouse, que se sienta
  preciso y moderno.
- Que **conseguir objetos importe**: cada pieza cambia las habilidades, no solo los números. El inventario es donde se
  ve y se arma esa build.
- Conservar lo propio del juego: **capturar en vez de matar** (071), el viento de Ehécatl (070), los dioses y el
  códice.

## Decisiones ya tomadas por el PO (2026-12-01)

| # | Decisión | Elección |
|---|---|---|
| C1 | Proceso | Definición primero (este documento). |
| C2 | Mouse | Como LoL: **clic derecho** en el suelo para moverse, clic derecho sobre un enemigo para atacarlo automáticamente; QWER se lanzan hacia el cursor. |
| C3 | Habilidades | Las da el **equipo**, como en Albion: cambiar la build cambia QWER. |
| C4 | Casillas | Estilo Albion adaptado: tocado, pectoral (ichcahuipilli), sandalias, capa (tilmatli), arma, chimalli, consumible y comida, más la bolsa. |
| P1 | Lanzamiento | Mantener la tecla para ver el indicador en el suelo y soltarla para lanzar hacia el cursor. |
| P2 | Teclado | Solo mouse para moverse: sin WASD ni flechas. |
| P3 | Variantes | Cada arma trae Q, W y E fijas; las variantes estilo Albion quedan para después. |
| P4 | Cámara | Fija al héroe, como hoy. |
| P5 | Esquiva perfecta | Se conserva en unas sandalias (F): justo a tiempo da cámara lenta y contraataque. |
| P6 | Dones de los dioses | Se vuelven mejoras de las habilidades mientras se está en la mazmorra ("tu Q quema"). |

## Alcance

### Incluye

- **Control con mouse:**
  - clic derecho para moverse por una ruta (A*), con una marca en el suelo;
  - clic derecho sobre un enemigo para fijarlo como objetivo y atacarlo automáticamente: el héroe camina hasta el alcance de su arma y golpea al ritmo del arma;
  - clic derecho sobre un habitante, un guerrero rendido, un altar o una boca para caminar hasta él e interactuar (hablar, **capturar**, orar o entrar);
  - el cursor cambia según lo que tiene debajo (suelo, enemigo, persona, objeto), con un contorno sobre lo apuntado.
- **Habilidades:**
  - **Q W E** las da el arma; **R**, el pectoral; **D**, el tocado; **F**, las sandalias (el movimiento: ráfaga o planeo de Ehécatl).
  - La capa y el chimalli dan una **pasiva** cada uno; **1** usa el consumible y **2** la comida.
  - Cada habilidad tiene tipo (proyectil, cono, área, embestida, objetivo, mejora propia), alcance, enfriamiento, costo de tonalli y efectos: daño, aturdir, ralentizar, empujar, curar y **someter**.
  - Todo esto vive en datos.
- **Indicadores de lanzamiento** en el piso isométrico (línea, cono o círculo) mientras se mantiene la tecla, y la habilidad sale al soltarla (lanzamiento con indicador; ver P1). Hay barra de habilidades con enfriamientos y costo.
- **Panel de inventario** (tecla **I**), al estilo de la referencia y con el tema del juego:
  - retrato, nombre y rango del héroe, y su **poder de equipo** (como el 1013 de Albion);
  - cuadrícula de 8 casillas de equipo, cada pieza con su nivel de mejora (055) y su habilidad;
  - cacao y valor de lo que se carga;
  - bolsa de 24 casillas con pilas;
  - botones **Opciones**, **Ordenar** y **Apilar**;
  - arrastrar y soltar con el mouse, clic derecho para equipar o usar;
  - al pasar el cursor, una ficha con estadísticas, habilidades y la comparación con lo puesto.
  - El mundo **no se detiene** mientras está abierto, como en Albion.
- **Las otras pestañas** del menú actual pasan a teclas propias: **J** Diario, **C** Códice, **G** Grupo, **M** Mapa (ya existe) y **Esc** Opciones y salir. Estado (las estadísticas) se integra en el panel de inventario.
- **Objetos y armas:**
  - las 29 piezas actuales pasan a las nuevas casillas: Cabeza → Tocado y las demás igual;
  - se agregan armas con habilidades: macuahuitl, tepoztopilli, átlatl, honda, arco y un bastón del viento;
  - se agregan chimallis, consumibles y comida.
- **Guardado v4** con las 8 casillas y la **migración automática** desde v3: nadie pierde su partida.
- **Capa de intenciones:** el mundo recibe intenciones ("ir a", "atacar a", "lanzar Q hacia", "interactuar con"), no teclas. El mouse y los pilotos generan intenciones, y las pruebas y los pilotos siguen funcionando.

### No incluye

- **Elegir entre varias variantes de Q, W o E por arma**, como el árbol de Albion. En esta versión cada arma trae sus habilidades fijas (ver P3).
- Peso de la bolsa, mercado entre jugadores, fabricación nueva y monturas.
- Control con mando: se estudia después. Tampoco hay movimiento con teclado (ver P2).
- Rebalancear la era (076): se medirá con el nuevo combate en el ticket de balance.
- Cambiar la IA de los enemigos, salvo lo necesario para que respondan a objetivos y aturdimientos.

## Historias de Usuario

### HU-1: Moverme con el mouse
Como jugador, quiero caminar con clic derecho, para moverme como en un MOBA.

Criterios de aceptación:
- Dado un clic derecho en suelo pisable, cuando lo suelto, entonces el héroe camina por la ruta más corta y aparece una marca donde hice clic.
- Dado un clic en agua o en un muro, cuando no hay forma de llegar, entonces camina al punto alcanzable más cercano.
- Dado que mantengo el clic derecho, cuando muevo el mouse, entonces el héroe sigue al cursor.
- Dado un clic sobre un habitante, un altar o una boca, cuando llega a su lado, entonces habla, ora o entra.

### HU-2: Atacar y capturar con el mouse
Como jugador, quiero hacer clic derecho sobre un enemigo para atacarlo, y sobre un rendido para capturarlo.

Criterios de aceptación:
- Dado un enemigo bajo el cursor, cuando hago clic derecho, entonces queda marcado como objetivo, el héroe se acerca al alcance de su arma y lo ataca al ritmo del arma.
- Dado un objetivo que muere o se rinde, cuando pasa, entonces el ataque automático se detiene.
- Dado un guerrero rendido, cuando le hago clic derecho, entonces el héroe va hacia él y lo captura (071).
- Dado que paso el cursor sobre un enemigo, entonces el cursor cambia y el enemigo se resalta con un contorno.

### HU-3: Habilidades QWER según mi equipo
Como jugador, quiero que mi arma y mis piezas me den habilidades distintas, para que mi build cambie cómo peleo.

Criterios de aceptación:
- Dado un arma equipada, entonces Q, W y E son las de esa arma; al cambiarla, cambian en la barra.
- Dado el pectoral, el tocado y las sandalias, entonces dan R, D y F; la capa y el chimalli dan una pasiva.
- Dada una habilidad de proyectil o de cono, cuando mantengo su tecla, entonces veo el indicador hacia el cursor; al soltarla, sale en esa dirección.
- Dada una habilidad en enfriamiento o sin tonalli suficiente, cuando la intento, entonces no sale y la barra lo muestra.
- Dada una habilidad con *someter*, cuando deja a un humano sin vida, entonces queda rendido, nunca muerto (071).

### HU-4: Panel de inventario
Como jugador, quiero un panel con mis casillas de equipo y mi bolsa, para ver y armar mi build.

Criterios de aceptación:
- Dada la tecla I, entonces se abre el panel a un lado y el juego sigue corriendo.
- Dada una pieza en la bolsa, cuando la arrastro a su casilla (o le hago clic derecho), entonces se equipa y la anterior vuelve a la bolsa.
- Dada una pieza que no corresponde a una casilla, cuando la arrastro ahí, entonces no entra.
- Dado el cursor sobre una pieza, entonces veo su ficha: estadísticas, nivel de mejora, habilidad que da y la comparación con lo puesto.
- Dados los botones, Ordenar ordena la bolsa por tipo y valor, Apilar junta las pilas, y Opciones abre las opciones.
- Dado el panel, entonces se ve en el estilo del juego y no en el de Albion.

### HU-5: Mi partida sigue
Como jugador con una partida guardada, quiero que siga funcionando tras el cambio.

Criterios de aceptación:
- Dada una partida v3, cuando la cargo, entonces las 5 piezas puestas pasan a sus casillas nuevas y nada se pierde. La versión anterior queda respaldada como `.v3.bak`.

## Diseño técnico

- **D1. Intenciones en lugar de teclas.**
  - `Input` (estado de teclas) se sustituye por `Intencion`: `IrA(punto)`, `Atacar(enemigo)`, `Interactuar(cosa)`, `Lanzar(casilla, punto)`, `Usar(consumible o comida)` y `Detener`.
  - Una capa de entrada traduce mouse y teclado a intenciones, con el *picking* isométrico de D2. Los pilotos (prólogo, era, tramo) emiten intenciones directamente.
  - Las pruebas del mundo dejan de depender de cómo se dibuja.
  - *Tradeoff:* hay que reescribir la entrada y los pilotos, pero el mundo queda probado sin pantalla y cambiar los controles después cuesta poco.
- **D2. Del clic al mundo** (*picking* isométrico).
  - **Suelo:** la proyección es `X = 4(x−y)`, `Y = 2(x+y) − 4z`. Se invierte para el suelo suponiendo una `z`, se lee la altura real ahí y se repite 2 o 3 veces hasta que converge.
  - **Personajes:** se toman con el rectángulo de su sprite en pantalla, priorizando el más cercano a la cámara.
  - **Prueba:** proyectar y volver a encontrar el mismo punto.
- **D3. Movimiento por ruta.**
  - El A* por casillas que ya usan los compañeros y los pilotos produce la ruta. El héroe la sigue con la colisión actual (`move_and_slide`), igual que el piloto de la era (074).
  - Para un objetivo que se mueve, la ruta se recalcula.
- **D4. Habilidades en datos** (`assets/datos/habilidades.ron`).
  - Cada habilidad tiene id, nombre, tipo, alcance, radio o ancho, enfriamiento, costo, daño (escalado por atributos), efectos y su animación (las de `model::Anim`).
  - `objetos.ron` gana, por pieza, `habilidades: { q, w, e }` (armas) o `habilidad` (armaduras), y `pasiva`.
  - El combate actual (combo, carga, giro, especial, frenesí y curación) se reparte en habilidades de armas y piezas; no se pierde lo hecho. La esquiva perfecta pasa a unas sandalias (P5).
  - Los dones de los dioses (042) se vuelven modificadores de habilidades dentro de la mazmorra (P6).
  - El sistema de telegrafía y los efectos (072) ya dibujan áreas en el piso y se reusan para los indicadores.
- **D5. Ataque automático:** estadísticas del arma (alcance, ritmo, daño) y un estado `Objetivo` en el héroe. Los aturdimientos y empujones que ya existen en `foe.rs` se reusan.
- **D6. Panel de inventario.**
  - Interfaz isométrica nueva en `iso/inventario.rs`, dibujada en la pantalla grande como la de 066, no en el lienzo cenital.
  - Los iconos de los objetos se generan con vóxeles: cada pieza es un modelo pequeño horneado como sprite, el mismo pipeline que los personajes.
  - Arrastrar y soltar con el mouse; `Inventory` gana `mover(desde, hacia)`, `ordenar()` y `apilar()`.
- **D7. Guardado v4.**
  - `puesto` pasa de 5 a 8 casillas y se agregan las asignaciones de consumible y comida. Se migra en `save.rs` como en el 068.
  - **Esto rompe compatibilidad** del formato y de los controles (regla 9): la migración es automática y este documento pide VoBo explícito para ello.
- **D8. Teclas.**
  - Q W E R D F para habilidades, 1 y 2 para consumibles, I inventario, J diario, C códice, G grupo, M mapa y Esc opciones. La cámara sigue fija al héroe (P4).
  - La E deja de ser hablar y capturar: eso pasa al clic derecho.

## Diagramas

```mermaid
flowchart LR
    M[Mouse y teclado] --> P[Picking isométrico<br/>pantalla → casilla o entidad]
    P --> T[Traducción a intenciones]
    PI[Pilotos y pruebas] --> I
    T --> I[Intención<br/>IrA · Atacar · Interactuar · Lanzar · Usar]
    I --> W[World::update]
    W --> R[Ruta A* y movimiento]
    W --> C[Combate: ataque automático y habilidades]
    C --> H[Habilidades del equipo<br/>habilidades.ron + objetos.ron]
    W --> V[Vista isométrica + interfaz<br/>barra QWER · indicadores · panel]
```
El mouse y los pilotos llegan al mundo por la misma puerta, las intenciones. Por eso las pruebas no necesitan
pantalla.

```mermaid
sequenceDiagram
    actor J as Jugador
    participant E as Entrada
    participant W as World
    participant V as Vista
    J->>E: clic derecho sobre un guerrero
    E->>V: ¿qué hay bajo el cursor?
    V-->>E: enemigo #3
    E->>W: Atacar(#3)
    loop cada cuadro
        W->>W: ¿en alcance del arma? si no, camina por la ruta
        W->>W: golpe al ritmo del arma
    end
    W-->>V: el guerrero queda rendido
    J->>E: clic derecho sobre el rendido
    E->>W: Interactuar(#3)
    W->>W: camina y lo captura (cautivos +1)
```

```mermaid
erDiagram
    PIEZA ||--o| HABILIDAD : "da (R, D o F)"
    ARMA ||--|{ HABILIDAD : "da Q, W y E"
    PIEZA ||--o| PASIVA : "capa o chimalli"
    CASILLA ||--o| PIEZA : "lleva puesta"
    BOLSA ||--o{ PILA : "24 casillas"
    PILA }o--|| PIEZA : "de"
    HABILIDAD {
        string id
        string tipo
        float alcance
        float enfriamiento
        int costo_tonalli
        string efectos
    }
```
Qué da cada cosa. La build es el conjunto de las 8 casillas.

### Maqueta del panel (posición y contenido; el arte va en el piloto visual)

```
┌──────────────────────────────────────────── ✕ ┐
│ (retrato)  Ehécatl-Quetzalcóatl · Cuachic       │
│            Poder de equipo 214                  │
│        [tocado]   [ pectoral ]   [ capa ]       │
│        [ arma ]   (silueta)      [chimalli]     │
│        [consum.]  [sandalias ]   [ comida ]     │
│  cacao 128              valor de lo cargado 940 │
│ ───────── Bolsa 11/24 ─────────────────────────  │
│ [ ][ ][ ][ ][ ][ ]                              │
│ [ ][ ][ ][ ][ ][ ]   (24 casillas con pilas)    │
│ [ ][ ][ ][ ][ ][ ]                              │
│ [ ][ ][ ][ ][ ][ ]                              │
│  [ Opciones ]   [ Ordenar ]   [ Apilar ]        │
└─────────────────────────────────────────────────┘
```
Marco de obsidiana con greca dorada y fondo de papel amate, la paleta de la interfaz del 066. Las casillas llevan el
borde del color del nivel de mejora y la letra de la habilidad que dan (Q, R, D, F), en lugar de los números
romanos de Albion.

## Riesgos y preguntas abiertas

- **Riesgo, picking:** en terreno con mucho relieve puede fallar por unos píxeles. Se mitiga con la iteración de D2 y una prueba.
- **Riesgo, alcance grande:** el combate, la entrada, los objetos, el panel y el guardado se tocan a la vez. Se mitiga con tickets en orden y la capa de intenciones primero, para que las pruebas protejan el resto.
- **Riesgo, arte de iconos:** generar iconos de objetos con vóxeles es nuevo. Por eso el primer ticket visual es un **piloto del panel para VoBo**, como se hizo con el estilo (060).

## Impacto estimado (tentativo)

1. **Intenciones:** la capa de intenciones y el *picking* isométrico, con pruebas, y los pilotos migrados.
2. **Movimiento con clic derecho:** ruta, marca, seguir el cursor e interactuar (hablar, capturar, orar, entrar).
3. **Ataque automático y objetivo,** con cursor y contorno.
4. **Habilidades en datos:** `habilidades.ron`, indicadores, barra QWER/DF/12, enfriamientos y costos.
5. **Armas y piezas:** las existentes reasignadas, armas nuevas con sus habilidades, chimallis, consumibles y comida, y las pasivas.
6. **Piloto visual del panel de inventario,** con iconos de vóxeles, para VoBo del PO.
7. **Panel de inventario completo:** arrastrar y soltar, ficha, Ordenar, Apilar y Opciones; las teclas J, C y G para el resto.
8. **Guardado v4** con migración desde v3.
9. **Balance del nuevo combate** con el piloto y medición, como el 076.
