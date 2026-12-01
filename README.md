# Quetzalcóatl — La Serpiente Emplumada

> **En transición (2026-11-30):** el juego pasa de plataformas roguelite a **RPG de acción cenital** con historia, compañeros y
> mazmorras generadas ([`docs/definiciones/rpg-cenital.md`](docs/definiciones/rpg-cenital.md), tickets 026–058). Mientras
> avanzan los tickets, este README describe el juego de plataformas, que queda congelado en la etiqueta git `v-plataformas`
> (`git checkout v-plataformas`).

Plataformas 2D pixel art en Rust ([macroquad](https://macroquad.rs)). Quetzalcóatl, en forma humana con traje de escamas,
capucha de serpiente y penacho de plumas, cruza la Selva, el Templo y el Mictlán para recuperar el fuego del Quinto Sol
que robó Tezcatlipoca.

Todo el arte (sprites, tiles, fondos, fuente) y el audio (efectos y música) se generan en código al arrancar: no hay assets externos.
El personaje se arma por partes con ángulos de articulación (correr en 6 frames, respirar, golpe con anticipación, planeo, daño)
y cada pieza de equipo cambia su forma y colores.

## Correr

```sh
cargo run --release
```

Requiere Rust estable (`rustup`). El arte se renderiza a 640×360 (lógica de juego en 320×180) y se escala en enteros (ventana de 1280×720 redimensionable).

## Controles

| Acción | Teclas |
|---|---|
| Mover | ← → / A D |
| Saltar (mantener = más alto) | Espacio / ↑ / W |
| Bajar de una plataforma | ↓ + Saltar |
| Entrar por una puerta (sala despejada) | ↑ / W / E |
| Atacar (cadena de 3 golpes; el 3.º rompe escudos) | Z / J |
| Lanzador (manda al aire) | ↓ + Atacar en el suelo |
| Malabares aéreos (hasta 3 golpes que te mantienen en el aire) | Atacar en el aire |
| Clavado con onda expansiva | ↓ + Atacar en el aire |
| Esquivar (cancela ataques; justo a tiempo = cámara lenta y contraataque ×2) | C / L / Shift |
| Frenesí (con la barra llena: 8 s de daño ×1.5 y más velocidad) | F / O |
| Orden a Xólotl (ataca al enemigo más cercano al frente; si no hay, trae un objeto) | Q |
| Serpiente de fuego | X / K |
| Torbellino | V / U |
| Fuego Nuevo | B / I |
| Tu build (bendiciones y Códices) | Tab |
| Saltar el prólogo | P |
| Silenciar | M |

## Combate

- **Combo:** cada golpe suma al contador (rangos ¡Bien!, ¡Brutal!, ¡Feroz!, ¡Divino!, ¡QUETZALCÓATL!). El combo multiplica la XP
  de cada baja (hasta ×3), cada 20 golpes cura 1 vida y recibir un golpe lo reduce a la mitad.
- **Enemigos con ataques avisados** (un "!" y un destello antes de atacar): esqueleto lancero, portaescudo (bloquea de frente:
  rodéalo, lánzalo o usa el 3.er golpe), arquero (línea de mira), guerrero jaguar (salto), guerrero águila (picada),
  murciélago (picada) y tzitzimitl (ráfaga de cráneos).
- **Emboscadas:** en la selva, el templo y el Mictlán se cierran muros y llegan oleadas. Si mueres, la emboscada se reinicia.

## Cómo se juega

Cada partida es un **descenso por los 9 niveles del Mictlán** (5–7 salas por nivel, jefes en 3, 6 y 9). Al despejar una
sala eliges una puerta viendo su recompensa. Al morir vuelves a **Tamoanchan** con lo rescatado.

Cada nivel tiene su bioma, su forma de sala (pasillos de cueva, arenas cerradas, descensos verticales) y su peligro: el
río Apanohuaya y su corriente, los cerros que chocan, el cerro de navajas, el viento de obsidiana, los estandartes,
la lluvia de flechas, los que devoran corazones, las aguas oscuras y el humo sin salida.

- **Arma sagrada** (se elige en Tamoanchan): Macuahuitl (equilibrada), Bastón de Ehécatl (cuchillas de viento),
  Xiuhcóatl (quema), Lanza de Jade (alcance y robo de vida). Cabeza y capa son atavíos cosméticos.
- **Bendiciones** (dentro de la partida): Ehécatl mejora tu esquiva, Tláloc tu ataque (rayos), Xiuhtecuhtli tu especial
  y el fuego, Coatlicue el lanzador, el clavado y la defensa. Rarezas común → legendaria, bendiciones duales y **pactos de
  Tezcatlipoca** con maldición. El penacho toma el color de tu dios dominante.
- **Códices:** reliquias que cambian una regla del juego (13).
- **Pluma de quetzal:** sube la rareza de una bendición. **Huesos:** se ganan con cada baja (el combo los multiplica).
- **Jefes:** Tezcatlipoca / Itztlacoliuhqui (nivel 3), Itzpapálotl (6) y Mictlantecuhtli (9), que esparce los huesos
  de la humanidad: recupéralos para poder vencerlo.
- **Tonalli del día:** una partida diaria con la fecha del calendario mexica de 260 días (misma semilla para todos, un
  modificador por signo, un intento oficial; C copia tu resultado). **Cinco Soles:** al ganar se abre el siguiente Sol,
  con cataclismos acumulables (jaguar, viento, lluvia de fuego, agua).
- **Xólotl**, tu gemelo xoloitzcuintle, te sigue, te acerca cacao y huesos, muerde a los aturdidos y te revive una
  vez por nivel (dos con el criador de xolos de la aldea).
- **Tamoanchan:** al caer conservas la mitad de los huesos; con ellos creas habitantes que abren armas, atavíos y
  opciones. Habla con Cihuacóatl, Xólotl, el eco de Ehécatl y los primeros humanos.
- La primera vez se juega un **prólogo** con letreros de tutorial (P para saltarlo).

## Estructura

| Archivo | Contenido |
|---|---|
| `src/main.rs` | Ventana, bucle principal y escenas de depuración |
| `src/flow.rs` / `src/rng.rs` | Máquina de estados (Título → Tamoanchan → Partida → Resumen) y RNG con semilla |
| `src/meta.rs` | Guardado persistente en JSON versionado |
| `src/codex.rs` | Códices que cambian reglas del juego |
| `src/xolotl.rs` | Xólotl, el compañero: seguir, traer, morder, orden y revivir |
| `src/village.rs` / `src/dialogue.rs` / `src/refuge.rs` | Aldea de Tamoanchan, diálogos y su pantalla |
| `src/boons.rs` / `src/choice.rs` | Bendiciones de los dioses, pactos de Tezcatlipoca y su pantalla de elección |
| `src/rooms.rs` / `src/descent.rs` | Generador de salas (formas, puertas, oleadas, peligros) y carga de salas y recompensas |
| `src/biomes.rs` / `src/hazards.rs` | Arte de los 9 biomas del Mictlán y sus peligros |
| `src/boss.rs` | Jefes de los niveles 3, 6 y 9 |
| `src/calendar.rs` | Tonalpohualli, Tonalli del día y Cinco Soles |
| `src/run.rs` / `src/player.rs` / `src/boss.rs` / `src/render.rs` / `src/debug.rs` | Partida, jugador, jefe, dibujo del mundo, piloto automático |
| `src/game.rs` | Tipos del juego, entrada, física y despacho por escena |
| `src/combat.rs` | Combos, esquiva perfecta, frenesí, contador, IA telegrafiada de enemigos y emboscadas |
| `src/ui.rs` | HUD, menú de build, título, Tamoanchan y resumen |
| `src/canvas.rs` | Rasterizador de pixel art: volúmenes sombreados, rampas de color, dithering, contornos |
| `src/sprites.rs` | Personaje esqueletal por partes (cada pieza de equipo cambia su forma), enemigos, jefe, íconos |
| `src/scenery.rs` | Tiles con variantes, decoración por zona y fondos por capas con parallax |
| `src/art.rs` | Utilidades de color y constantes de pantalla |
| `src/items.rs` | Armas sagradas y atavíos cosméticos |
| `src/level.rs` | Mapa de tiles y diseño del nivel |
| `src/audio.rs` | Síntesis de efectos y música (WAV en memoria) |
| `src/font.rs` | Fuente pixel 3×5 con acentos |
| `src/tests.rs` | Pruebas de la lógica pura |

## Pruebas y capturas

```sh
cargo test                                            # salas, bendiciones, Códices, guardado, build, prólogo, fuente
QZ_SCENE=boss QZ_SHOT=shots/boss.png cargo run        # captura tras 90 frames y sale
```

Escenas: `title`, `refugio`, `diario`, `xolotl`, `jefe6`, `nivel1`…`nivel9`, `aldea`, `habitantes`, `hablar`, `prologo`, `penacho`, `resumen`, `sala`, `puertas`, `bendicion`, `pacto`, `codices`, `jefe3`, `jefe9`, `play`, `build`, `menu`, `equip`, `mictlan`, `ambush`, `temple`, `boss`. `QZ_FRAMES=<n>` cambia el frame de la captura.
Con `QZ_AUTO=1` un piloto automático pelea solo (combos, lanzador, clavado, esquiva, frenesí) para pruebas de humo del combate;
al tomar la captura imprime un resumen (bajas, combo máximo, emboscadas completadas).
