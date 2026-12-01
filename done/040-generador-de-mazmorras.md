# 040 — Generador de mazmorras llave y candado

## Objetivo
`docs/definiciones/rpg-cenital.md`. H4, HU-4, D3. Grafo de salas con semilla, llaves, ciclos y guardián.

## Criterios de aceptación (TDD)
- Prueba: misma semilla, misma mazmorra.
- Prueba sobre 1,000 semillas por nivel: el guardián es alcanzable y cada llave se alcanza antes de su puerta.
- Prueba: 8–14 salas, al menos 1 de reto y 1 de don.
- Prueba: repetir una mazmorra superada usa otra semilla.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/dungeon.rs`, generador puro "llave y candado":**
  - árbol de salas con semilla;
  - guardián en la sala más lejana;
  - 1 candado (2 desde el nivel 4) en el camino al guardián, cada uno en una puerta que deja una sala libre para su llave antes del candado;
  - hasta 2 ciclos dentro de una misma región;
  - tipos de sala: entrada, combate, reto, don, cofre, llave y guardián;
  - 8–14 salas, más en los niveles hondos;
  - `dungeon_seed(base, nivel, visita)` cambia con cada visita.
- **`src/rpg/rooms.rs`:** cada sala es una zona de 24×15.
  - **Puertas:** de 2 tiles; los candados son puertas de piedra con disco de jade.
  - **Entrada:** escalera de vuelta a Tamoanchan.
  - **Enemigos:** de la tabla del nivel; muchos en el reto, pocos en el cofre, un élite en el guardián.
  - **Objetos:** cofre y llave.
- **`src/rpg/delve.rs`:**
  - el portal del templo de Tamoanchan entra al siguiente nivel sin superar;
  - las salas se construyen al vuelo;
  - llaves, cofres (equipo que falta o consumible, más cacao) y candados que se abren al llegar con la llave;
  - las salas limpias no se vuelven a poblar;
  - vencer al guardián marca el nivel como superado y guarda la partida;
  - salir a Tamoanchan olvida la mazmorra.
- **Provisional, a propósito (lo completan otros tickets):**
  - Interiores generados con pilares y vasijas: los bloques diseñados por bioma son del **041**.
  - Los 9 niveles usan la paleta de `mictlan1`: las paletas por bioma son del **041**.
  - La sala de don está vacía: los dones son del **042**.
  - El guardián es un enemigo élite: los guardianes de verdad son del **043**.
- **Pruebas:**
  - En `dungeon`:
    - `the_same_seed_builds_the_same_dungeon`;
    - `over_1000_seeds_per_level_the_guardian_is_reachable_and_keys_come_before_their_locks`: 9,000 mazmorras, con puertas simétricas y todas las salas alcanzables;
    - `between_8_and_14_rooms_with_a_challenge_and_a_gift`;
    - `repeating_a_cleared_dungeon_uses_another_seed`.
  - En `rooms`:
    - `every_room_of_many_dungeons_builds_and_its_doors_connect`;
    - `a_locked_door_becomes_an_exit_once_opened`.
  - En `delve`:
    - `the_temple_portal_leads_into_the_next_level_of_the_mictlan`;
    - `a_key_opens_its_lock_and_beating_the_guardian_clears_the_level`;
    - `a_cleared_room_stays_empty_when_you_come_back`;
    - `chests_give_something_you_lack`.
- **Hallazgo:** en la primera versión, cuando un candado no tenía sala para su llave, se quitaba y la numeración de llaves quedaba desfasada; a veces no quedaba ningún candado. Lo atrapó la prueba de 1,000 semillas. Ahora el candado se pone solo en una puerta que deja lugar para su llave.
- **Depuración:** `QZ_MAZMORRA=nivel[:sala]`.
- **Capturas:** `docs/capturas/040-sala-de-la-llave.png`, `040-cofre.png` y `040-guardian.png`.
- 220 pruebas en verde; clippy limpio.
