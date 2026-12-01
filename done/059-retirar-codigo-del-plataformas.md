# 059 — Retirar el código del juego de plataformas

## Objetivo
Decisión del PO (2026-12-01, revisión final del pivote, `docs/PENDIENTES.md` punto 3): borrar los módulos del juego de
plataformas, que desde el 058 ya no es el juego por omisión. Su versión completa queda en la etiqueta git
`v-plataformas`. Se conservan los módulos que usa el RPG (arte, lienzo, fuente, luz, marcos, RNG, calendario, dones,
Códices, objetos, sprites, terreno y ruido), moviendo al RPG lo poco que use de los demás.

## Criterios de aceptación (TDD)
- `cargo run` abre el RPG; `QZ_JUEGO=plataformas` ya no existe (se documenta la etiqueta).
- No queda ningún módulo del plataformas sin uso en `src/`.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.
- Documentación sin referencias a cómo correr el plataformas, salvo la etiqueta.

## Hecho
- **`main.rs`:** solo arranca el RPG. Se borraron los 22 módulos del plataformas y su herramienta de capturas: `game`, `player`, `combat`, `level`, `rooms`, `descent`, `hazards`, `boss`, `run`, `village`, `refuge`, `xolotl`, `flow`, `ui`, `render`, `meta`, `dialogue`, `choice`, `debug`, `tests`, `biomes`, `audio` y `tools/capturas.sh`.
- **Lo que usaba el RPG de esos módulos:**
  - `fit_scale` pasó a `art.rs`, con su prueba;
  - `scenery.rs` quedó solo con el ruido (`fbm`);
  - `terrain.rs` quedó solo con el material de roca (`rock_at`, `no_repeat`, `Style`, `TileSrc` con rampa y estilo);
  - el teclado simulado del piloto del plataformas (`game::auto`) era código muerto en el RPG y se quitó.
- **Módulos compartidos:** de `boons`, `calendar`, `canvas`, `codex`, `codice`, `items`, `light` y `sprites` se quitó lo que solo usaba el plataformas, guiado por el compilador. Entre otras cosas:
  - las descripciones de los dones, que hablaban de controles del plataformas;
  - los signos y Soles del Tonalli antiguo;
  - los numerales vigesimales;
  - el banco de sprites del plataformas.
- **Pruebas:**
  - el RPG conserva sus **174 pruebas** (las mismas antes y después);
  - se quitaron las 100 que probaban el plataformas;
  - dos pruebas de la luz se reescribieron sin el ambiente por nivel del plataformas;
  - total: 208 en verde; clippy limpio.
- **Documentación:** README, `docs/README.md`, ARQUITECTURA, COMPONENTES y BASE_DE_DATOS ya no explican cómo correr el plataformas; remiten a la etiqueta `v-plataformas`. BASE_DE_DATOS empieza por el guardado del RPG.
- **Captura:** `docs/capturas/059-arranque-sin-plataformas.png` (Tamoanchan arrancando sin el plataformas).
