# 004 — Sistema de bendiciones v1 (5 dioses, rarezas, duales, pactos)

## Objetivo
Bendiciones orientadas a datos con puntos de enganche en el combate (HU-2, HU-3 y decisión técnica 4 de docs/definiciones/roguelite-mictlan.md): Ehécatl, Tláloc, Xiuhtecuhtli, Coatlicue y pactos malditos de Tezcatlipoca. Incluye migrar como bendiciones las habilidades del árbol actual (Serpiente de fuego, Torbellino, Fuego Nuevo, escudo, Renacer, doble salto).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Elección de 3 opciones del dios de la puerta, con rareza y descripción.
- Cada dios modifica una acción distinta del moveset; tests unitarios de cada enganche (`al_golpear`, `al_esquivar`, `al_matar`, `al_recibir_daño`, `al_lanzar`).
- Al menos 4 bendiciones duales con sus requisitos (test de elegibilidad).
- Pactos de Tezcatlipoca: se pueden aceptar o rechazar; la maldición se ve en el HUD.
- Las bendiciones se pierden al terminar la partida.

## Hecho
- `src/boons.rs`: catálogo de **31 bendiciones** con 4 rarezas (x1, x1.5, x2, x3 sobre su valor):
  - **Ehécatl, esquiva (6):** Paso del viento, Ráfaga cortante, Doble salto, Pies ligeros, Torbellino, Esquiva divina.
  - **Tláloc, ataque (5):** Rayo de Tláloc, Tormenta encadenada, Lluvia fértil, Granizo, Diluvio.
  - **Xiuhtecuhtli, especial y fuego (6):** Serpiente de fuego, Filo ardiente, Combustión, Fuego Nuevo, Brasa eterna, Serpiente doble (requiere Serpiente de fuego).
  - **Coatlicue, lanzador, clavado y defensa (6):** Falda de serpientes, Clavado sísmico, Piel de jade, Escudo de jade, Renacer, Sangre preciosa.
  - **Pactos de Tezcatlipoca (4), con maldición visible:** Espejo humeante (+1 de daño recibido), Noche sin luna (sin curación hasta el siguiente nivel), Corazón de jaguar (-1 vida máxima), Humo negro (combo frágil).
  - **Duales (4):** Huracán, Lluvia de fuego, Serpiente de lava, Vendaval de tierra.
- **Puntos de enganche puros** con prueba unitaria cada uno: `on_hit`, `on_dodge`, `on_kill`, `on_hurt`, `on_launch`, `on_slam`; además `stat_mods` (entra en `compute_stats`), `can_heal`, `frenzy_gain`, `frenzy_time` y `frenzy_heals`.
- **Integración en el combate:**
  - Rayos que caen del cielo, encadenados y con bono contra enemigos mojados (`Enemy.wet`).
  - Críticos, con el contraataque x3 de Esquiva divina.
  - Mordida de serpientes y levantamiento en área al lanzar; radio y daño extra y quemadura al clavar.
  - Vendaval y tormenta al esquivar; doble Xiuhcóatl.
  - Maldiciones de daño, de combo y de curación. **Toda curación pasa por `Game::heal`**: cacao, altar, robo de vida, Sangre preciosa, racha de combo, frenesí y regeneración.
- **Migración:** las 12 habilidades del árbol existen como bendiciones (`Build::grants`); `Game::power(Skill)` acepta ambas fuentes hasta el ticket 006.
- **Recompensas nuevas:** `Bendicion(dios)` y `Pacto` (desde el nivel 2). La primera sala de cada nivel siempre da una bendición. El orbe del dios abre `choice.rs`, que pausa el juego: 3 opciones, o 2 + "Rechazar" en los pactos. Las ofertas son deterministas por semilla, sala y bendiciones ya tomadas.
- **UI:** íconos de los 5 dioses, cartas de elección, pestaña "Bendiciones" en el menú (con dios dominante y maldiciones), gemas de bendiciones y maldiciones en el HUD.
- **Pruebas:** `cargo test` 57/57 (41 previas + 14 de `boons` + 1 de recompensas en `rooms` + 1 de estadísticas reales con bendiciones). `clippy` estricto limpio.
- **Prueba de humo:** la semilla 22 con piloto llegó al nivel 5 con 179 bajas en 60 000 frames, sin panics; antes, en 120 000 frames, solo alcanzaba el nivel 3.
- Revisión visual: capturas de elección de bendición (Tláloc), pacto (Tezcatlipoca) y combate con gemas en el HUD.
- **Pendientes registrados:** balance de los valores iniciales (ticket 013) y el tianguis (tienda), que no está en ningún ticket.
