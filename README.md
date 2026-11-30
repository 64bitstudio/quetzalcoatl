# Quetzalcóatl — La Serpiente Emplumada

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
| Serpiente de fuego | X / K |
| Torbellino | V / U |
| Fuego Nuevo | B / I |
| Árbol de habilidades y equipo | Tab (Q/E cambia de pestaña) |
| Silenciar | M |

## Combate

- **Combo:** cada golpe suma al contador (rangos ¡Bien!, ¡Brutal!, ¡Feroz!, ¡Divino!, ¡QUETZALCÓATL!). El combo multiplica la XP
  de cada baja (hasta ×3), cada 20 golpes cura 1 vida y recibir un golpe lo reduce a la mitad.
- **Enemigos con ataques avisados** (un "!" y un destello antes de atacar): esqueleto lancero, portaescudo (bloquea de frente:
  rodéalo, lánzalo o usa el 3.er golpe), arquero (línea de mira), guerrero jaguar (salto), guerrero águila (picada),
  murciélago (picada) y tzitzimitl (ráfaga de cráneos).
- **Emboscadas:** en la selva, el templo y el Mictlán se cierran muros y llegan oleadas. Si mueres, la emboscada se reinicia.

## La build

**Equipo** (3 ranuras × 4 sets). Cada pieza cambia la apariencia del personaje y sus capacidades:

| | Quetzal (inicial) | Ehécatl (viento) | Xiuhcóatl (fuego) | Jade |
|---|---|---|---|---|
| Cabeza | Penacho | Gorro cónico y pico: +15% velocidad | Yelmo en llamas: +1 daño | Máscara: +2 vida |
| Capa | Plumas | Planear | +10 regeneración de energía | 25% de bloquear |
| Arma | Macuahuitl (3) | Bastón: cuchillas de viento que atraviesan | Quema en cada golpe | Lanza: gran alcance y robo de vida |

Con 2 o 3 piezas del mismo set se activan bonos (salto extra, quemaduras ×2, regeneración, escudo, etc.).
Las 9 piezas están en cofres repartidos por el nivel y se equipan al recogerlas.

**Árbol de habilidades** (3 ramas × 4 nodos; cada nodo cuesta 1 punto y requiere el anterior):

- **Viento:** Doble salto → Ráfaga → Pies ligeros → Torbellino
- **Fuego:** Filo ardiente → Serpiente de fuego → Combustión → Fuego Nuevo
- **Jade:** Piel de jade → Sangre preciosa → Escudo de jade → Renacer

Los puntos se ganan al subir de nivel (XP por enemigo) y con las 4 plumas de quetzal escondidas en el nivel.

## Estructura

| Archivo | Contenido |
|---|---|
| `src/main.rs` | Ventana, bucle principal y escenas de depuración |
| `src/flow.rs` / `src/rng.rs` | Máquina de estados (Título → Tamoanchan → Partida → Resumen) y RNG con semilla |
| `src/meta.rs` | Guardado persistente en JSON versionado |
| `src/codex.rs` | Códices que cambian reglas del juego |
| `src/boons.rs` / `src/choice.rs` | Bendiciones de los dioses, pactos de Tezcatlipoca y su pantalla de elección |
| `src/rooms.rs` / `src/descent.rs` | Generador de salas y puertas del descenso; carga de salas y recompensas |
| `src/run.rs` / `src/player.rs` / `src/boss.rs` / `src/render.rs` / `src/debug.rs` | Partida, jugador, jefe, dibujo del mundo, piloto automático |
| `src/game.rs` | Tipos del juego, entrada, física y despacho por escena |
| `src/combat.rs` | Combos, esquiva perfecta, frenesí, contador, IA telegrafiada de enemigos y emboscadas |
| `src/ui.rs` | HUD, menú de árbol/equipo, título, muerte y victoria |
| `src/canvas.rs` | Rasterizador de pixel art: volúmenes sombreados, rampas de color, dithering, contornos |
| `src/sprites.rs` | Personaje esqueletal por partes (cada pieza de equipo cambia su forma), enemigos, jefe, íconos |
| `src/scenery.rs` | Tiles con variantes, decoración por zona y fondos por capas con parallax |
| `src/art.rs` | Utilidades de color y constantes de pantalla |
| `src/items.rs` / `src/skills.rs` | Datos del equipo, sets y árbol de habilidades |
| `src/level.rs` | Mapa de tiles y diseño del nivel |
| `src/audio.rs` | Síntesis de efectos y música (WAV en memoria) |
| `src/font.rs` | Fuente pixel 3×5 con acentos |
| `src/tests.rs` | Pruebas de la lógica pura |

## Pruebas y capturas

```sh
cargo test                                            # reglas del nivel, stats de la build, inventario, árbol, fuente
QZ_SCENE=boss QZ_SHOT=shots/boss.png cargo run        # captura tras 90 frames y sale
```

Escenas: `title`, `refugio`, `resumen`, `sala`, `puertas`, `bendicion`, `pacto`, `codices`, `jefe3`, `jefe9`, `play`, `build`, `menu`, `equip`, `mictlan`, `ambush`, `temple`, `boss`. `QZ_FRAMES=<n>` cambia el frame de la captura.
Con `QZ_AUTO=1` un piloto automático pelea solo (combos, lanzador, clavado, esquiva, frenesí) para pruebas de humo del combate;
al tomar la captura imprime un resumen (bajas, combo máximo, emboscadas completadas).
