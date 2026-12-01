# 049 — Motor de escenas y retratos

## Objetivo
`docs/definiciones/rpg-cenital.md`. H6, HU-6. Intérprete de comandos (mover, mirar, decir, esperar, cámara, fundido, sonido); acelerar y saltar.

## Criterios de aceptación (TDD)
- Pruebas del intérprete: orden y tiempos de los comandos.
- Prueba: una escena vista se puede saltar y deja el mismo estado final que verla.
- Escena de ejemplo; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Intérprete (`src/rpg/scene.rs`):** escenas en `assets/historia/escenas.ron`.
  - **Comandos:** `Mover`, `Mirar`, `Decir`, `Esperar`, `Camara`, `CamaraHeroe`, `Fundido`, `Sonido` y `Efectos`.
  - **Disparadores:** `Inicio`, `EntrarZona`, `Hablar`, `Superar(nivel)` y `Ninguno` (solo con el nuevo efecto del guion `Escena(id)`).
  - **Condiciones y repetición:** las mismas condiciones del guion; con `repite` la escena vuelve a correr.
- **Controles:**
  - `Decir` escribe el texto poco a poco; E lo completa y luego avanza;
  - Z sostenida acelera todo ×3;
  - X salta una escena ya vista y aplica el estado final de cada comando.
- **En el mundo:**
  - durante la escena el jugador no controla al héroe; el héroe sigue a su actor y la cámara a la escena;
  - los actores de escena sustituyen a los del mapa;
  - el HUD de escena trae franjas de cine, retrato, fundido y las ayudas "Z sostenida: acelerar" y "X: saltar";
  - las escenas vistas se guardan.
- **Retratos:** se añadió el de Quetzalcóatl (habla en las escenas). Los demás son del 047.
- **Escena de ejemplo (borrador):** `inicio` corre al empezar una aventura nueva. La cámara arranca en el templo y baja; Cihuacóatl camina hasta el héroe y hablan.
- **Pruebas:**
  - `commands_run_in_order_with_their_times`;
  - `holding_fast_speeds_everything_up`;
  - `skipping_leaves_the_same_final_state_as_watching` (para cada escena del contenido);
  - `every_scene_is_valid` (actores, comandos, sonidos, glifos y que no termine a oscuras);
  - en el mundo:
    - `the_opening_scene_runs_once_moves_the_actors_and_leaves_its_flag`;
    - `a_seen_scene_can_be_skipped_with_the_same_result` (también comprueba que una escena no vista no se salta).
- **Sin terminar (explícito):** `Sonido` aún no suena. El RPG no tiene audio hasta el 056; mientras, el validador revisa los ids y el mundo junta los pedidos en `scene_sounds`.
- **Capturas:**
  - `docs/capturas/049-escena-camara-al-templo.png`
  - `049-escena-actor-caminando.png`
  - `049-escena-habla-el-heroe.png`
- 280 pruebas en verde; clippy limpio.
