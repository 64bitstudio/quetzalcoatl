# Quetzalcóatl — instalación y ejecución

## Requisitos

- macOS, Linux o Windows con Rust estable. Instálalo con [rustup](https://rustup.rs):
  `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- En una terminal nueva (o tras `source ~/.cargo/env`) verifica: `cargo --version`.

## Correr el juego

```sh
git clone https://github.com/64bitstudio/quetzalcoatl.git
cd quetzalcoatl
cargo run --release
```

La primera compilación descarga dependencias y tarda unos minutos. No hay assets: todo el arte y el audio se generan al arrancar.

## Pruebas (criterio para fusionar un PR)

Este proyecto **no tiene CI** por decisión del Product Owner (2026-11-29). Antes de fusionar cualquier PR se corren en local
y se pega el resultado en el PR:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

## Progreso guardado

**Modo cenital (RPG):** 3 ranuras en `<datos del usuario>/quetzalcoatl/rpg-1.json`…`rpg-3.json` y `opciones.json`. Se
guarda al orar en un altar (E) y al caer. El progreso del juego de plataformas (`save.json`) se respalda una vez en
`save.v1.bak` y no se migra (decisión del PO, regla 9).

**Juego de plataformas:**

Se guarda solo en un JSON local (ver `docs/BASE_DE_DATOS.md` para la ruta y el formato). Para probar sin tocar tu
progreso real: `QZ_SAVE=/tmp/prueba.json cargo run`.

## Modo cenital (RPG en construcción)

```sh
QZ_SCENE=cenital cargo run                      # Tamoanchan cenital: caminar (flechas/WASD), hablar (E/Enter), Esc sale
QZ_SCENE=cenital QZ_ZONA=arena cargo run        # patio de armas con muñecos (QZ_AUTO=pelea: pelea el piloto)
QZ_SCENE=cenital QZ_ZONA=sala5 cargo run        # sala con los cinco enemigos
QZ_SCENE=cenital QZ_HOJA=enemigos cargo run     # hoja de enemigos en sus tres vistas (enemigos2: los de los biomas)
QZ_SCENE=cenital QZ_ZONA=bestias cargo run      # sala con las cinco bestias de los biomas
QZ_SCENE=cenital QZ_ZONA=trampas cargo run      # pasillo de trampas
QZ_SCENE=cenital QZ_BOLSA=xiuhcoatl,atole QZ_MENU=elegir cargo run   # objetos a la bolsa y menú abierto (equipo|elegir|bolsa|estado|opciones)
QZ_SCENE=cenital QZ_SAVE_DIR=/tmp/qz QZ_RANURA=1 cargo run   # guarda en otra carpeta, en la ranura 1 (sin QZ_RANURA ni QZ_ZONA sale la pantalla de ranuras)
QZ_SCENE=cenital QZ_MAZMORRA=9:guardian QZ_FASE=3 cargo run   # Mictlantecuhtli ya en su tercera fase (QZ_FASE=2|3)
QZ_SCENE=cenital QZ_MAZMORRA=2:llave cargo run   # mazmorra del nivel 2, en la sala de la llave (entrada|combate|reto|don|cofre|llave|guardian)
QZ_SCENE=cenital QZ_VIDA=0 QZ_FRAMES=40 QZ_SHOT=shots/c.png cargo run   # captura de "Caíste" (QZ_TITULO=1: de la pantalla de ranuras)
QZ_SCENE=cenital QZ_AUTO=1 QZ_FRAMES=330 QZ_SHOT=shots/c.png cargo run   # recorrido fijo y captura
QZ_SCENE=cenital QZ_ZONA=patio cargo run        # empieza en otra zona (QZ_ZONA=prueba:37,11 = en el tile 37,11)
QZ_SCENE=cenital QZ_HOJA=frente cargo run       # hoja de animaciones del héroe (frente|espaldas|lado)
QZ_SCENE=cenital QZ_ZONA=tamoanchan:9,10 QZ_MIRA=arriba QZ_HABLAR=30 QZ_FRAMES=60 QZ_SHOT=shots/d.png cargo run   # captura de un diálogo
QZ_SCENE=cenital QZ_EQUIP=viento,fuego,jade cargo run   # atavíos: un set para todo o cabeza,capa,arma
```

Los datos de progresión viven en `assets/datos/progresion.ron`. Las zonas a mano viven en `assets/mapas/*.txt`. El formato (cabecera `nombre:` / `bioma: superficie|mictlan1` / `salida A: zona/B` / `aviso 1: texto`,
luego `---` y la cuadrícula) está documentado al inicio de `src/rpg/zone.rs`; una prueba rechaza caracteres o claves
desconocidas y verifica que cada salida llegue a una zona y letra existentes.

Es el RPG del pivote (`docs/definiciones/rpg-cenital.md`), que se construye junto al juego de plataformas hasta reemplazarlo.

Controles del combate cenital: atacar Z/J (3 golpes seguidos; mantener tras el primero carga un giro), esquivar
C/L/Shift/Espacio (justo a tiempo = esquiva perfecta), especial X/K (gasta tonalli), frenesí F/O (con la barra llena), R usa una curación, G cambia la orden del grupo (seguir, atacar, defender, mantener distancia), Q cambia quién lleva el mando, en los diálogos con opciones arriba/abajo elige y E confirma, en las escenas Z sostenida acelera y X salta las ya vistas, M silencia el audio, Esc/I/Tab abre el menú.

## Escenas de depuración y piloto automático

```sh
QZ_SCENE=boss QZ_SHOT=shots/boss.png cargo run          # captura tras 90 frames y sale
QZ_AUTO=1 QZ_SCENE=ambush QZ_FRAMES=2400 QZ_SHOT=shots/a.png cargo run   # pelea sola e imprime un resumen
tools/capturas.sh shots/todo                 # todas las escenas con semilla fija (revisión visual de cada PR)
tools/capturas.sh shots/n nivel1 nivel2      # solo algunas escenas
```

`QZ_EQUIP=quetzal|viento|fuego|jade` viste al personaje con un set completo (capturas del ticket 022).

Con `QZ_SHOT`, la salida de depuración incluye `[debug] rendimiento: fps_medio=… peor_cuadro=…ms` (tiempo real entre cuadros; medir con `QZ_SPEED=1`).

```
```

Escenas: `title`, `refugio`, `diario`, `xolotl`, `jefe6`, `nivel1`…`nivel9`, `aldea`, `habitantes`, `hablar`, `prologo`, `penacho`, `resumen`, `sala`, `puertas`, `bendicion`, `pacto`, `codices`, `jefe3`, `jefe9`, `play`, `build`, `menu`, `equip`, `mictlan`, `ambush`, `temple`, `boss`.

`QZ_GOD=1` (solo depuración) mantiene la vida llena para probar el recorrido completo del descenso.
`QZ_SEED=<n>` fija la semilla de la partida (reproducir una corrida exacta) y `QZ_SPEED=<n>` corre n actualizaciones por
cuadro dibujado (pruebas largas más rápidas). Ejemplo: `QZ_SEED=33 QZ_SPEED=16 QZ_GOD=1 QZ_AUTO=1 QZ_SCENE=jefe9 QZ_FRAMES=30000 QZ_SHOT=shots/v.png cargo run`.
`QZ_AUTO=1` también confirma pantallas fuera de la partida, así que recorre el ciclo completo Partida → Resumen → Tamoanchan → Partida.
Con `QZ_SEED` fijo, el azar del combate también queda fijo. Con `QZ_SPEED>1` (paso fijo de 1/60 s), la misma corrida se repite exacta; con `QZ_SPEED=1` el paso depende del tiempo real de cada cuadro y puede variar.
`QZ_RUNLOG=1` imprime una línea `[partida]` al terminar cada partida (victoria, nivel, tiempo de juego, bajas, combo, huesos, Sol y reviviciones de Xólotl).
Sirve para medir la duración de las partidas (ticket 013).
Con `QZ_AUTO=1` hay además un vigilante: si el piloto pasa 14 400 actualizaciones (unos 4 min a 60 por segundo, contando las elecciones de puerta y bendición) en la misma sala de la misma partida, imprime `TRABA` y la lista de enemigos vivos, guarda la captura si hay `QZ_SHOT` y termina con código de salida 2.
Ejemplo de medición: `QZ_SCENE=refugio QZ_RUNLOG=1 QZ_GOD=1 QZ_AUTO=1 QZ_SEED=21 QZ_SPEED=16 QZ_FRAMES=300000 QZ_SHOT=shots/m.png QZ_SAVE=/tmp/qz.json cargo run`.
