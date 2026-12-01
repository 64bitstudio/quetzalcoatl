# Arquitectura

Juego de un solo binario en Rust con [macroquad](https://macroquad.rs). No hay servidor, red ni base de datos. El juego es
el **RPG de acción cenital** de `src/rpg/` (definición: [`definiciones/rpg-cenital.md`](definiciones/rpg-cenital.md)).
El juego de plataformas anterior sigue compilado para consulta (`QZ_JUEGO=plataformas`) y se describe en el anexo.

## Visión general

```mermaid
flowchart LR
    main[main.rs] --> run[rpg::run<br/>ranuras, bucle, dibujo]
    run --> world[World<br/>estado de la partida]
    world --> zone[zone + ground<br/>mapas y terreno 3/4]
    world --> fight[fight + combat + foe<br/>combate y enemigos]
    world --> party[party<br/>grupo con IA y A*]
    world --> delve[delve + dungeon + rooms<br/>mazmorras generadas]
    world --> story[script + scene + quests + endings<br/>guion, escenas, misiones, finales]
    world --> econ[inventory + economy + shop<br/>equipo, tianguis, artesano]
    run --> art[hero_art, ally_art, npc_art,<br/>foe_art, props<br/>arte procedural]
    run --> sound[music + sound<br/>temas y efectos]
    run --> save[save<br/>3 ranuras JSON]
    data[(assets/<br/>mapas, historia, datos)] --> zone
    data --> story
    data --> econ
```

- **`rpg::run` (`mod.rs`):**
  - elige la ranura y carga o crea la `World`;
  - lee la entrada; mientras haya menú, tienda u ofrenda de un dios abiertos, el mundo espera;
  - llama a `World::update(dt, input)` y dibuja: mundo (y-sort), luz, HUD y pantallas;
  - toca la música de la zona y los efectos que pidió el mundo;
  - guarda cuando el mundo lo pide (`want_save`).
- **`World` (`world.rs`):** todo el estado de una aventura.
  - **Mundo y héroe:** zona, terreno, héroe, grupo, enemigos y trampas.
  - **Mazmorra en curso.**
  - **Historia:** banderas, diálogos y escenas vistas, misiones, registro y récords.
  - **`to_partida`/`from_partida`:** la convierten en el JSON guardado.
- **Lógica pura y probada:** la mayoría de los módulos (combate, IA y A*, generador, guion, escenas, misiones, finales,
  economía, audio) no dibujan. Las pruebas los ejercitan sin ventana, y los pilotos automáticos juegan la historia
  completa.
- **Contenido como datos:** mapas, guion, escenas, misiones, objetos, progresión y compañeros viven en `assets/` y se
  incluyen en el binario. Cada tipo tiene un validador en las pruebas: referencias, alcanzabilidad, banderas que alguien
  escribe y glifos.

### Un cuadro de `World::update`

1. Antes del cuadro se toma una foto del estado que suena (golpes, vida, nivel…).
2. `step_world`:
   1. muerte y reaparición;
   2. fundidos entre zonas;
   3. escena en curso (el jugador solo avanza, acelera o salta);
   4. misiones (`quests::advance`);
   5. conversación;
   6. combate del héroe;
   7. grupo (`update_allies`);
   8. enemigos y trampas;
   9. mazmorra (`update_delve`);
   10. efectos de los dones;
   11. movimiento con colisión por ejes, caídas, salidas y disparadores;
   12. cámara.
3. Se comparan antes y después: los efectos de sonido quedan en `World::sfx`.
4. Se acumula el registro de partida: tiempo por acto y por lugar, y muertes por nivel.

### Módulos de `src/rpg/`

| Módulo | Qué hace |
|---|---|
| `mod.rs` | Bucle principal, ranuras, hojas de arte y variables de depuración. |
| `world.rs` | Estado de la aventura, actualización, dibujo del mundo y del HUD, guardado. |
| `zone.rs`, `ground.rs`, `motion.rs`, `path.rs` | Mapas a mano (salidas, presencia, obras), terreno 3/4 horneado por trozos, movimiento y colisión, A*. |
| `fight.rs`, `combat.rs`, `foe.rs`, `traps.rs`, `guardian.rs` | Combate (combo, carga, esquiva perfecta, especial, frenesí), enemigos, trampas y patrones de los guardianes y jefes. |
| `party.rs` | Grupo de hasta 2 compañeros: IA con órdenes, A*, habilidades y caída. |
| `dungeon.rs`, `rooms.rs`, `blocks.rs`, `delve.rs` | Generador de mazmorras con llaves y candados, salas, recorrido, cofres y mazmorra del día. |
| `gifts.rs`, `gift_fx.rs` | Dones y Códices adaptados al RPG y sus efectos. |
| `stats.rs`, `inventory.rs`, `economy.rs`, `shop.rs`, `menu.rs` | Niveles y atributos, equipo y bolsa, tianguis y artesano, menús. |
| `script.rs`, `scene.rs`, `quests.rs`, `endings.rs` | Guion con ramas y banderas, escenas, misiones y la regla de los 3 finales. |
| `music.rs`, `sound.rs` | Temas por región y jefe con fundido cruzado, efectos y su reproducción. |
| `save.rs` | Ranuras, opciones, registro de partida y respaldo del guardado anterior. |
| `hero_art.rs`, `ally_art.rs`, `npc_art.rs`, `foe_art.rs`, `props.rs` | Arte procedural en 4 direcciones y retratos. |
| `story_tests.rs` | Pilotos de la historia, de las secundarias, de la mazmorra del día y de la duración. |

De la raíz se reusan `art`, `canvas`, `font`, `light`, `codice` (marcos), `rng`, `calendar`, `boons`, `codex`, `items` y
`sprites` (paletas y piezas de arte).

## Detalle por ticket (026–058)

Desde el ticket 058 es el juego por omisión: `main.rs` llama a `rpg::run()` salvo con `QZ_JUEGO=plataformas` o con una
escena de depuración del plataformas. `rpg::run` tiene su propio bucle, el mismo render target de 768×432 y la escala de
`render::fit_scale`. Lo que sigue es lo que agregó cada ticket, en orden.

- **`rpg/motion.rs` (ticket 027), lógica pura:**
  - **Movimiento:** dirección de 8 vías normalizada y colisión por ejes de una caja de pies (10×6) contra un `trait Grid` (`solid`, `pit`).
  - **Esquinas:** *corner nudge* de hasta 4 px; en diagonal, deslizamiento por la colisión por ejes.
  - **Abismos:** se cae cuando el centro de los pies está sobre uno, y se reaparece en el último suelo firme (`firm_ground`).
  - **Cámara:** con zona muerta, acotada al mapa (o centrada si el mapa es chico).
  - **Profundidad:** orden de dibujo por la `y` de los pies (`draw_order`).
  - **Dirección del sprite:** `Facing` de 4 direcciones; en diagonal conserva el eje anterior para no parpadear.
- **`rpg/zone.rs` (ticket 028), zonas a mano:**
  - **Formato:** archivos `assets/mapas/*.txt`, incluidos con `include_str!` (el juego sigue siendo un solo binario). Tienen una cabecera (`nombre`, `salida A: zona/B`, `aviso 1: texto`), luego `---` y la cuadrícula. Leyenda: `#` muro, `.` suelo, `~` agua, `o` abismo, `J` vasija, `P` pilar, `@` inicio, `A`–`H` salidas, `1`–`9` disparadores.
  - **Validación:** el *parser* rechaza caracteres y claves desconocidas. Una prueba verifica el grafo: cada salida va a una zona existente y llega a suelo.
  - **Llegada:** el héroe aparece en el tile de en medio de la letra, corrido al suelo vecino. Las salidas se "arman" solo después de pisar suelo normal, para que no rebote.
  - **`Fade`:** oscurece 0.25 s, cambia de zona con la pantalla negra y aclara 0.25 s. El héroe no se mueve mientras dura.
- **`rpg/ground.rs` (ticket 029), terreno 3/4:**
  - **`part()`:** clasifica cada tile en suelo, **tapa** (muro con muro debajo), **cara** (muro con suelo debajo, que muestra su frente), agua o abismo.
  - **Horneado:** `bake_canvas` hornea trozos de 8×8 tiles a 32 px de arte por tile.
  - **Suelo:** losas o tierra, continuo en coordenadas de mundo. Lleva detalles por tile que nunca repiten el del vecino izquierdo ni el de arriba (`floor_variants`) y sombra de contacto al pie de los muros.
  - **Muros:** la tapa sale de `terrain::rock_at`, natural. La cara lleva el estilo del bioma, con ceja de luz y base oscura. Tienen bordes irregulares, esquinas redondeadas, `outline_lit` y `rim`.
  - **Abismo y agua:** el abismo lleva acantilado en su borde de arriba y el agua, orilla. El brillo animado del agua se dibuja aparte.
  - **Biomas:** `look(bioma)` da la paleta según la cabecera `bioma:` de la zona. Hoy hay `superficie` y `mictlan1`.
  - **`Ground::step(budget_ms)`:** hornea trozos pendientes, primero los visibles. El bucle le da 8 ms por cuadro y el fundido de entrada espera a que los trozos visibles estén listos (`World::ground_ready`).
  - **Luz:** el bucle usa el `LightMap` del rediseño con el ambiente del bioma. `World::lights()` da el aura del héroe y el brillo de las salidas.
  - **Fondo:** fuera del mapa se ve el fondo del bioma, con neblina en paralaje.
- **`rpg/hero_art.rs` (ticket 030), guerrero serpiente en 4 direcciones:**
  - **De lado:** reutiliza `sprites::player_canvas` y sus poses (la izquierda es el espejo).
  - **De frente y de espaldas:** vistas nuevas (`hero_canvas`) armadas con las mismas piezas: piernas con sandalias, torso de escamas, collar y pectoral, braguero, brazos, cabeza de serpiente de frente o de nuca, penacho en abanico, capa y `sprites::weapon`. Su pose `FP` lleva las manos relativas a los hombros, el ángulo del arma, el agacharse y los pies levantados.
  - **Animaciones:** quieto, caminar, 3 golpes, esquivar, daño y caer. `HeroSprites::new(&equip)` arma las texturas.
  - **Revisión de arte:** `QZ_HOJA=frente|espaldas|lado` muestra la hoja de animaciones de una dirección.
- **Tamoanchan cenital (ticket 031):**
  - **Mapa:** `assets/mapas/tamoanchan.txt`, la zona inicial del modo cenital. Tiene el templo de Quetzalcóatl con el portal, plaza, estelas, casas, fuente y selva.
  - **Celdas nuevas en el formato de zona:** `K` casa, `Y` templo, `T` árbol y habitantes `c`/`x`/`e`/`m`.
  - **`ground.rs`:** las casas llevan techo de paja y pared de estuco. El templo, estuco rojo con gradas concéntricas vistas desde arriba (`temple_top`) y greca escalonada en el frente. La fachada que tiene una salida enfrente se dibuja como portal.
  - **`rpg/props.rs`:** árbol (3 variantes), estela con glifo y vasija.
  - **`rpg/npc_art.rs`:** los habitantes de frente: Cihuacóatl, el campesino de los primeros humanos, el eco de Ehécatl (Quetzalcóatl con atavíos de viento, translúcido) y Xólotl.
  - **Conversación:** con E, Z, J o Enter, frente a un habitante a ≤ 24 px, se abre el diálogo que da `dialogue::pick`, igual que en el refugio anterior. El héroe no se mueve mientras habla y un "!" marca a quien tiene un diálogo nuevo.
  - **Progreso:** el progreso que abre diálogos y los diálogos vistos se leen del guardado del juego de plataformas, solo lectura, hasta el guardado v2 (039).
- **Combate cenital (ticket 032):**
  - **`rpg/fight.rs`, lógica pura:**
    - **Golpes:** combo de 3 en arco hacia donde mira el héroe; el tercero barre más ancho, es más lento y empuja más del doble.
    - **Carga y giro:** mantener atacar después del primer golpe carga; al soltar con la carga lista sale un giro.
    - **Esquiva:** 0.24 s de invulnerabilidad; los primeros 0.1 s son esquiva perfecta (cámara lenta y +20 de tonalli).
    - **Especial:** onda de viento alrededor que cuesta 40 de tonalli; cada golpe acertado recarga 6.
    - **Frenesí:** 8 s con ×1.5 de daño y ×1.2 de velocidad.
    - **Daño:** `base × (1 + fuerza/20) × mult − defensa/2`, mínimo 1.
    - **Estado:** máquina de acciones `Action` (libre, golpe, carga, giro, esquiva, especial, herido).
  - **`rpg/combat.rs` (`impl World`):** entrada de combate, golpes contra los enemigos con su número de golpe (cada golpe daña una sola vez), pausa de impacto, temblor, números flotantes, daño al héroe con esquiva perfecta (`hurt_hero`) y el piloto de pelea (`auto_fight`, `QZ_AUTO=pelea`). También dibuja la estela de los golpes, el giro, la onda del especial, el aura de frenesí y las barras del HUD.
  - **`rpg/foe.rs`:** enemigos con empuje y fricción; el muñeco de práctica (`U` en el mapa) se derriba y se levanta.
- **Enemigos cenitales (ticket 033):**
  - **`rpg/path.rs`:** A* de 8 direcciones sin cortar esquinas, heurística octil y tope de nodos explorados. Recibe una función de paso: a pie se usa `walkable`; los voladores también cruzan agua y abismos.
  - **`rpg/foe.rs`, máquina de estados:**
    - **Ciclo:** vaga → persigue (recto si ve al héroe, si no por A*, cada 0.35 s) → prepara → golpea → se recupera. También pueden quedar aturdidos.
    - **Telegrafía honesta:** al preparar, el enemigo fija una zona (`Telegraph`, círculo o banda) que se dibuja en el suelo y se llena conforme llega el golpe, y se ilumina en rojo. Nunca daña sin haber preparado.
    - **Por tipo:**
      - `s` lancero: estocada en banda.
      - `b` escudo: empujón corto. Bloquea de frente los golpes normales; un golpe fuerte (tercer golpe, giro, especial) le rompe la guardia y lo aturde.
      - `a` arquero: guarda distancia, apunta con una línea y dispara una flecha que los muros detienen.
      - `v` murciélago: vuela sobre agua y abismos y se lanza en picada por la línea marcada.
      - `z` Tzitzimitl: flota lejos y marca un círculo donde estabas; cae una estrella.
    - **Reglas comunes:** los que caminan nunca se meten a un abismo. Una esquiva perfecta deja al atacante aturdido 1.2 s.
    - **Resolución:** el mundo resuelve los golpes y las flechas (`Event`) en `combat.rs`. Los derrotados caen, se desvanecen y suman a `World::kills`.
  - **`rpg/foe_art.rs`:** esqueletos de frente y de espaldas nuevos y de lado los del juego anterior. Al preparar, las cuencas pasan a amarillo. El murciélago y la Tzitzimitl flotan de frente y tienen una espalda nueva.
  - **Revisión de arte:** `QZ_HOJA=enemigos` muestra la hoja de enemigos.
  - **Zona `sala5`:** los cinco enemigos con agua, abismo y estelas.
- **Enemigos por bioma (ticket 034):**
  - **Tipos nuevos:**
    - `p` perro del Apanohuaya: salta al punto marcado.
    - `n` Itztli: rueda de navajas que rueda en línea; defensa 2.
    - `w` remolino de Itzehecayan: sopla una banda ancha y empuja al héroe.
    - `j` jaguar de Teyollocualoyan: se abalanza por una línea larga.
    - `h` Ahuízotl de las aguas negras: nada bajo tierra sin que se le pueda golpear (solo se ven ondas), marca dónde saldrá, muerde y queda expuesto.
  - **Reglas:** los que embisten comparten la lógica de picada (`dash_speed`). `Event::Golpe` lleva el empuje.
  - **`foe::level_enemies(nivel)`:** tabla de enemigos por nivel del Mictlán, con al menos 3 tipos por nivel. La usará el generador de mazmorras (040).
  - **Arte (`foe_art.rs`):**
    - bestias de cuatro patas de frente, de espaldas y de lado (rosetas del jaguar, cola con mano del Ahuízotl);
    - rueda de navajas giratoria;
    - remolino con la máscara de Ehécatl.
  - **Revisión de arte:** `QZ_HOJA=enemigos2` muestra la segunda hoja.
  - **Zona `bestias`:** sala de prueba con los cinco tipos nuevos.
- **Trampas de suelo (ticket 035, `rpg/traps.rs`, lógica pura):**
  - **Tipos:**
    - `^` pinchos: ciclo calma, aviso y activo; las filas van en ola.
    - `&` fumarola: columna de fuego.
    - `>` `<` lanzadardos en el muro: marcan su línea y disparan un dardo.
    - `%` suelo quebradizo: al pisarlo cruje 0.7 s, se hunde 3 s (el tile se vuelve abismo) y se repara.
  - **Reglas:** todas avisan antes de dañar y dañan una vez por activación. El aviso usa la misma marca roja que los enemigos (`mark` en `combat.rs`).
  - **En el mundo:** se crean al entrar a una zona (`World::spawn_traps`). El suelo quebradizo no sirve de punto de reaparición.
  - **Sustituyen** a los peligros verticales de `hazards.rs`, que se retiran junto con el juego de plataformas.
  - **Zona `trampas`:** pasillo de prueba.
- **Estadísticas y niveles (ticket 036, `rpg/stats.rs`):**
  - **Datos:** `assets/datos/progresion.ron` (RON, crate `ron`) da el tope de nivel (30), la curva de experiencia (`round(24 × N^1.55)`) y los atributos base y por nivel.
  - **Atributos:** vida, fuerza, tonalli, defensa y agilidad.
  - **Héroe (`Hero::attrs`):** nivel + equipo (037) + dones de la mazmorra. `recompute()` deriva la vida máxima, la fuerza del daño, la defensa, el tonalli máximo y la velocidad (agilidad).
  - **Experiencia:** cada enemigo da la suya (`foe::Stats::xp`). Subir de nivel cura y llena el tonalli.
  - **Mazmorras:** una zona con `mazmorra: si` cuenta como mazmorra; al entrar a una que no lo es, los dones se pierden.
  - **HUD:** nivel y barra de experiencia bajo las barras de combate.
- **Inventario y equipo (ticket 037, `rpg/inventory.rs`):**
  - **Catálogo:** `assets/datos/objetos.ron` trae piezas de equipo (ranura, set visual, bonos, precio, descripción) y consumibles (efecto: cura, tonalli o ambos).
  - **Ranuras:** 5 (arma, cabeza, capa, pectoral, sandalias). Las tres visibles definen el aspecto del héroe (`Inventory::look`) y el bucle rearma su sprite al cambiar.
  - **Bolsa:** 24 lugares. Los consumibles se apilan hasta 9.
  - **Funciones:** `compare` da la diferencia de atributos contra lo puesto; `equip`, `unequip` y `consume`.
  - **Atajo:** R usa el primer consumible que cura, y el HUD muestra cuál y cuántos quedan.
- **Menús (ticket 038, `rpg/menu.rs`):**
  - **Apertura:** con Esc, I o Tab; el mundo se detiene mientras están abiertos.
  - **Pestañas:**
    - Equipo: 5 ranuras; elegir una pieza muestra la comparación en verde y rojo.
    - Bolsa: usar o equipar, con descripción.
    - Estado: nivel, experiencia y desglose de atributos en nivel, equipo y dones.
    - Opciones: pantalla completa, volver y salir.
  - **Navegación:** lógica pura (`Menu::navigate` → `MenuAction`).
  - **Contraste:** colores con prueba de contraste ≥ 4.5 sobre el panel y sobre la selección.
- **Guardado v2 y muerte híbrida (ticket 039, `rpg/save.rs`):**
  - **Archivos:** 3 ranuras `rpg-1.json`…`rpg-3.json` y `opciones.json` (pantalla completa, última ranura) en el directorio de datos; `QZ_SAVE_DIR` lo cambia.
  - **Robustez:** escritura atómica y respaldo de archivos dañados o de otra versión (`*.json.bak`). Cada campo tiene valor por defecto.
  - **Contenido de `Partida`:** zona y altar de reaparición, nivel, experiencia, vida, tonalli, cacao, bolsa, equipo puesto, banderas de historia, diálogos y avisos vistos, tiempo jugado, muertes, bajas, esquivas perfectas y progreso por mazmorra.
  - **Rompe compatibilidad** (regla 9, VoBo 2026-11-30): el `save.json` del plataformas (v1) se copia a `save.v1.bak` sin borrarse y no se migra. El modo cenital ya no lo lee para los diálogos (`World::refresh_ctx` los saca de la partida).
  - **Altares (`X`):** se ora con E y el altar guarda, cura, llena el tonalli y marca dónde reaparecer. El altar activo se ve encendido y alumbra.
  - **Muerte:** con la vida en 0 sale "Caíste" 1.6 s. Luego se reaparece curado junto al último altar, con nivel, experiencia, equipo e inventario, sin los dones de la mazmorra y con la mitad del cacao sin gastar (P1); la partida se guarda.
  - **Cacao:** cada derrota da la mitad de su experiencia en cacao.
  - **Pantalla de ranuras al entrar al modo cenital:** muestra zona, nivel y tiempo jugado; `QZ_RANURA` la salta y, sin ranura, no se guarda nada.
  - **Zona `arena`:** el patio de armas con 3 muñecos.
- **`rpg/world.rs`:** estado de la escena: zona actual, héroe provisional, cámara, fundido y avisos (cada disparador sale una vez por zona). Dibuja con y-sort, limitado a los bordes del mapa. El terreno 3/4 llega en el 029 y el héroe en 4 direcciones en el 030.

- **Mazmorras (ticket 040):**
  - **`rpg/dungeon.rs`, generador "llave y candado" puro:**
    - **Árbol de salas** en cuadrícula, con semilla (`dungeon_seed(base, nivel, visita)`, otra en cada visita). Tiene 8–14 salas; más en los niveles hondos.
    - **Guardián:** en la sala más lejana.
    - **Candados:** 1, o 2 desde el nivel 4, en el camino al guardián, cada uno con su llave en una sala anterior.
    - **Ciclos:** hasta 2 por región; nunca saltan un candado.
    - **Tipos de sala:** entrada, combate, reto, don, cofre, llave y guardián.
    - **`explore()`:** simula al jugador (en pruebas).
  - **`rpg/rooms.rs`:** cada sala es una zona de 24×15.
    - **Puertas:** de 2 tiles por lado (`A` norte, `B` este, `C` sur, `D` oeste). Los candados son `(` y `)`.
    - **Entrada:** tiene la escalera `E` a Tamoanchan.
    - **Contenido:** enemigos de `foe::level_enemies`, según el tipo de sala; cofre `M` y llave `N`.
    - **Interior:** sale de `rpg/blocks.rs` (bloques por bioma desde el 041).
  - **`rpg/delve.rs` (`impl World`):**
    - **Entrada:** el portal del templo (`salida A: mictlan/E`) lleva al siguiente nivel sin superar.
    - **Zonas:** `load_zone` construye las salas de la mazmorra en curso.
    - **En la sala:** se recogen llaves y cofres (`chest_loot` da equipo que falta o un consumible, más cacao) y se abren candados al llegar con su llave.
    - **Salas limpias:** no vuelven a poblarse.
    - **Guardián:** provisional, élite ×4 de vida y +1 de daño (los guardianes de verdad llegan en el 043). Vencerlo marca el nivel como superado y guarda.
    - **Salida:** salir a Tamoanchan olvida la mazmorra.
  - **Depuración:** `QZ_MAZMORRA=nivel[:sala]`.
- **Bloques y paletas por bioma (ticket 041):**
  - **`rpg/blocks.rs`:** 13 plantillas de sala diseñadas a mano con comodines `L` (líquido), `H` (peligro) y `O` (obstáculo).
    - Cada nivel tiene 6 bloques propios que pintan los comodines con su bioma: sangre y losas que se hunden en el 1; grietas en el 2; pinchos de obsidiana en el 3; selva roja con fumarolas en el 7; aguas oscuras en el 8; etc.
    - El nivel 6 suma lanzadardos en los muros.
    - Los retos usan bloques con peligros. La entrada, el don y el guardián usan salas abiertas y sin trampas.
  - **`ground::look("mictlanN")`:** paleta de cada nivel tomada de los biomas del rediseño. El 8 casi no tiene luz y el aura del héroe crece ahí.

- **Dones y Códices cenitales (ticket 042):**
  - **`rpg/gifts.rs`:** reutiliza el catálogo y los enganches de `boons.rs` y `codex.rs` y da a cada uno su estado y su texto cenital (Coatlicue pasa a la carga y la defensa). También arma la oferta de un dios y la dibuja.
  - **`rpg/gift_fx.rs`:** aplica los efectos al mundo: rayos, cadenas, mojado, quemaduras, explosiones, vendaval y cortes de la esquiva, escudo, renacer, Xiuhcóatl, remolino, lluvia de fuego, giro cargado y Códices.
  - **`Hero::gifts`:** dura la visita a la mazmorra.
  - **Dónde se obtienen:** la ofrenda `Q` de la sala de don abre la oferta; superar un reto da un Códice, y a veces lo da un cofre.

- **Guardianes (ticket 043):**
  - **`rpg/guardian.rs`, puro:** patrón de ataques por guardián y fase.
    - **Ataques:** salto, embestida, zarpazo, onda de choque en anillo, rocas que caen, navajas en cruz o estrella, ráfaga, emerger e invocar.
    - **Fase 2:** a la mitad de la vida, con patrón más agresivo, preparaciones ×0.72 y una invocación.
    - **Versión de repaso:** sin presentación y con 70% de vida.
  - **Telegrafía:** `Telegraph` suma `Anillo`, `Cruz` y `Rocas`, que `combat::mark` dibuja.
  - **`foe.rs`:** los guardianes son `FoeKind` propios (`R` `S` `V` `W` `Z` `I` en el mapa) con `Foe::boss`. `update_guardian` ejecuta el patrón; el `Event::Invoca` pone enemigos alrededor.
  - **Los 6 guardianes:**
    - nivel 1, Itzcuintli del río;
    - nivel 2, Tepetl, el cerro que choca (gólem de arte propio);
    - nivel 4, Itzehécatl, viento de navajas;
    - nivel 5, Pantecatl, el abanderado (bloquea como el escudo);
    - nivel 7, Océlotl, devorador de corazones;
    - nivel 8, Ahuízotl mayor (emerge de la tierra).
  - **Niveles 3, 6 y 9:** son los jefes mayores (044).
  - **Arte:** los guardianes reutilizan el de su especie, más grande y teñido (`FoeKind::art`).
  - **HUD:** presentación del guardián al entrar y barra de vida arriba al centro, que cambia de color en fase 2.

- **Jefes mayores (ticket 044):**
  - **Quiénes:** Tezcatlipoca (nivel 3, `!`), Itzpapálotl (6, `$`) y Mictlantecuhtli (9, `*`), sobre el marco de los guardianes.
  - **Fases:** tienen **tercera fase** a la cuarta parte de su vida (`Boss::phase3`, `guardian::is_major`). Las preparaciones bajan a ×1, ×0.72 y ×0.6, y pueden invocar una vez por fase.
  - **Tezcatlipoca:** desaparece en su espejo humeante y reaparece junto al héroe (`Emergen`), lanza navajas de obsidiana y llama a un jaguar.
  - **Itzpapálotl:** vuela, hace llover plumas de obsidiana, pica y llama tzitzimime.
  - **Mictlantecuhtli:** ondas de muerte, huesos que caen y su ejército.
  - **Arte:** las figuras grandes del juego anterior (`sprites::boss_canvas`, `itzpapalotl_canvas` y `mictlantecuhtli_canvas`), con un aura de su color.
  - **Sala sellada:** las puertas se cierran con sellos de obsidiana mientras viva el guardián o el jefe (`World::sealed`).

- **Grupo e IA de compañeros (ticket 045, `rpg/party.rs`):**
  - **`Party`:** reclutados y hasta 2 activos.
  - **`Ally`:** máquina de pensamiento (`Mind`) según la orden (`Order`):
    - seguir en formación detrás del líder;
    - atacar al enemigo más cercano al líder;
    - defender lo que se acerque al líder;
    - mantener distancia.
  - **Movimiento:** recto si hay línea libre; si no, A* cada 0.25 s.
  - **Atascos:** si un compañero quiere moverse y no avanza durante 2 s, o queda a más de 220 px, aparece junto al líder.
  - **Caídos:** quedan en el suelo y se levantan con 30% de vida al terminar el combate.
  - **En el mundo (`combat::update_allies`):**
    - sus golpes dañan a los enemigos;
    - las zonas de golpe enemigas también los dañan;
    - la tecla G cambia la orden de los activos;
    - ganan la misma experiencia que el héroe.
  - **Xólotl:** acompaña desde el principio y deja su lugar en la aldea. A un compañero se le habla con E.
  - **Guardado:** el grupo va en `Partida::grupo`.
- **Reglas que salieron de las pruebas del grupo:**
  - Atacar solo abre diálogos en calma (sin enemigos vivos).
  - Las salidas solo se cruzan caminando a propósito: un empujón no saca de la sala.
  - El piloto de pelea evita las salidas.

- **Cambio de líder, caída y HUD de grupo (ticket 046):**
  - **Mando (`World::leader`):** `None` es Quetzalcóatl; `Some(i)` es el compañero `i`. Q pasa el mando al siguiente en pie (`switch_leader`).
  - **Con un compañero al mando:**
    - la entrada lo mueve a él (`Ally::control`) y la cámara lo sigue (`leader_center`);
    - Quetzalcóatl usa su propia IA (`hero_follow_input`): pelea con el piloto si hay enemigos cerca y, si no, sigue al líder por A* sin pisar salidas;
    - el compañero al mando también cruza las salidas.
  - **Caída:**
    - si Quetzalcóatl se queda sin vida y hay un compañero en pie, queda caído (`hero_down`) y el mando pasa a ese compañero;
    - si cae el compañero al mando, el mando vuelve a Quetzalcóatl o a otro en pie;
    - la derrota solo llega con todo el grupo caído;
    - al terminar el combate (sin enemigos a menos de 140 px del líder), todos se levantan con 30% de vida.
  - **Enemigos:** cada uno va por el miembro en pie más cercano. Las flechas también alcanzan a los compañeros.
  - **HUD de grupo:** abajo a la izquierda, con nombre, vida o "caído" y una marca `>` en quien lleva el mando. Hay además un triángulo dorado sobre el compañero al mando.
  - **Variables de depuración:** `QZ_LIDER=1` y `QZ_CAIDO=1`.

- **Compañeros (ticket 047):**
  - **Datos:** `assets/datos/companeros.ron` (`party::datos`) guarda vida, daño, crecimiento, alcance, velocidad y habilidades de los cuatro compañeros. `Ally::recompute` y `Ally::damage` los aplican según el nivel.
  - **Habilidades (`party::Skill`):** las usa la IA sola. Las de ataque, solo mientras pelea; la curación, siempre.
    - Xólotl: aullido que aturde.
    - Cihuacóatl: curación del más herido y molienda de huesos en área.
    - Guerrero águila: dardo de átlatl de lejos, lluvia de tres dardos y grito de guerra.
    - Mictecacíhuatl: maldición (recibe +50% de daño) y abrazo de la muerte, que daña y la cura.
  - **Efectos en el mundo:** la IA devuelve `AllyEvent` y `World::apply_ally_event` los aplica:
    - los dardos son proyectiles del grupo;
    - la maldición queda en el enemigo (`Foe::curse`, anillo morado);
    - el grito suma daño al héroe y a los compañeros (`war_cry_mult`).
  - **Progresión:** los compañeros activos ganan toda la experiencia; los que esperan, `xp_inactivos` (40%).
  - **Orden "seguir":** el compañero sigue al líder y se defiende de lo que tenga a menos de 36 px.
  - **Arte (`rpg/ally_art.rs`):** una figura procedural con frente, espaldas y lado, vestida según el personaje. Tiene 2 cuadros de reposo, 4 de paso y el golpe. Xólotl conserva su arte de lado.
  - **Retratos 64×64:** `ally_art::portraits`, en la caja de diálogo.
  - **Depuración:** `QZ_GRUPO=cihuacoatl,aguila` recluta y lleva; `QZ_HOJA=companeros` muestra la hoja de arte; `QZ_MENU=grupo` abre la pestaña Grupo.
- **Puertas selladas:** la puerta de una sala sellada empuja al héroe una casilla hacia dentro. Las salidas nunca cuentan como punto seguro (hallazgo del 047: el héroe podía quedar atrapado en la puerta).

- **Motor de guion (ticket 048, `rpg/script.rs`):** el guion vive en `assets/historia/` (`actores.ron` y un archivo de diálogos por parte de la historia, hoy `tamoanchan.ron`).
  - **Formato:**
    - un diálogo tiene actor, condiciones (`si`) y nodos;
    - un nodo tiene líneas, opciones, efectos y el nodo que sigue (`sigue`);
    - una opción tiene texto, condiciones, efectos, el nodo al que lleva (`va`) y si `recuerda`, que muestra "<actor> recordará esto.".
  - **Condiciones:** banderas (al menos, igual, sin), diálogo visto o no, visitas, muertes, profundidad, victorias y compañero activo.
  - **Efectos:** poner o sumar bandera, dar objeto, cacao y reclutar.
  - **En el juego:** `script::pick` elige el primer diálogo nuevo del actor. `Conv` lleva la conversación: avanza líneas, muestra opciones (arriba/abajo, E elige) y devuelve los efectos que `World::apply_effects` aplica. Los diálogos vistos y las banderas se guardan.
  - **Validador (prueba `the_whole_script_is_valid`):** comprueba que:
    - actores, nodos, diálogos, objetos y compañeros referidos existen;
    - toda bandera que se lee se escribe en el guion o en el código (`ENGINE_FLAGS`, p. ej. `codices_hallados`, que escribe `delve.rs`);
    - todo nodo es alcanzable;
    - todo texto tiene sus glifos.
  - **Plataformas:** el juego de plataformas sigue usando `src/dialogue.rs` hasta que se retire.

- **Motor de escenas (ticket 049, `rpg/scene.rs`):** las escenas viven en `assets/historia/escenas.ron`.
  - **Formato:** disparador, condiciones, si se repite, actores con su tile inicial y comandos.
  - **Disparadores:** `Inicio` (aventura nueva), `EntrarZona`, `Hablar` (va antes que el diálogo del actor), `Superar(nivel)` (la primera vez) o solo el efecto `Escena` del guion.
  - **Intérprete puro (`Run`):**
    - `Mirar`, `Sonido` y `Efectos` son instantáneos;
    - `Mover`, `Esperar`, `Camara`, `CamaraHeroe` y `Fundido` interpolan durante sus segundos;
    - `Decir` escribe el texto a 40 caracteres por segundo y espera a E;
    - Z sostenida acelera ×3;
    - X salta una escena ya vista (`skip` aplica el estado final de cada comando, el mismo que verla).
  - **En el mundo:**
    - el héroe sigue a su actor (`quetzalcoatl`);
    - los actores de la escena sustituyen a los del mapa mientras corre;
    - la cámara va a donde diga la escena;
    - el HUD cambia a franjas de cine, caja de diálogo con retrato y fundido;
    - los efectos se aplican al momento;
    - los sonidos se juntan en `World::scene_sounds` (los tocará el 056);
    - las escenas vistas se guardan (`Partida::escenas_vistas`).
  - **Depuración:** `QZ_ESCENA=id`, `QZ_ESCENA_VISTA=1` y `QZ_AVANZA=n`.

- **Misiones y diario (ticket 050, `rpg/quests.rs`):** las misiones son máquinas de estados en `assets/historia/misiones.ron`.
  - **Formato:**
    - una misión tiene nombre, quién la da, dónde, si es secundaria, sus pasos y la recompensa;
    - un paso tiene su objetivo y salidas;
    - una salida tiene condiciones, el paso al que lleva (sin él, la misión se cumple), una rama y sus efectos.
  - **Abrir y avanzar:** se abren con el efecto `Mision(id)` del guion. `quests::advance` (pura) toma en cada cuadro la primera salida que se cumple. Con rama, las otras salidas del paso quedan cerradas.
  - **Guion:**
    - condiciones nuevas: `Superado`, `EnZona`, `Tiene`, `Mision`, `MisionHecha`, `SinMision`, `Cacao`;
    - efectos nuevos: `Mision`, `Xp`, `Quita`.
  - **Diario:** pestaña del menú, con las abiertas (objetivo actual, quién y dónde) y las cumplidas (rama elegida).
  - **Guardado:** el estado (paso, rama, terminada) va en `Partida::misiones`.
  - **Validador:** pasos que existen y se alcanzan, misión que se cumple y que alguien abre, banderas escritas, objetos, zonas y glifos.
  - **Depuración:** `QZ_MISIONES` y `QZ_MENU=diario`.

- **Acto 1 (ticket 051):** contenido en `assets/historia/acto1.ron`, `escenas.ron` y `misiones.ron` (misión principal `camino`). Hay dos regiones de superficie nuevas: `tollan` y `tlalocan`, con biomas propios en `ground::look`. El resumen para revisión está en `docs/historia/acto1.md`.
  - **Presencia por zona:** los mapas declaran `presencia <letra>: [condiciones]` y `World::npc_here` las evalúa. Así Cihuacóatl deja Tamoanchan mientras está en Tlalocan, y los primeros humanos esperan a `habitantes`.
  - **Escenas nuevas:**
    - disparador `Pisar(zona, n)`: al pisar el disparador n;
    - comando `Dialogo(id)`: abre un diálogo con opciones dentro de la escena y espera a que termine; esas escenas no se repiten.
  - **Retratos de los jefes** (Tezcatlipoca, Mictlantecuhtli, Itzpapálotl): su arte de frente, sin ampliar.
  - **Prueba de punta a punta (`story_tests.rs`):** un piloto en modo dios juega el acto con dos combinaciones de decisiones (escenas, diálogos, misiones y los tres guardianes) y comprueba sus consecuencias.

- **Acto 2 (ticket 052):**
  - **Contenido:** `assets/historia/acto2.ron`, escenas del acto y misión `quinto_sol`, que abre la misión del acto 1 al cumplirse.
  - **Región y bioma:** `teotihuacan`.
  - **Guerrero águila:** habitante con la letra `g`, que sale de su arte de compañero.
  - **Condición nueva:** `ZonaLimpia(zona)`, sin enemigos vivos en la zona.
  - **Validador de misiones:** cuenta como "abierta" una misión que abren diálogos, escenas u otras misiones.
  - **Prueba de punta a punta:** `story_tests::act_two_plays_from_start_to_end_and_each_decision_has_consequences`.
  - **Revisión:** resumen en `docs/historia/acto2.md`.

- **Acto 3 y finales (ticket 053):**
  - **Contenido:** `assets/historia/acto3.ron`, escenas del acto (Mictecacíhuatl, el caracol y los 3 finales) y misión `huesos`. Las escenas del acto las abren los pasos de la misión con el efecto `Escena`, así que corren aunque el nivel se hubiera superado antes.
  - **Finales (`rpg/endings.rs`):** `ending(banderas)` suma las decisiones de los tres actos y elige uno de 3 finales.
    - El efecto `Final` lo guarda en la bandera `final`.
    - La escena final se elige por esa bandera al volver a Tamoanchan.
    - El menú de Estado muestra el final alcanzado.
  - **Prueba de punta a punta:** `story_tests::the_whole_story_reaches_each_of_the_three_endings` juega los tres actos tres veces, una por final.
  - **Revisión:** resumen en `docs/historia/acto3.md`.
  - **Depuración:** `QZ_BANDERAS=clave:valor,...`.

- **Misiones secundarias (ticket 054):** 17 secundarias, 7 con ramas, en `misiones.ron` y `secundarias.ron`. Resumen en `docs/historia/secundarias.md`.
  - **Habitantes nuevos:** `q` (viejo tolteca), `l` (tlaloque) e `y` (sacerdote del fuego). Usan la figura del macehual con tinte (`npc_art::tint_of`) y tienen retrato.
  - **Pruebas:**
    - `there_are_15_to_20_side_quests_and_at_least_5_branch`;
    - `every_side_quest_can_be_completed_by_every_branch`: un guion de prueba por misión y por rama.
  - **Semilla fija:** las pruebas de historia fijan `semilla`. Sin ella, las mazmorras salen del reloj (`miniquad_time`) y la prueba deja de ser reproducible.

- **Tianguis, artesano y economía (ticket 055):**
  - **Reglas puras (`rpg/economy.rs`), cada una con sus pruebas de precios y límites:**
    - comprar lo que el tianguis vende en el acto actual (`objetos.ron`, lista `tianguis`);
    - vender a la mitad del precio (lo puesto y el equipo inicial no se venden);
    - mejorar una pieza hasta el nivel 3 por `25 × (n+1)` de cacao y `n+1` piezas del material de su ranura (obsidiana, pluma o jade);
    - lo que suma cada nivel está en `inventory::upgrade_bonus`.
  - **Pantalla (`rpg/shop.rs`):**
    - el tianguis tiene pestañas Comprar y Vender; el artesano, la lista de equipo con su nivel y costo;
    - la abre el efecto del guion `Tienda`;
    - `World::shop_action` aplica lo decidido.
  - **Materiales:** van en `objetos.ron`, se apilan y salen de los cofres (40% cuando no sale equipo).
  - **Guardado:** las mejoras van en `Partida::mejoras`, por id de pieza.
  - **Tamoanchan crece:** los mapas declaran obras (`obra x,y anchoxalto CELDA: [condiciones]`). `World::apply_works` las levanta al cargar la zona, también al cargar una partida. Hoy son el taller del artesano en el acto 2 y casas para la gente nueva según `habitantes`.
  - **Habitantes nuevos:** el pochteca del tianguis (`r`, desde el principio) y el artesano de obsidiana (`i`, desde el acto 2).

- **Audio por región y jefe (ticket 056):**
  - **`rpg/music.rs` (puro):**
    - 11 temas procedurales: Tamoanchan, Tollan, Tlalocan, Teotihuacan, tres para la hondura del Mictlán (niveles 1–3, 4–6 y 7–9), guardianes, Tezcatlipoca, Itzpapálotl y Mictlantecuhtli;
    - cada uno con escala pentatónica, tempo, instrumento principal (flauta, ocarina o marimba), caracol, huéhuetl, teponaztli y ayoyotes;
    - `theme_for(zona)` asigna el tema;
    - `Mixer` hace el fundido cruzado de 1.2 s (los volúmenes suman 1: sin silencio al cambiar de zona);
    - 13 efectos, incluidos los cuatro que piden las escenas.
  - **`rpg/sound.rs`:** sintetiza todo al arrancar (unos 0.1 s), lo toca con macroquad y aplica los volúmenes del fundido.
  - **Silencio:** M; se guarda en las opciones (`silencio`).
  - **Efectos:** `World::update` compara el antes y el después de cada cuadro (golpe dado, daño recibido, esquiva, perfecta, nivel, rugido de jefe, altar, objeto) y deja los efectos en `World::sfx`. Así la lógica de combate no sabe de sonido.
  - **Capturas:** con `QZ_SHOT` no se carga el audio.

- **Mazmorra del día (ticket 057, decisión P2):**
  - **Entrada:** el tonalpouhqui (`k`, en Tamoanchan) la ofrece desde el acto 2 con el efecto `Tonalli`.
  - **La mazmorra:** `delve::daily_dungeon(jdn)` la genera solo con la fecha (`calendar::daily_seed`), así que el mismo día es la misma para todos. El nivel (`daily_level`) recorre los 9 según el día.
  - **Sin efecto en la historia:**
    - no cuenta visitas;
    - al vencer al guardián no se marca el nivel como superado ni hay escena;
    - las misiones no avanzan mientras se está dentro (`World::in_daily`).
  - **Récord local por fecha (`World::tonalli`, guardado en `Partida::mazmorra_del_dia`):** intentos y mejor tiempo. Sale en la pestaña Estado.

## Estado y lo que sigue

- **Tickets:** del 026 al 057 están cerrados. El 058 (balance y documentación) espera el playtest y la revisión del PO.
- **Pendientes:** lo que queda por revisar o decidir está en [`PENDIENTES.md`](PENDIENTES.md).
  - La duración medida frente a la meta de 8–12 h.
  - Los textos en borrador.
  - El audio sin escuchar.
  - Retirar el código del plataformas.

## Anexo: el juego de plataformas (`v-plataformas`)

Lo que sigue describe el juego anterior, congelado en la etiqueta git `v-plataformas` y todavía en el código
(`QZ_JUEGO=plataformas`). La definición previa es [`roguelite-mictlan.md`](definiciones/roguelite-mictlan.md).

### Flujo general (máquina de estados)

`flow.rs` define las escenas y una función pura `transition(escena, evento)`:

```
Título --Prologo (1.ª vez)--> Partida(prólogo) --FinPrologo / P--> Tamoanchan
Título --Comenzar--> Tamoanchan --EntrarPortal--> Partida --Murio/Vencio--> Resumen --Continuar--> Tamoanchan
Tamoanchan --Salir--> Título
```

`Game::go(evento)` aplica la transición y sus efectos: entrar a Partida crea una partida nueva (`new_run`, semilla fresca);
entrar a Resumen arma el `RunSummary` y lo suma a las estadísticas permanentes; volver del Resumen a Tamoanchan guarda a disco. Morir o ganar **termina la partida** (ya no se reaparece en el último altar).
Dentro de Partida, `State` (jugando / menú / cayendo) es la sub-escena.

### El descenso (salas y puertas)

- `rooms.rs` (puro, sin gráficos): cada nivel del Mictlán (1–9) tiene 5–7 salas (`level_rooms`); la última es de
  **paso** (santuario cerrado con altar + puerta al siguiente nivel) o de **jefe** en los niveles 3, 6 y 9.
- **Formas de sala (ticket 009)**: cada sala de combate tiene una `Shape` según el tema del nivel (`level_shapes`):
  - **Pasillo** de cueva: bloques de 12×12 a mano con techo y estalactitas; en los niveles de río (1 y 8) los fosos son agua.
  - **Arena** cerrada de 22–28 tiles (1–2 pantallas): paredes, techo, escalones y dos pisos de plataformas.
  - **Descenso** vertical de 20 tiles de ancho y 27–35 de alto: cornisas con huecos que zigzaguean hasta una cámara al
    fondo. La emboscada solo empieza al llegar ahí (`AmbushDef::y0`).
- `reachable` (puro) modela el moveset de forma conservadora: caminar, caer, bajar de plataformas y saltar 2 de alto y
  3 de largo. Al generar, una sala sin camino a sus puertas o a sus enemigos se descarta y se reintenta; las pruebas lo
  comprueban con 1000 semillas en todos los niveles.
- **Peligros** (`rooms::hazards` los coloca, `hazards.rs` los anima): corriente del río (1; Xólotl ayuda a cruzar),
  cerros que chocan (2), navajas de obsidiana (3), ráfagas de viento con navajas (4), estandartes que protegen a los
  enemigos y se rompen a golpes (5), lluvia de flechas sobre tu posición (6), robo de corazones al recibir daño (7),
  oscuridad con luz alrededor del jugador (8) y respiraderos de humo (9). Todos avisan antes de dañar, dañan también a
  los enemigos y se apagan al despejar la sala.
- **Biomas** (`biomes.rs`): paleta, tiles, plataformas, decoraciones y fondo de cada nivel, generados al arrancar como
  zonas 4..=12 de `Scenery` (las 0–3 quedan para el prólogo).
- Todo sale de `room_seed(semilla, nivel, sala)`: la misma semilla da las mismas salas, oleadas y recompensas
  ofrecidas, sin importar qué puertas se elijan.
- `descent.rs`: `load_room` carga la sala (el jugador conserva vida, equipo y habilidades), la sala de combate usa el
  motor de **emboscadas** (muros = bordes de la sala, oleadas por nivel), `room_cleared` entrega la recompensa elegida en
  la puerta anterior y abre las puertas, `update_doors` cruza a la siguiente sala o nivel. Vencer al jefe del nivel 9 gana la partida.
- Recompensas (`Reward`): bendición de un dios, pacto (desde el nivel 2), equipo, pluma, cacao (curación) y huesos.
  La primera sala de cada nivel siempre da una bendición. Códices en el ticket 005.

### Bendiciones (boons.rs, choice.rs)

- Catálogo de datos (`CATALOG`, 31 bendiciones) con rareza (común/rara/épica/legendaria = x1, x1.5, x2, x3).
  Ehécatl gobierna la esquiva, Tláloc el ataque básico (rayos, mojar), Xiuhtecuhtli el especial y el fuego, Coatlicue el
  lanzador/clavado y la defensa; Tezcatlipoca ofrece pactos con maldición; 4 bendiciones duales requieren dos dioses.
- `Build` (en `Game`) guarda las de la partida. El combate consulta **puntos de enganche puros**: `on_hit`, `on_dodge`,
  `on_kill`, `on_hurt`, `on_launch`, `on_slam`, más `stat_mods` (que entra en `compute_stats`) y `can_heal` (toda curación
  pasa por `Game::heal`, que respeta la maldición "Sin curación").
- Ciertas bendiciones conceden habilidades (`Ability`, consultadas con `Game::power`): Ráfaga, Torbellino, Serpiente de
  fuego, Combustión, Fuego Nuevo, Sangre preciosa, Renacer. El árbol de habilidades y la XP se retiraron (ticket 006).

### Migración del ticket 006

- **Armas sagradas:** el arma (Macuahuitl, Bastón de Ehécatl, Xiuhcóatl, Lanza de Jade) se elige en Tamoanchan y define
  el combate; `compute_stats` solo mira el arma y las bendiciones.
- **Atavíos:** cabeza y capa son cosméticos; el penacho toma el color del dios dominante durante la partida
  (`PlayerCache` indexa por arma, cabeza, capa y dios).
- **Economía:** cada baja da huesos (multiplicados por el combo); la pluma de quetzal mejora la rareza de una bendición.
- **Prólogo** (`level::build_prologue`): selva y templo del nivel lineal, 7 letreros de tutorial, una emboscada y una
  puerta a Tamoanchan. Se juega una vez (`desbloqueos: "prologo"`), se salta con P.
- Puertas con recompensa `Bendicion(dios)` o `Pacto` → orbe → `choice.rs` pausa el juego y ofrece 3 opciones (2 en los
  pactos, que se pueden rechazar). Las ofertas son deterministas por semilla, sala y bendiciones ya tomadas.

### Códices (codex.rs)

13 reliquias que cambian **una regla** (no un número): Espejo (duplica la próxima bendición tras esquiva perfecta),
Serpiente (el remate lanza), Jaguar (el combo sobrevive al daño, curas la mitad), Lluvia (rayo al morir un enemigo),
Viento (esquiva aérea ilimitada con costo de energía), Fuego Nuevo (cada baja alarga el frenesí), Obsidiana (cada 5.º
golpe es crítico), Colibrí (ráfaga hacia abajo en saltos aéreos), Luna (doble daño a aturdidos en el aire), Maíz (+1 vida
máxima por sala sin daño, tope +3), Huesos (el cacao se vuelve huesos y valen el doble), Sol (recompensa doble si despejas
en < 30 s), Ehécatl (cuchillas de viento con cualquier arma). Cada regla es una función pura de `Codices` con su prueba.

### Tamoanchan (village.rs, dialogue.rs, refuge.rs)

- `village.rs` (puro): 9 habitantes que cuestan huesos y abren **opciones horizontales**: armas sagradas (Bastón,
  Xiuhcóatl, Lanza), atavíos por set, más Códices, siempre 3 puertas, más duales. Único poder permanente con tope:
  +1 vida (Ticitl) y +1 revivir de Xólotl (ticket 008). `bones_kept`: al caer se conserva la mitad (redondeo hacia arriba),
  al ganar todo (decisión P2).
- `dialogue.rs` (puro): 19 diálogos de Cihuacóatl, Xólotl, el eco de Ehécatl y los primeros humanos, con condiciones
  (partidas, muertes, nivel alcanzado, victorias, habitantes, Códices); `pick` da el primero no visto o repite el último.
  `death_taunt` da la burla de Mictlantecuhtli según el nivel. **Narrativa en borrador** (decisión P8).
- `refuge.rs`: pantalla de Tamoanchan con la aldea dibujada (templo, una casa por habitante, fogata, milpa, mercado)
  y menú Descender / Crear habitantes / Hablar / Arma y atavíos (solo lo desbloqueado).

### Xólotl (xolotl.rs)

Compañero automático con una tecla de orden (decisión P5). Cada cuadro, `update_xolotl` (llamado desde `update_play`
después de los enemigos) decide su tarea: **Seguir** (a un lado del jugador; si se queda a más de 230 px o cae, reaparece
junto a él), **Traer** (cacao o huesos a menos de 110 px: los acerca al jugador) o **Atacar** (muerde con 1 + daño/2 a los
enemigos aturdidos, manteniendo el malabar). La orden **Q** marca al enemigo más cercano al frente (`pick_target`, pura y
probada) o, si no hay, un objeto. Física con `move_body`: salta paredes, huecos y desniveles.
Revivir: en `apply_hurt`, si el jugador muere y no hay Renacer, `xolotl_revive` gasta una revivición del nivel
(`Xolotl::reset_level(1 + aldea)` al cargar un nivel nuevo; el criador de xolos da +1, topado). No actúa en el prólogo.

### Jefes (boss.rs)

- `BossKind::for_depth`: Tezcatlipoca (3), Itzpapálotl (6), Mictlantecuhtli (9). `phase` (puro) da la fase por vida:
  Tezcatlipoca se vuelve **Itztlacoliuhqui** a la mitad (pilares de obsidiana helada); Itzpapálotl vuela, se lanza en
  picada con mira visible y queda expuesta al aterrizar, y en su 2.ª fase hace llover navajas e invoca tzitzimime;
  Mictlantecuhtli tiene 3 fases: al 60 % **la trampa** esparce 5 huesos sagrados (`PickK::Sacred`) y es inmune hasta
  recuperarlos (Xólotl también los trae); después pelea enfurecido.
- Todo ataque tiene preparación (`windup` ≥ 0.5 s, "!" sobre el jefe) y los de área marcan el suelo antes (`Mark`:
  aviso 0.85 s, daño 0.45 s, una vez por marca).

### Tonalli del día y Cinco Soles (calendar.rs)

- Tonalpohualli desde el día juliano con la correlación **GMT 584283** (probada: 21-dic-2012 = 4 Xóchitl; caída de
  Tenochtitlan, 13-ago-1521 juliano = 1 Cóatl). El día cuenta en hora del centro de México (UTC−6).
- **Tonalli del día** (Tamoanchan → "Tonalli del día"): semilla `daily_seed(día)` igual para todos, Sol 1 y el
  modificador del signo (20, uno por signo: `DayMod`). **Sin mejoras de la aldea** (`Game::run_village` →
  `Village::for_run`): ni 3 puertas, ni más Códices o duales, ni vida o revivir extra, y arma y atavíos de Quetzal. El primer intento del día es el **oficial**; el resumen muestra la
  línea para compartir y la copia con C. Récords en `save.diario`.
- **Cinco Soles**: tras ganar en el Sol n se abre el n+1 (`max_sun`). Se acumulan: 2 Jaguar (enemigos atacan 40 % más
  seguido), 3 Viento (ráfagas en todas las salas), 4 Lluvia de fuego (meteoros), 5 Agua (inundaciones). El Sol se ve en
  el HUD y en el resumen.
- Los peligros extra llegan a `rooms::build_room` por `RoomOpts` (viento, flechas, navajas, agua, inundación, meteoros,
  enemigos extra), así la semilla del día da las mismas salas a todos.

### Aleatoriedad

- `rng.rs`: PCG32 con semilla. Las salas, oleadas y recompensas ofrecidas salen de semillas derivadas
  (`rooms::room_seed`); el botín de cacao y la pieza de equipo concreta usan `self.run.rng`.
- Efectos visuales y variaciones de IA siguen usando `macroquad::rand`.

### Cómo fluye un frame

1. `main.rs` crea el `Game`, lee las escenas de depuración y llama cada frame a `update(dt)` y `draw()`.
2. `update` despacha según la escena. En Partida: jugador → enemigos → jefe → proyectiles → combate → objetos →
   daño recibido → combo → emboscadas → efectos → cámara (`run.rs::update_play`).
3. `draw` pinta en un render target de 768×432 (lógica en 384×216, 2 píxeles de arte por unidad; ticket 015) y lo escala a la ventana con `fit_scale`: entero si casi la llena, fraccionario si la escala entera dejaría mucho borde (la ventana por defecto de 1280×720). La cámara pasa por `run::clamp_cam`: centra las salas angostas y alinea al piso las bajas (las salas miden 12 bloques = 192 px, menos que los 216 de la vista).

4. **Luz (ticket 017, `light.rs`):**
   - **Acumulación:** tras dibujar el mundo, `gather_lights` junta las luces del cuadro (aura de Quetzalcóatl, proyectiles y recompensas). `LightMap::render` las suma en un render target de 384×216, que parte del color ambiente del bioma.
   - **Composición:** `composite` lo multiplica sobre la escena al doble (`2 × escena × luz`). El ambiente gris 0.5 es neutro; más oscuro apaga la escena y las luces la aclaran hasta el doble.
   - **Nivel 8:** las Aguas oscuras usan un ambiente casi negro en lugar de la antigua textura `darkness`.
   - **Shaders:** son dos materiales GLSL mínimos, uno aditivo y otro multiplicativo.

### Kit de estilo (ticket 017, `canvas.rs`)

Primitivas para el rediseño visual (`docs/definiciones/rediseno-visual.md`, D3):

- `Ramp6`: rampa de 6 tonos (contorno, oscuro, sombra, medio, luz, brillo) con sombras frías y luces cálidas. `shade6` elige el tono según la normal.
- `outline_lit`: contorno casi negro abajo y a la derecha, con algo de color arriba y a la izquierda.
- `rim`: brillo de borde.
- `grain`: textura de material (roca, hueso, obsidiana).

Las consumen los tickets 018–024 conforme se migra el arte.

### Guerrero serpiente (ticket 022, `sprites.rs`)

Quetzalcóatl ya no tiene cara humana: `serpent_face` dibuja una cabeza de serpiente emplumada con hocico, mandíbula con colmillos, ojo de pupila rasgada y escamas. El color sale del set de la cabeza, y Jade, Ehécatl y Xiuhcóatl agregan sus propios adornos.

- **Tocado:** `crown` pone una diadema con medallón, o el sombrero cónico en el set de Ehécatl.
- **Piel:** brazos y piernas usan `serpent_skin`, una piel de escamas verde azulada. Los guerreros jaguar y águila enemigos conservan `hair_and_face` y `serpent_helm`.
- **Acabado:** `outline_lit` y brillo de borde.
- **Muerte:** al morir cae de espaldas y se apaga (`render::death_fall`).
- **Depuración:** `QZ_EQUIP=quetzal|viento|fuego|jade` viste las 3 ranuras con un set.

### Terreno horneado (ticket 018, `terrain.rs`)

**Cuándo se hornea:** el terreno sólido ya no se dibuja bloque a bloque. Cuando cambia de nivel (`Level::serial`), `Game::ensure_terrain` hornea la sala en texturas de 16 bloques de ancho; tarda 14–43 ms por sala, solo en el cambio.

**Qué hace el horno:**
- **Forma:** reduce la máscara de 8 vecinos a uno de los 47 casos ("blob"), redondea las esquinas exteriores, rellena las interiores y hace irregulares los bordes expuestos. Arriba casi plano, porque ahí se camina.
- **Roca:** la pinta en coordenadas de mundo, así no se ve la rejilla. Estilos: natural con estratos y grietas, sillares labrados u obsidiana facetada.
- **Superficie:** pega la costra de cada bioma, con variantes que no se repiten seguidas.
- **Salientes:** cuelgan de los techos estalactitas, raíces, huesos, astillas o goteo, según el bioma.
- **Acabado:** pasa `outline_lit` y brillo de borde.

**Lo que no cambia:**
- La colisión: todo es dibujo.
- Los muros temporales (emboscadas, puerta del jefe) no se hornean y se pintan con los bloques de siempre encima.

**Paralaje:** cada bioma tiene cielo, lejano, intermedio (pilares, agujas o peñascos) y cercano, más un primer plano semitransparente que se mueve más rápido que el mundo (`Scenery::draw_fg`).

### Módulos

| Módulo | Responsabilidad |
|---|---|
| `flow.rs` | Escenas y transiciones de alto nivel |
| `rng.rs` | RNG con semilla (PCG32) |
| `meta.rs` | Guardado persistente JSON versionado (ver `BASE_DE_DATOS.md`) |
| `rooms.rs` | Generador de salas (formas, puertas, oleadas y peligros) por semilla; puro, con pruebas de alcanzabilidad |
| `biomes.rs` | Arte de los 9 biomas del Mictlán |
| `hazards.rs` | Peligros de cada nivel en tiempo de juego |
| `boss.rs` | Los tres jefes: fases, avisos y marcas de área |
| `calendar.rs` | Tonalpohualli, Tonalli del día y Cinco Soles |
| `descent.rs` | Cargar/despejar salas, recompensas y puertas |
| `boons.rs` | Catálogo de bendiciones/pactos y puntos de enganche puros |
| `choice.rs` | Pantalla de elección de bendición o pacto |
| `codex.rs` | Códices: reglas puras que el juego consulta |
| `village.rs` / `dialogue.rs` / `refuge.rs` | Aldea, diálogos y pantalla de Tamoanchan |
| `xolotl.rs` | Compañero Xólotl |
| `game.rs` | Tipos (`Game`, `Player`, `Enemy`, `Stats`…), entrada, física `move_body`, despacho de `update` |
| `run.rs` | Estado de partida (`RunState`, `RunSummary`), reinicio, orden del bucle, objetos, cámara, muerte |
| `player.rs` | Movimiento y física del jugador |
| `combat.rs` | Movimientos, IA de enemigos, daño, combo, frenesí, emboscadas |
| `boss.rs` | IA de Tezcatlipoca |
| `render.rs` | Dibujo del mundo |
| `ui.rs` | HUD, menús, título, Tamoanchan (provisional), resumen |
| `debug.rs` | Piloto automático `QZ_AUTO` |
| `canvas.rs` / `sprites.rs` / `scenery.rs` | Arte procedural |
| `level.rs` | Mapa, puntos de aparición, emboscadas |
| `items.rs` | Armas sagradas (definen el combate) y atavíos cosméticos (cabeza y capa) |
| `terrain.rs` / `light.rs` | Terreno horneado sin cuadrícula (018) y mapa de luz (017) |
| `audio.rs` / `font.rs` | Audio sintetizado y fuente pixel: Jersey 10 (OFL, `assets/fonts/`), incrustada y rasterizada con `fontdue` a su rejilla (ticket 016) |

