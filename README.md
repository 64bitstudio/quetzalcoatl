# Quetzalcóatl — La Serpiente Emplumada

RPG de acción en vista cenital (3/4, estilo Zelda / Secret of Mana) hecho en Rust con [macroquad](https://macroquad.rs).
Quetzalcóatl baja al Mictlán por los huesos preciosos de la gente del cuarto sol para que Cihuacóatl los muela y nazca la
humanidad del Quinto Sol (*Leyenda de los Soles*). Por el camino recluta compañeros y toma decisiones que cambian
misiones, compañeros y el final, uno de tres.

Todo el arte (sprites en 4 direcciones, terreno, retratos, fuente) y el audio (temas por región y jefe, efectos) se
generan en código al arrancar: no hay assets externos de imagen ni de sonido. El guion, las misiones, los mapas a mano y
los datos de equilibrio son archivos de texto en `assets/`, validados por pruebas.

> El juego anterior (plataformas roguelite) se retiró del código en el ticket 059; su versión completa está en la
> etiqueta git `v-plataformas` (`git checkout v-plataformas`).

## Correr

```sh
cargo run --release
```

- Requiere Rust estable (`rustup`).
- El arte se dibuja a 768×432 (lógica de juego en 384×216) y se escala en enteros; la ventana es de 1280×720 y se
  puede redimensionar.
- Al arrancar se elige una de 3 ranuras de aventura.

## Controles

| Acción | Teclas |
|---|---|
| Moverse (8 direcciones) | Flechas / WASD |
| Atacar (combo de 3; mantener = golpe cargado y giro) | Z / J |
| Esquivar (justo a tiempo = esquiva perfecta: cámara lenta y contraataque) | C / L / Shift / Espacio |
| Especial (con el tonalli lleno) | X / K |
| Frenesí (con la barra llena) | F / O |
| Usar una curación | R |
| Hablar, orar en un altar (guarda), avanzar texto | E / Enter |
| Elegir una opción de diálogo | Arriba / abajo y E |
| Orden al grupo (seguir, atacar, defender, mantener distancia) | G |
| Cambiar de líder del grupo | Q |
| En escenas: acelerar / saltar (si ya se vio) | Z sostenida / X |
| Menú: Equipo, Bolsa, Estado, Grupo, Diario, Opciones | Esc / I / Tab |
| Silenciar | M |

## Cómo se juega

- **Historia en 3 actos.** Se juega en Tamoanchan, en las regiones de superficie (Tollan, el borde de Tlalocan y
  Teotihuacan) y en los 9 niveles del Mictlán.
  - Las escenas tienen diálogos con retrato.
  - Siete decisiones mayores llevan a uno de **3 finales**.
  - El diario lleva la misión principal de cada acto y **17 misiones secundarias**, 7 de ellas con ramas.
- **Grupo.** Quetzalcóatl y hasta 2 compañeros con IA, que se pueden mandar o controlar:
  - **Xólotl:** mordida y aullido.
  - **Cihuacóatl:** curación y molienda de huesos.
  - **Guerrero águila:** átlatl, lluvia de dardos y grito de guerra.
  - **Mictecacíhuatl:** maldición y abrazo de la muerte. Solo se une según tus decisiones.

  Si cae el líder, el control pasa a quien siga en pie, y la derrota llega solo si cae todo el grupo.
- **Mazmorras.** Cada nivel del Mictlán se genera al entrar: salas de combate, reto, cofre, llaves y candados, el
  ofrecimiento de un dios y un guardián.
  - Dentro, los **dones** de los dioses y los **Códices** cambian tu forma de pelear; se pierden al salir.
  - Al caer vuelves al último altar con tu nivel y tu equipo, pero pierdes la mitad del cacao.
- **Progresión.**
  - Subes de nivel (hasta el 30) y equipas 5 ranuras (arma, cabeza, capa, pectoral y sandalias); las tres visibles
    cambian el aspecto del personaje.
  - En el **tianguis** compras y vendes con cacao. El **artesano de obsidiana** mejora el equipo con materiales
    (obsidiana, plumas de quetzal y jade).
  - Tamoanchan crece con la historia: llegan habitantes y se levantan edificios.
- **Mazmorra del día.** Desde el acto 2, el tonalpouhqui abre el camino del día: la misma mazmorra para todos en esa
  fecha, con récord local. No afecta la historia.

## Guardado

Cada aventura es un JSON en `<datos del usuario>/quetzalcoatl/rpg-N.json`.

- Se guarda al orar en un altar, al caer y al avanzar misiones.
- El formato está en [`docs/BASE_DE_DATOS.md`](docs/BASE_DE_DATOS.md).
- La pestaña Estado muestra el tiempo jugado por acto (registro de partida).

## Pruebas

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

Las pruebas cubren:

- la lógica pura: combate, IA, A*, generador de mazmorras, guion, escenas, misiones, finales, economía y audio;
- los validadores de contenido: referencias, alcanzabilidad, banderas y glifos;
- pilotos automáticos que juegan la historia completa hasta cada uno de los 3 finales, cada misión secundaria por cada
  rama, y las 9 mazmorras sin modo dios para medir la duración.

## Documentación

- [`docs/README.md`](docs/README.md): instalación, variables de depuración y capturas.
- [`docs/ARQUITECTURA.md`](docs/ARQUITECTURA.md): cómo se comunican las partes.
- [`docs/COMPONENTES.md`](docs/COMPONENTES.md): pantallas y HUD.
- [`docs/BASE_DE_DATOS.md`](docs/BASE_DE_DATOS.md): guardado y datos.
- [`docs/definiciones/rpg-cenital.md`](docs/definiciones/rpg-cenital.md): la definición del RPG.
- [`docs/historia/`](docs/historia): resumen de cada acto y de las secundarias para revisión.
- [`docs/PENDIENTES.md`](docs/PENDIENTES.md): lo que queda por revisar.
- Tickets: `pending/`, `in-process/` y `done/`.
