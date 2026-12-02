# Arquitectura

Juego de un solo binario en Rust con [macroquad](https://macroquad.rs). No hay servidor, red ni base de datos. El juego es
el **RPG de acción cenital** de `src/rpg/` (definición: [`definiciones/rpg-cenital.md`](definiciones/rpg-cenital.md)).
El juego de plataformas anterior se retiró en el ticket 059 (etiqueta git `v-plataformas`).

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

Desde el ticket 058 es el juego por omisión y desde el 059 el único: `main.rs` solo llama a `rpg::run()`. `rpg::run` tiene su propio bucle, el mismo render target de 768×432 y la escala de
`art::fit_scale`. Lo que sigue es lo que agregó cada ticket, en orden.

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

## Motor isométrico (`src/iso/`, ticket 060)

El mundo abierto ([`definiciones/mundo-abierto-mexica.md`](definiciones/mundo-abierto-mexica.md), D7) se dibuja con un
motor isométrico de vóxeles que vive junto al RPG cenital hasta que lo sustituya (ticket 067). Por ahora se entra con
`QZ_ISO=1`.

```mermaid
flowchart LR
    src[Voxels<br/>fuente pura del mundo] --> baker[Baker<br/>hilos de fondo]
    baker -->|unidad 8×8 casillas<br/>color + profundidad| units[(unidades horneadas)]
    models[model.rs<br/>personajes en vóxeles finos] -->|al cargar| sprites[(sprites<br/>color + profundidad)]
    units --> frame[Frame<br/>composición por profundidad en CPU]
    sprites --> frame
    frame -->|contornos, viñeta, RGBA| tex[una textura 960×540<br/>escalada a la ventana]
```

- **Proyección 2:1:** un punto `(x, y, z)` en vóxeles cae en `X = 4·(x − y)`, `Y = 2·(x + y) − 4·z` (píxeles internos de
  960×540). Una casilla mide 8 vóxeles de lado. Los rayos de cámara van en `(−1, −1, −1)`.
- **Profundidad global:** la clave `x + y + z` del punto visible (mayor = más cerca). Unidades y sprites usan la misma,
  así el compositor no necesita ordenar nada.
- **Horneado (`bake.rs`):** cada unidad traza un rayo por píxel de su rectángulo y se queda con el primer vóxel si es
  suyo. Así las unidades no se duplican: un objeto alto de una unidad tapa a la de atrás por profundidad. La luz es la
  del piloto: cielo con oclusión ambiental, sol con sombra proyectada, agua por profundidad con destellos, espuma y
  lirios. Es puro: la misma fuente da la misma imagen (prueba).
- **Hilos (`Baker`):** las unidades se piden de la más cercana al héroe a la más lejana y se hornean en
  `núcleos − 1` hilos. El hilo principal no hornea nada, solo recoge lo terminado.
- **Personajes (`model.rs`):** modelos por piezas en vóxeles finos (2.7 por vóxel el héroe, 3.2 la gente), horneados
  una vez a sprites. Al dibujarlos se suman la sombra de contacto, la sombra del mundo (un rayo al sol desde el pecho)
  y el contorno oscuro.
- **Composición (`compose.rs`):** copia unidades y sprites con prueba de profundidad, oscurece los cambios fuertes de
  profundidad y el borde de los personajes, aplica la viñeta y sube una sola textura por cuadro.
- **Medición (ticket 060, Mac de desarrollo, release):** 473 ms de CPU por unidad, 1.3 MB por unidad, 22 unidades
  visibles listas a los 1.4 s; composición 3–5 ms por cuadro; **60 fps** caminando (peor cuadro 18.8 ms, ninguno
  sobre 20 ms). En el perfil de desarrollo también 60 fps (composición ~6 ms).

## Mundo por trozos (`src/mundo/`, ticket 061)

- **Tamaño:** 1024×1024 casillas en trozos de 32×32 (32×32 trozos). Una casilla mide 8 vóxeles de lado en el motor
  isométrico.
- **Plan de región** (`Plan`, una celda por trozo, puro de la semilla): bioma y altura base. La cuenca va al centro (lago,
  llano y sierras en el borde); alrededor, por rumbo, el semidesierto chichimeca (norte, −y), la tierra caliente (sur,
  +y), los pinares (poniente, −x) y las tierras altas (oriente, +x). La semilla tuerce los límites y varía las alturas.
- **Detalle puro:** `Mundo::casilla_pura(tx, ty)` depende solo de la semilla y las coordenadas (altura = base interpolada
  + ruido suave; suelo por bioma, orilla y pendiente). Un trozo (`Trozo`) guarda sus casillas y la altura de cada
  columna de vóxeles: bilineal entre casillas, salvo hacia un risco (más de `SUBIDA` = 4 vóxeles), que queda como
  escalón. Los trozos se generan bajo demanda (`OnceLock`), en cualquier hilo.
- **Cambios del jugador:** `cambios` (casilla → casilla) se aplican al generar. `con_cambio` devuelve un mundo nuevo que
  comparte los trozos no tocados (prueba con `Arc::ptr_eq`).
- **Colisión:** `Pisada { mundo, desde }` implementa el `Grid` del RPG: el agua y lo que suba más de `SUBIDA` sobre la
  altura de donde se pisa son sólidos. `path::astar_steps` es el A* con paso entre casillas (`Mundo::paso`).
- **Motor:** `Mundo` implementa `iso::Voxels`. En suelos naturales, un escalón de un solo vóxel se ilumina como pendiente
  (sin raya oscura, sin oclusión ni sombra propia); los riscos de verdad serán piezas (062).
- **Precarga:** al cambiar de trozo, un hilo genera los vecinos en radio 2; el horneado usa `núcleos − 2` hilos.
- **Medición (release):** circuito corto y caminata recta de 30 s cruzando 5 trozos: 60 fps, 0 cuadros sobre 20 ms en
  7 de 8 corridas (una tuvo 14 de 1770, sin poder reproducirse); ~1.2–1.5 MB y ~460–550 ms de CPU por unidad.

## Piezas de vóxeles (`src/mundo/piezas.rs`, ticket 062)

- **`Lienzo`:** donde se dibujan las piezas (`set` y `fill` en coordenadas absolutas de vóxel). Lo implementan la escena
  del piloto (`iso::demo`), las láminas (`iso::lamina`) y cada trozo del mundo (solo escribe lo que cae dentro).
- **Flora (`Planta`):** ahuehuete, encino, ahuejote, maguey, nopal (con tunas), pino, mezquite, pochote, amate, tule y
  cempasúchil. `flora(bioma)` da las de cada bioma con su peso y `densidad(bioma)` qué tan poblado está. Se eligió el
  pochote (*Ceiba aesculifolia*, *pochotl*) y no la ceiba para no mezclar con lo maya.
- **Arquitectura:** `casa` (adobe o estuco; con `paja`, jacal), `templo` (doble), `chinampa` (maíz, hortaliza o flores,
  con ahuejotes), `calzada`, `puente` y `canoa`.
- **En el mundo:** `Mundo::planta_en(tx, ty)` es pura (una por bloque de 2×2 casillas como mucho; tulares y ahuejotes en
  la orilla; nada en casillas con cambios). Al generar un trozo se dibujan sus plantas y las de los vecinos cuya copa
  asoma (margen de 3 casillas) en una **capa de objetos** por columna (`obj_ref` → `obj_pool`, `ZMAX` materiales por
  columna con objeto), que `Voxels::get` consulta antes que el terreno. `estorbo` marca las casillas con tronco o
  maguey: son sólidas para `Pisada` y para `Mundo::paso`.
- **Láminas para revisión:** `QZ_ISO=piezas` (flora), `QZ_ISO=obras` (casas, jacal, templo), `QZ_ISO=agua`
  (chinampas, calzada y puente, canoa, tule), con rótulos.
- **Silueta del héroe:** si algo lo tapa, su silueta dorada se trasluce (D7).

## La cuenca fija (`src/mundo/cuenca.rs`, ticket 063)

- **Relieve:** `assets/mundo/cuenca.txt`, 64×64 caracteres de 4×4 casillas (256×256 casillas, casillas 384..640 del
  mundo; norte = −y). Clases: `~` Texcoco salobre, `-` agua dulce somera, `=` lagos someros del norte, `o` islas, `.`
  llano, `:` salitre, `n` lomeríos, `^` sierras de pino-encino, `A` alta montaña, `#` borde que se funde con lo
  generado. La altura se interpola entre caracteres con ruido de semilla fija: la cuenca (y sus plantas) es idéntica en
  toda partida; solo el borde depende de la semilla.
- **Lugares** (`assets/mundo/cuenca.ron`): Tenochtitlan, Tlatelolco, Tepeyac, Azcapotzalco, Tlacopan, Chapultepec,
  Coyoacán, Iztapalapa, Culhuacan, Huizachtépetl, Xochimilco, Chalco, Texcoco, Cuauhtitlan, Xaltocan, Zumpango, Monte
  Tláloc, Iztaccíhuatl, Popocatépetl, el paso de los volcanes y el Ajusco. Escala 1 km ≈ 2.6 casillas; una prueba exige
  el rumbo (±22.5°) y la distancia (±25 %) de la investigación. Cerros y volcanes levantan conos; arriba de 72 vóxeles,
  nieve.
- **Obras** (`Obras::new(banderas)`): cada una con `si`/`no` (banderas de la era). Dan `terreno` (chinampas y calzadas
  cambian casillas), `dibujos` (templo, templo de tule, casas y jacales, cultivos), `ocupadas` (sólidas) y
  `sin_plantas`. En 1325, Tenochtitlan es un islote con jacales y un templo de tierra y tule; `templo_de_piedra`,
  `chinampas_tenochtitlan` y `calzada_*` la hacen crecer. `Mundo::con_banderas` rehace las obras y regenera los trozos
  de la cuenca.
- **Inicio:** `Mundo::inicio()` es Tenochtitlan en toda partida.
- **Vista cenital:** `QZ_MAPA=archivo.png` exporta el mundo a una casilla por píxel (`Mundo::vista_cenital`).
- El mapa se trazó con un borrador de formas (`tools/cuenca_borrador.py`) y se ajustó contra las posiciones de la
  investigación; el archivo vigente es el `.txt`, que se edita a mano.

## Anclas, caminos, ríos y aldeas (`src/mundo/red.rs`, ticket 064)

- **Anclas** (`assets/mundo/anclas.ron`): Tula, Cuauhnáhuac, Xochicalco, Malinalco, Cholula y Tlaxcala, con el rumbo y
  la distancia de la investigación; la semilla las mueve hasta ±12° y ±12 %, siempre fuera de la cuenca y en tierra,
  sobre una explanada. Teotihuacan y Otumba caen dentro de la cuenca a esta escala: son lugares fijos de `cuenca.ron`
  (Teotihuacan con la Pirámide del Sol, la de la Luna, la Calzada de los Muertos y la Ciudadela).
- **Ruinas** (piezas): `piramide` en talud-tablero con musgo, `teotihuacan`, `tula` (atlantes, coatepantli, columnas
  rotas), `xochicalco` (terrazas y friso de plumas) y `cholula` (el cerro hecho a mano lo pone el terreno; el templo de
  la ciudad, la pieza).
- **Caminos pochtecas:** dentro de la cuenca son fijos (`cuenca.ron`, `caminos`), de ciudad a puerta; afuera, un A*
  sobre una malla de 4 casillas (`Malla`, una muestra del terreno puro por nodo) va de la puerta o de otra ancla al
  ancla, sin pisar el interior de la cuenca. `cuenca::tallar` los talla: entre casillas seguidas nunca hay más de
  `SUBIDA − 1` vóxeles, el agua se cruza en alto (calzada o puente) y las casillas que ya son camino conservan su
  altura. `sin_lazos` quita los tramos en que una ruta vuelve sobre sí.
- **Ríos:** nacen en lo alto (fuera de la cuenca) y bajan por la máxima pendiente de la malla, con hasta 6 pasos por
  llano; su altura nunca sube. `Suelo::Rio`: agua sobre el cauce, por encima del nivel del lago.
- **Aldeas:** grupos de jacales cada ~60 casillas de camino; ninguna casa pisa un camino.
- **Regiones** (`assets/mundo/regiones.ron`): nombre, tema musical y enemigos por bioma.
- **Prioridad del terreno:** cambios del jugador > obras de la cuenca > red > terreno puro.

## Personajes animados (`src/iso/model.rs`, ticket 065)

- **Modelos por piezas** en vóxeles finos (18×18×60): héroe, Xólotl (nuevo: cabeza de xoloitzcuintle, joyel de viento),
  Tenoch, guerreros jaguar y águila, sacerdote, mujeres y macehuales.
- **Poses** (`posar`): las piernas giran sobre la cadera y los brazos sobre el hombro (con lo que sostienen) por
  regiones del cuerpo neutro; `Anim`: quieto (1 cuadro), caminar (4), atacar (3), capturar (2, con la cuerda) y
  rendido (1, de rodillas).
- **8 direcciones** (`girar`): el modelo se gira k·45° con muestreo inverso antes de hornearse; `direccion(dx, dy)`
  elige la más cercana al rumbo del movimiento.
- **`Personaje`**: hornea los 88 sprites de un tipo (11 cuadros × 8 direcciones) y da el de cada momento.
- **Hoja de revisión:** `QZ_HOJA=iso` (`iso::hoja`).

## Interfaz del mundo abierto (`src/iso/hud.rs`, ticket 066)

- Según la maqueta aprobada, dibujada con macroquad sobre la imagen isométrica, en coordenadas de una pantalla de 1080p
  escaladas: retrato (del sprite del héroe), vida, tonalli y cautivos; grupo; letrero de lugar (3.5 s al llegar);
  minimapa redondo orientado como la cámara, con niebla y los cuatro rumbos de color (oriente rojo, norte negro,
  poniente blanco, sur azul); reloj (arco del sol y día del tonalpohualli); rastreador con objetivos y distancia;
  barra de habilidades con recarga; avisos del códice; etiqueta "E · Hablar" sobre el personaje cercano; mapa
  completo con la tecla M.
- **Explorado:** un bit por casilla (radio 14 alrededor del héroe); se guarda compacto (`a_bytes`/`de_bytes`, para el
  guardado v3).
- **Rastreador:** `rastreo` dice la distancia con la escala de la cuenca (2.6 casillas por km) y el rumbo como se dice
  en México (norponiente, suroriente...); a menos de 5 casillas, "a unos pasos".
- Los datos de la escena son de prueba (vida, cautivos, misión); la veintena y el año llegan con el reloj (069) y el
  resto cuando el mundo abierto sea la partida (067).

## El mundo abierto como partida (ticket 067)

- **`Zone::abierta(mundo)`**: la zona del mundo abierto (id `mundo`, 1024×1024 tiles = casillas). `at()` sale del
  `Mundo`: agua y ríos → `Agua`; troncos y magueyes → `Arbol`; casas → `Casa`; el borde alto de un risco (más de un
  escalón sobre un vecino) → `Muro`. Lo que se pone encima (habitantes, altares) va en `extra`. Así el movimiento, la
  colisión, la IA del grupo, el A*, los diálogos, las escenas y las misiones del RPG funcionan sin cambios.
- **`World::new()`** es una partida nueva en el mundo abierto (`World::abierto(semilla)`): Tenochtitlan frente al
  templo de tule, Xólotl en el grupo, Tenoch esperando. Al bajar a una mazmorra se guarda la zona y el punto
  (`mundo_vuelta`) y al salir se vuelve ahí.
- **Dibujo** (`iso::vista::Vista`): si la zona es el mundo abierto, el bucle dibuja con el motor isométrico (cámara del
  `World`, así las escenas la mueven), con los personajes animados (héroe, grupo, habitantes) y la interfaz del 066
  con los datos reales; los diálogos, menús y tiendas del RPG se dibujan encima en su lienzo transparente. Las
  flechas se giran 45° (`Input::isometrica`): arriba en pantalla es (−1, −1) en el mundo.
- **Retiro:** la historia en 3 actos, Tamoanchan y su aldea, y las zonas Tollan, Tlalocan y Teotihuacan quedan en la
  etiqueta git `v-zonas`. Contenido nuevo (borrador): `fundacion.ron` (Tenoch), la escena de inicio y la misión "La
  fundación" (con ramas).

## Reloj del mundo y calendario (ticket 069)

- **Reloj** (`assets/datos/reloj.ron`): un minuto real es una hora de juego; corre en el mundo abierto salvo en escenas y
  conversaciones (`World::minutos`, se guarda). `World::hora()` y `World::jdn()`: el día cuenta desde la fecha inicial
  (20 de junio juliano) del año de la historia; el año (`World::anio`) avanza por hitos (efecto `Anio`), no con el
  reloj.
- **Calendario** (`calendar.rs`): tonalpohualli (correlación GMT, ya probada); conversión juliana; **xiuhpohualli** con
  18 veintenas y 5 nemontemi (convención declarada de Sahagún: Atlcahualo empieza el 2 de febrero juliano);
  **portador del año** desde 1507 = 2 Ácatl (prueba: 1325 = 2 Calli, 1519 = 1 Ácatl, 1521 = 3 Calli) y los años de
  Fuego Nuevo (2 Ácatl, cada 52).
- **Día y noche:** `luz_del_dia(hora)` (1 de día, ~0.3 de noche, amanecer y atardecer suaves); el compositor
  (`Frame::post_luz`) tiñe de azul la noche y suma la luz de los braseros de los templos y el aura del héroe.
- **Fuego Nuevo:** el efecto `FuegoNuevo` guarda, pasa a la era siguiente y corre la escena `fuego_nuevo`
  (disparador `FuegoNuevo`).
- `QZ_HORA=h` pone el reloj a una hora (capturas).

## El viento de Ehécatl (ticket 070)

- **Ráfaga** (V): 0.22 s a 290 px/s con la colisión normal (no cruza agua); 8 de tonalli; 1 s de enfriamiento.
- **Planeo** (B): 0.8 s a 115 px/s (unas 6 casillas) con una vista propia de la colisión (`Planeo`): el agua y los
  bordes de riscos no más altos que el punto de salida no estorban; árboles, casas y lo más alto sí. Si termina sobre
  algo no pisable, vuelve al último suelo firme (−1 de vida). 15 de tonalli; 2 s de enfriamiento.
- **Altares del viento:** pieza `altar_viento`; el mundo los pone junto a cada ciudad, isla, santuario y ruina de la
  cuenca (`Obras`) y junto a cada ancla (`Red`); `Mundo::altares()` da casilla y nombre. Orar despierta el altar
  (guarda, cura, punto de reaparición); en uno ya despierto, con dos o más despiertos, se abre el menú de viaje
  (`World::viaje`): el viento lleva al otro altar con un fundido. Se guardan en `altares` (v3).

## Combate por captura y rangos (ticket 071)

- **Humanos** (`Foe::humano`): al perder la vida no mueren, quedan **rendidos** de rodillas (`Foe::rendido`): no
  pelean ni se van. Con E (o atacar en calma) junto a uno, se le **captura** (`World::capturar`): se lo llevan, sin
  gore; suben `banderas.cautivos`, la experiencia y las bajas. Las criaturas y los dioses mueren como siempre.
- **Rangos** (`assets/datos/rangos.ron`): Telpochtli (0), Tlamanih (1), Cuextécatl (2), Papálotl (3), Cuauhtli (4),
  Cuachic (6); la equivalencia varía entre autores (declarado). Cada rango suma su **atuendo** al modelo del héroe
  (`model::heroe_con_rango`): manta, rayas rojo y negro, estandarte de mariposa, plumas de águila, pintura de cuachic.
- La interfaz muestra el rango junto al nombre, los cautivos en el rombo y la etiqueta "E · Capturar".
- `QZ_GUERREROS=n` (guerreros que pelean), `QZ_RENDIDOS=n` (ya rendidos) y `QZ_CAUTIVOS=n` para probar.

## Dimensiones en isométrico (ticket 072)

- **Boca del Mictlán:** `Dibujo::Boca` en la cuenca (`cuenca.rs`, `llano_cerca` busca suelo llano y accesible al pie
  de Chapultepec, la cueva de Cincalco) y `piezas::boca_mictlan`. `Mundo::bocas()` da su casilla; `World::abierto` la
  marca como `Salida(A)` → `mictlan/E`. Se entra caminando o con E (`World::boca_al_alcance`).
- **Ida y vuelta:** `World::enter` guarda `mundo_vuelta` (la zona abierta y la posición) antes de bajar al Mictlán;
  la salida de la entrada de la mazmorra (`mundo/A`) devuelve al mismo `Arc<Mundo>` y al mismo punto.
- **Salas en vóxeles** (`iso/zona.rs`, `ZonaVox`): cada casilla son 8×8 vóxeles con piso de basalto a `PISO`; muros,
  pilares, candados, trampas, agua, abismo, altar y salidas tienen su forma. Los muros del frente (última fila y
  columna) son bajos para no tapar la sala.
- **Una sola vista** (`iso/vista.rs`): `Fuente::Mundo` o `Fuente::Sala`. En las salas: fondo oscuro, penumbra fija con
  la luz del héroe y de fumarolas, altares y salidas, minimapa de la sala (`Hud::actualizar_sala`) y objetos del suelo
  (cofre, llave, ofrenda). La vista se rehace al cambiar de sala o al abrirse una puerta.
- **Modelos del Mictlán** (`model::modelo_de`, tipos 200–215): esqueletos (lancero, chimalli, arquero), murciélago,
  tzitzimitl, perro, jaguar, ahuízotl, Itztli, remolino, Mictlantecuhtli, Tezcatlipoca e Itzpapálotl; los guardianes,
  en escala mayor. Los humanos siguen como guerreros (071).
- **Efectos del combate** (`PlanoCenital`): una cámara afín que lleva los píxeles cenitales al piso isométrico, para
  dibujar con el código de siempre los avisos de ataque, trampas, flechas, golpes y dones (`World::draw_fx_iso`).
- `World::isometrica()` = mundo abierto o mazmorra: decide el dibujo, las flechas isométricas y la interfaz.
- `QZ_BOCA=1` pone al héroe frente a la boca; `QZ_MAZMORRA=n:sala` sigue sirviendo para entrar directo.

## Prólogo mítico: los huesos preciosos (ticket 073)

- **Arranque:** una aventura nueva (ranura vacía) empieza con `World::prologo(semilla)`: el mundo abierto se crea y
  queda en espera (`mundo_vuelta`) y el héroe entra a la zona `huesos` (`assets/mapas/huesos.txt`, mazmorra en
  isométrico). La escena `prologo` (disparador `Inicio`) abre la misión `huesos`. El despertar en la cuenca (`inicio`)
  pasó a dispararse al entrar al mundo (`EntrarZona("mundo")`, si no se ha visto).
- **El mapa:** Apanohuaya (el río con su vado, escena de Xólotl), Tepeme Monamictlan (pinchos y esqueletos),
  la casa de Mictlantecuhtli (`d`, habitante, no enemigo) y la huida por el viento de obsidiana (lanzadardos,
  remolino, murciélago) hasta el hoyo (`2`). No hay salida: se sale con la escena.
- **El caracol** (`assets/historia/prologo.ron`, diálogo `caracol`): soplar o romperlo no sirve y la conversación
  vuelve al reto; los gusanos (`gusanos`) habilitan las abejas, que dan `huesos`. Las opciones usan condiciones `si`.
- **La huida:** al pisar el hoyo con los huesos corre `codornices` (el hoyo, las codornices, los huesos rotos,
  Cihuacóatl en Tamoanchan, la sangre, los macehualtin) y termina con `Pon("prologo", 1)` e `Ir("mundo")`.
- **Efecto `Ir(zona)`:** cambia de zona con el fundido, empezando en negro (la escena ya lo está). El validador de
  escenas acepta que una escena termine a oscuras solo si ella misma cambia de zona.
- **Modo dios** (`World::dios`, `QZ_DIOS=1`): nada daña al héroe. **Piloto del prólogo** (`World::auto_prologo`,
  `QZ_AUTO=prologo`): pelea lo que estorba, resuelve el caracol con astucia y huye. Los pilotos no pasan por el giro
  isométrico de las flechas.
- **Arreglos de paso:**
  - el texto de las escenas se dibuja encima del fundido, así que se lee en las escenas a oscuras;
  - los compañeros del grupo ceden el turno de "hablar" a otros habitantes;
  - en las salas la cámara sigue al héroe sin el tope del cuadro cenital.
- `QZ_PROLOGO=1` empieza en el prólogo como una aventura nueva.

## La era de la fundación (ticket 074)

- **Misiones encadenadas** (`assets/historia/misiones.ron`): fundación → chinampas → tributo → Tlatelolco →
  Acamapichtli → la guerra tepaneca. Cada una abre la siguiente en su `recompensa`, y ahí avanza el año por hitos
  (`Anio`: 1337, 1376, 1426, 1427 en escena, 1428) y se levantan obras (`Pon` de banderas de obra).
- **Destino de cada paso:** `Paso::hacia` nombra al actor al que hay que ir; el rastreador da su rumbo y distancia, y
  el piloto lo usa.
- **Habitantes de la era** (`assets/historia/habitantes.ron`): actor, lugar, desplazamiento y condiciones de presencia.
  `colocar_habitantes` los pone en la casilla pisable más cercana y los recoloca cuando cambian las obras.
- **Obras en vivo:** `World::actualizar_obras` compara las banderas de la historia con las del `Mundo`; si cambian,
  rehace el mundo abierto (`con_banderas`) y la vista vuelve a hornear. Tenochtitlan en 1376 usa `TemploEtapa`, el
  templo doble de tres cuerpos, para que el islote conserve su paso de tierra.
- **Decisiones mayores** (`fundacion.ron`): `tributo`, `tlatelolco` y `acama`. Cambian la rama de la misión, los
  diálogos de los actores, las obras (mercado de Tlatelolco) y el grupo (guerrero águila, Cihuacóatl).
- **Peleas de la historia:** el efecto `Guerreros(n)` hace aparecer guerreros humanos alrededor del héroe y cuenta sus
  capturas en `capturas_mision`. Los pasos esperan `Bandera("capturas_mision", n)`.
- **Cierre:** la escena `fin_era` termina con `FuegoNuevo`. Las escenas que pide otra escena se encolan
  (`en_efectos_de_escena`). `fuego_nuevo` despierta en 1455 y marca `fin_tramo`.
- **Piloto de la era** (`rpg/piloto.rs`, `QZ_AUTO=era`, `World::piloto_opcion`): va hacia el actor del paso con A*
  (ruta guardada), habla, elige la opción indicada, pelea y captura.
- **Arreglos de paso:** el piloto da las diagonales por la casilla libre de al lado; los objetivos caben en el
  rastreador.

## El códice-glosario (ticket 075)

- **Entradas** (`assets/historia/codice.ron`, `rpg/codice.rs`):
  - cada una tiene tipo (lugar, dios, persona, pueblo, suceso o concepto), etiqueta (arqueológico, tradicional o mítico), texto, fuente y, si aplica, la libertad que se toma el juego;
  - lleva también alias y cómo se descubre: `actor`, `lugar`, `mision`, `bandera` o `inicial`.
- **Descubrir** (`World::mirar_codice`, cada cuadro):
  - al acercarse a 12 casillas de un lugar o ancla;
  - al oír a un actor o un nombre (o alias) en lo que se dice, conversación o escena;
  - al abrirse una misión, al cumplirse una bandera, y la boca de Cincalco al tenerla al alcance;
  - saltar una escena descubre lo mismo que verla.
  - Se guarda como banderas `codice:<id>`, sin cambiar el formato del guardado.
- **Avisos:** lo nuevo pasa a `World::codice_avisos` y el bucle lo muestra en los avisos de la izquierda de la interfaz ("Tenochtitlan · Arqueológico"). Las iniciales entran sin aviso.
- **Pestaña "Códice" del menú:** lista con la marca A, T o M y el detalle con texto, libertad y fuente.
- **Validador** (pruebas de `codice.rs`):
  - etiqueta, fuente y texto en cada entrada, y cada una se puede descubrir;
  - entrada para cada actor que habla, cada lugar de la cuenca y ancla, y cada misión;
  - entrada para toda palabra con forma de náhuatl (*tl*, *tz* o *x* inicial) de lo que se lee;
  - cada entrada cabe completa en la pestaña.
- `QZ_CODICE=todo` y `QZ_MENU=codice` (con `QZ_MENU_CURSOR`) para las capturas.

## Balance y piloto del tramo (ticket 076)

- **Piloto del tramo** (`World::auto_tramo`, `QZ_AUTO=tramo`): el prólogo con el piloto de los huesos y, al despertar, la era con su piloto.
  - En el juego real imprime una línea `[tramo]` con la duración por tipo de tiempo (registro de partida), muertes, cautivos, nivel, cuadros por segundo y peor cuadro.
  - Un vigilante corta con código 2 si el progreso (`progreso_tramo`) no cambia en 3 minutos de juego.
  - `QZ_LENTOS=1` lista los cuadros de más de 50 ms con su lugar en la historia.
- **Pruebas:**
  - el tramo completo con 3 semillas en modo dios;
  - `medir_tramo` (ignorada; con `--ignored --nocapture`), que mide con y sin modo dios.
- **La vista ya no se rehace** al cambiar de mundo o de sala (`Vista::cambiar_mundo`, `Vista::cambiar_sala`).
  - Conserva los personajes armados, y cuando solo cambian las obras sigue dibujando lo horneado hasta que llega lo nuevo.
  - Los atuendos de los rangos y los guerreros se arman en un hilo aparte al crear la vista.
- La medición y lo que queda por decidir están en `docs/mediciones/076-tramo.md`.

## Intenciones y picking isométrico (ticket 077)

- **Órdenes** (`rpg/orden.rs`, definición `docs/definiciones/combate-mouse-y-build.md` D1):
  - el mundo recibe `Intencion`es: `IrA(punto)`, `Atacar(id)`, `Interactuar(Objetivo)`, `Lanzar(Tecla, punto)`, `Usar(n)` y `Detener`;
  - `World::mandar(dt, Mando)` toma la orden del cuadro, si trae, y la orden en curso se vuelve movimiento y acciones con `conducir`.
- **Cómo se cumple cada orden:**
  - **ir a:** sigue la ruta A* guardada (`seguir`), con las diagonales por la casilla libre de al lado;
  - **atacar:** persigue y golpea a ese enemigo por su `Foe::id` estable (`pelear_contra`);
  - **interactuar:** se arrima y pulsa hablar al tener al alcance al habitante, el rendido, el altar o la boca;
  - **lanzar:** mira hacia el punto y dispara la acción de la tecla. Hasta el 080 es provisional: Q especial, W golpe, E esquiva, R frenesí, D ráfaga, F planeo.
- **Pilotos:** los del prólogo, la era y el tramo dan órdenes (`Mando`); el diálogo y las escenas siguen con teclas.
- **Picking** (`iso::desproyectar`, `Vista::pantalla_a_mundo`, `Vista::objetivo_en`):
  - se invierte la proyección suponiendo una altura y se corrige con la del suelo hasta que converge (99.1 % en su casilla, laderas incluidas);
  - los blancos (enemigos, rendidos, habitantes, altares y bocas) son rectángulos sobre los pies, y gana el más cercano a la cámara.
- **Entrada** (`orden::leer`): el clic derecho y las teclas Q W E R D F, 1 y 2 dan órdenes en el isométrico. `QZ_CLIC=x,y,cuadro` simula un clic derecho para probar.

## Movimiento con clic derecho (ticket 078)

- **Solo mouse:** `Input::keyboard` ya no da flechas al mundo; se camina con órdenes.
- **Clic en agua o en muro:** si la ruta A* no existe, `lo_mas_cerca` busca en anchura (hasta 20 000 casillas) la casilla alcanzable más cercana a la meta y la ruta hasta ella. La orden termina al llegar a esa orilla.
- **Seguir al cursor:** `orden::traducir` convierte el estado del mouse (`Raton`, leído aparte para poder probarlo) en órdenes. Si el clic fue en el suelo y se mantiene, cada cuadro da `IrA` hacia el cursor; un clic sobre un enemigo mantenido no lo cambia por caminar.
- **Marca:** un rombo dorado que late en el destino, dibujado en el plano de los efectos (`PlanoCenital`).
- **Etiqueta de interacción:** muestra un ratón con el botón derecho marcado en lugar de la tecla E.

## Ataque automático y objetivo (ticket 079)

- **Ataque de cada arma** (`objetos.ron`, `inventory::Ataque`): `alcance`, la distancia a la que se detiene a golpear (el golpe llega a 26), y `ritmo`, en golpes por segundo. Sin arma: `ATAQUE_SIN_ARMA`.
- **La orden `Atacar(id)`** (`World::atacar`):
  - se acerca por la ruta hasta el alcance, mira al enemigo por su eje dominante y golpea cada `1/ritmo` segundos;
  - el ritmo sigue contando aunque el empujón aleje un poco al enemigo;
  - cada ataque es el siguiente golpe del combo: el tercero es pesado y rompe la guardia de los escudos;
  - se detiene si el enemigo muere, se rinde o desaparece.
- **Resaltado:** un anillo bajo lo que está bajo el cursor (`Vista::bajo_cursor`) y un anillo rojo bajo el objetivo fijado.
- **Cursor propio** (`hud::cursor`): flecha de oro; roja con navajas sobre un enemigo, con cuerda sobre un rendido, con un punto sobre una persona o un altar.
- **Para probar:** `QZ_RATON=x,y` fija el mouse; `QZ_CLIC=enemigo,cuadro` hace clic sobre el primer enemigo.

## Habilidades en datos (ticket 080)

- **Datos** (`assets/datos/habilidades.ron`, `rpg/habilidades.rs`): cada habilidad tiene tipo (proyectil, cono, área, embestida, objetivo o propia), alcance, radio, enfriamiento, costo en tonalli, daño y efectos (aturdir, empujar, quemar, mojar, curar, someter, frenesí, ráfaga, planeo o esquiva).
- **Kit según el equipo** (`objetos.ron`): las armas dan Q, W y E (`habilidades`); el pectoral, el tocado y las sandalias dan R, D y F (`habilidad`). Sin pieza vale la innata (F: la ráfaga). Se consulta con `Inventory::habilidad(tecla)`.
- **Lanzar** (`World::lanzar_habilidad`): revisa el enfriamiento y el tonalli, cobra, mira al cursor y aplica según el tipo.
  - Los golpes de las habilidades son pesados (rompen guardias) y suman la fuerza y los dones (`gift_damage`).
  - Los proyectiles (`HeroProj`) llevan sus efectos.
  - Los humanos sin vida quedan rendidos (071).
- **Dones de los dioses** (P6, `mejoras_divinas`): dentro de una mazmorra, tener un don de un dios suma su efecto a una tecla (Tláloc moja la Q, Xiuhtecuhtli la quema...).
- **Entrada** (P1): la tecla mantenida muestra el indicador en el suelo (línea, cono, círculo o anillo) en dorado, o en rojo si no se puede; al soltarla sale.
- **Barra:** Q W E R D F 1 2, con recarga, bloqueo y una ficha al pasar el mouse. `QZ_APUNTA=Q` simula la tecla mantenida.

## Armas y piezas con habilidades (ticket 081)

- **Casillas de equipo:** son 6 (`Ranura`): arma, tocado (en el código sigue siendo `Cabeza`), capa, pectoral, sandalias y **chimalli**. El consumible y la comida son asignaciones aparte (`Inventory::rapidos`). Si no se eligen, `rapido` toma el primero de la bolsa de ese tipo (`ConsumDef::comida`). Teclas 1 y 2.
- **Pasivas** (`Pasiva`, de las capas y los chimallis):
  - `Bloqueo(%)` del daño recibido, hasta 75 %;
  - `Velocidad(%)` al caminar;
  - `Tonalli(por s)`;
  - `Enfriamiento(%)` de las habilidades.
- **Armas nuevas:** tepoztopilli (cuerpo a cuerpo largo) y tres de tiro: átlatl, honda y tlahuitolli. Las de tiro tienen `ataque.proyectil`: el ataque automático lanza un proyectil al ritmo del arma, sin acercarse a golpear. Cada una trae sus Q, W y E.
- **Guardado:** el chimalli y las asignaciones van en campos opcionales (`Partida::chimalli`, `rapidos`), así que las partidas de antes cargan igual. El 084 los ordena en las casillas del v4.
- **Validador:** cada arma trae 3 habilidades y ataque; cada tocado, pectoral y sandalias, su habilidad; cada capa y chimalli, su pasiva.

## Estado y lo que sigue

- **Tickets:** del 026 al 057 están cerrados. El 058 (balance y documentación) espera el playtest y la revisión del PO.
- **Pendientes:** lo que queda por revisar o decidir está en [`PENDIENTES.md`](PENDIENTES.md).
  - La duración medida frente a la meta de 8–12 h.
  - Los textos en borrador.
  - El audio sin escuchar.
  - Retirar el código del plataformas.

## El juego de plataformas anterior

Se retiró del código en el ticket 059. Solo quedaron los módulos que usa el RPG:

- `art`, `canvas`, `font`, `light`, `codice` (marcos), `rng`, `calendar` (fecha y semilla del día);
- `boons` y `codex` (catálogos de dones y Códices);
- `items` (sets visibles);
- `sprites` (paletas, piezas y personajes de lado);
- `terrain` (material de roca) y `scenery` (ruido).

Su arquitectura y su documentación completas están en la etiqueta git `v-plataformas`.
