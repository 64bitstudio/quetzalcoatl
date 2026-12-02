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

- La primera compilación descarga dependencias y tarda unos minutos.
- No hay assets de imagen ni de sonido: todo el arte y el audio se generan al arrancar (el audio tarda unos 0.1 s).
- Al empezar se elige una de 3 ranuras de aventura.

## Controles

| Acción | Teclas |
|---|---|
| Caminar; sobre un enemigo, atacarlo; sobre un rendido, capturarlo; sobre una persona, altar o boca: hablar, orar o entrar | Clic derecho |
| Habilidades del equipo hacia el cursor: mantener para ver el indicador, soltar para lanzar (el arma da Q W E, el pectoral R, el tocado D, las sandalias F; sin sandalias, F es la ráfaga) | Q W E R D F |
| Usar el consumible / la comida | 1 / 2 |
| Seguir al cursor | Mantener el clic derecho sobre el suelo |
| Hablar, avanzar el diálogo | Enter / Espacio |
| Elegir una opción de diálogo | Arriba / abajo (o W / S) y Enter |
| Orden al grupo (seguir, atacar, defender, mantener distancia) | G |
| Cambiar quién lleva el mando | Tab |
| Escenas: acelerar / saltar las ya vistas | Z sostenida / X |
| Menú | Esc / I |
| Silenciar | M |

## Pruebas (criterio para fusionar un PR)

Este proyecto **no tiene CI** por decisión del Product Owner (2026-11-29). Antes de fusionar cualquier PR se corren en
local:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

## Progreso guardado

- **Aventuras:** hay 3 ranuras en `<datos del usuario>/quetzalcoatl/rpg-1.json`…`rpg-3.json`, más `opciones.json` (pantalla completa, silencio y última ranura).
- **Cuándo se guarda:** al orar en un altar (E), al caer y al avanzar misiones.
- **El juego de plataformas:** su progreso (`save.json`) se respalda una vez en `save.v1.bak` y no se migra (decisión del PO, regla 9).
- **Formato:** en `docs/BASE_DE_DATOS.md`.

## Datos y contenido (archivos de texto validados por pruebas)

| Qué | Dónde |
|---|---|
| Cuenca de México fija (relieve y lugares/obras) | `assets/mundo/cuenca.txt` (64×64, leyenda en `src/mundo/cuenca.rs`) y `assets/mundo/cuenca.ron` |
| Anclas, regiones | `assets/mundo/anclas.ron`, `assets/mundo/regiones.ron` |
| Salas de prueba del combate y las trampas (las zonas de la historia por zonas se retiraron en el 067) | `assets/mapas/*.txt`. El formato está al inicio de `src/rpg/zone.rs`: `nombre:`, `bioma:`, `salida A: zona/B`, `aviso 1:`, `presencia c: [condiciones]`, `obra x,y anchoxalto K: [condiciones]`, luego `---` y la cuadrícula. |
| Guion: actores y diálogos del mundo abierto | `assets/historia/actores.ron`, `fundacion.ron` |
| Escenas | `assets/historia/escenas.ron` |
| Misiones | `assets/historia/misiones.ron` |
| Reloj del mundo | `assets/datos/reloj.ron` |
| Rangos por cautivos | `assets/datos/rangos.ron` |
| Habilidades (y qué pieza da cuál: `objetos.ron`) | `assets/datos/habilidades.ron` |
| Prólogo: el caracol | `assets/historia/prologo.ron`, `assets/mapas/huesos.txt` |
| Era de la fundación | `assets/historia/fundacion.ron`, `misiones.ron`, `escenas.ron`, `habitantes.ron` |
| Códice-glosario | `assets/historia/codice.ron` |
| Progresión, objetos, materiales y tianguis, compañeros | `assets/datos/progresion.ron`, `objetos.ron`, `companeros.ron` |

## Variables de depuración

Todas se combinan con `cargo run`. Con `QZ_SHOT=ruta.png` el juego captura la pantalla tras `QZ_FRAMES` cuadros (90 por
omisión) y sale. En las capturas no se carga el audio.

```sh
QZ_ZONA=sala5:19,10 QZ_MIRA=arriba cargo run     # empezar en una sala de prueba (y tile): arena|sala5|bestias|trampas|patio|prueba
QZ_MAZMORRA=9:guardian QZ_FASE=3 cargo run       # entrar a una mazmorra (sala = entrada|combate|reto|don|cofre|llave|guardian); jefe en su fase 2 o 3
QZ_AUTO=pelea cargo run                          # el piloto pelea (QZ_AUTO=1: recorrido fijo)
QZ_SAVE_DIR=/tmp/qz QZ_RANURA=1 cargo run         # guardar en otra carpeta, en la ranura 1 (sin QZ_RANURA ni QZ_ZONA sale la pantalla de ranuras; QZ_TITULO=1 la fuerza)
QZ_HOJA=frente|espaldas|lado|enemigos|enemigos2|companeros cargo run   # hojas de arte
QZ_HOJA=iso QZ_SHOT=hoja.png cargo run --release  # hoja de personajes isométricos (8 direcciones y animaciones, 065)
QZ_MENU=equipo|elegir|bolsa|estado|grupo|diario|opciones cargo run     # menú abierto
QZ_BOLSA=xiuhcoatl,atole QZ_EQUIP=viento,fuego,jade cargo run          # objetos a la bolsa; atavíos (cabeza,capa,arma)
QZ_GRUPO=cihuacoatl,aguila QZ_LIDER=1 QZ_CAIDO=1 cargo run             # compañeros; uno al mando; el héroe caído
QZ_BANDERAS=acto:2,trato_mictlan:1 QZ_MISIONES=ofrenda QZ_VISTOS=c01 cargo run   # banderas, misiones abiertas, diálogos vistos
QZ_ESCENA=inicio QZ_ESCENA_VISTA=1 QZ_AVANZA=90 cargo run                # correr una escena (dándola por vista; avanzar cada n cuadros)
QZ_HABLAR=30 cargo run                           # pulsar "hablar" en ese cuadro
QZ_TIENDA=tianguis|artesano cargo run            # abrir una tienda
QZ_VIDA=0 cargo run                              # vida inicial (captura de "Caíste")
QZ_SEED=7 cargo run                              # semilla del mundo abierto y de las mazmorras de la partida
QZ_HORA=23 cargo run --release                   # el reloj del mundo a esa hora (la noche, 069)
QZ_GUERREROS=2 QZ_RENDIDOS=1 QZ_CAUTIVOS=3 cargo run --release   # guerreros, rendidos y cautivos para probar la captura (071)
QZ_BOCA=1 cargo run --release                    # frente a la boca del Mictlán, en Chapultepec (072)
QZ_PROLOGO=1 QZ_DIOS=1 QZ_AUTO=prologo cargo run --release   # el prólogo de los huesos con su piloto, sin daño (073)
QZ_ESCENA=inicio QZ_DIOS=1 QZ_AUTO=era cargo run --release    # la era de la fundación con su piloto (074)
QZ_PROLOGO=1 QZ_AUTO=tramo QZ_SHOT=/tmp/x.png QZ_FRAMES=99999999 cargo run --release   # el tramo completo con su medición (076)
cargo test medir_tramo -- --ignored --nocapture   # duración y dificultad del tramo con 3 semillas (076)
QZ_ISO=1 cargo run --release                     # motor isométrico del mundo abierto (060): Tenochtitlan, flechas para caminar
QZ_ISO=1 QZ_AUTO=1 QZ_SEGUNDOS=12 cargo run --release   # el héroe camina solo; al salir imprime horneado, memoria y fps
QZ_ISO=mundo QZ_SEED=21 cargo run --release        # el mundo abierto generado (061); QZ_INICIO=tx,ty para aparecer en otra casilla
QZ_ISO=mundo QZ_AUTO=recto QZ_SEGUNDOS=30 cargo run --release   # caminata recta que cruza trozos (medición)
QZ_ISO=piezas|obras|agua cargo run --release      # láminas de piezas para revisión (062): flora, obras en tierra, obras en el agua
QZ_ISO=mundo QZ_BANDERAS=templo_de_piedra,chinampas_tenochtitlan,calzada_iztapalapa cargo run --release   # obras de la era (063)
QZ_MAPA=mundo.png QZ_SEED=21 cargo run --release   # vista cenital del mundo abierto, una casilla por píxel
QZ_ISO=mundo QZ_LUGAR=Tula cargo run --release     # aparecer junto a un lugar o ancla (Teotihuacan, Tula, Xochicalco, Cholula...)
QZ_ISO=mundo QZ_MAPA_ABIERTO=1 cargo run --release # con el mapa del mundo abierto (en el juego: tecla M)
```

## La historia por zonas anterior

Hasta el ticket 067 el RPG era cenital, por zonas: Tamoanchan como aldea, la historia en 3 actos, Tollan, Tlalocan y
Teotihuacan. Desde el 067 una partida nueva empieza en el mundo abierto (Tenochtitlan, 1325) y aquella versión
completa está en la etiqueta git `v-zonas` (`git checkout v-zonas`). Las mazmorras del Mictlán y las salas de prueba se
conservan.

## El juego de plataformas anterior

Se retiró del código en el ticket 059. Su versión completa, con sus escenas de depuración y su documentación, está en
la etiqueta git `v-plataformas` (`git checkout v-plataformas`).
