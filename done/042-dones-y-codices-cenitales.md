# 042 — Dones y Códices adaptados a cenital

## Objetivo
`docs/definiciones/rpg-cenital.md`. H4, D4. Revisión uno por uno; Coatlicue pasa a la carga y la defensa; se reemplazan los Códices que dependían de la gravedad.

## Criterios de aceptación (TDD)
- Tabla en el ticket de cada don y Códice: se queda, se adapta o se reemplaza.
- Pruebas de cada enganche y regla en verde.
- Elección de dones en la sala de don funcionando; captura.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **`src/rpg/gifts.rs`:**
  - Reutiliza el catálogo, las rarezas, las ofertas y los enganches puros de `boons.rs` y `codex.rs`, sin cambiarlos.
  - Para cada uno de los 31 dones y 13 Códices da su estado (se queda, se adapta o se reemplaza) y su texto en el modo cenital. Lo que dependía del eje vertical se adaptó: **Coatlicue gobierna la carga (el giro) y la defensa**.
  - La oferta de un dios: 3 dones (2 si son pactos de Tezcatlipoca, que aparece desde el nivel 3).
- **`src/rpg/gift_fx.rs`, motor de efectos en el combate cenital:**
  - **Daño:** plano, multiplicador, crítico; el Códice de Obsidiana hace crítico cada quinto golpe.
  - **Contraataque:** ×2, o ×3 con Esquiva divina.
  - **Rayos y cadena:** rayo del remate y rayos en cadena; mojado con su bono; los rayos queman con Lluvia de fuego.
  - **Fuego:** quemaduras con tics y Brasa eterna; explosión de la Combustión.
  - **Esquiva:** vendaval de la esquiva, cortes al atravesar, huracán y Plumas de quetzal (esquiva más lejana).
  - **Escudo y renacer:** escudo de jade (absorbe un golpe, se recarga en 8 s); Renacer, una vez por mazmorra.
  - **Especial:** Xiuhcóatl (sencilla o doble), remolino y lluvia de fuego.
  - **Giro cargado:** serpientes, mayor alcance, quema y jala a los enemigos.
  - **Al derrotar:** curar, sumar tonalli, rayo del Códice de la Lluvia, alargar el frenesí.
  - **Pactos y maldiciones:** +1 de daño, sin curación en la mazmorra, -4 de vida, la barra de frenesí se vacía al recibir daño.
  - **Códices:** Espejo, Jaguar, Viento, Luna, Maíz, Sol, Huesos y Ehécatl con sus reglas cenitales.
- **Dónde se obtienen:**
  - La **sala de don** tiene una ofrenda (`Q`). Al pisarla se abre la oferta del dios, se elige con izquierda/derecha y Enter, y Esc la deja para después. Hay una por sala.
  - **Superar una sala de reto** da un Códice.
  - Un **cofre** a veces guarda un Códice.
  - Todo se pierde al salir de la mazmorra o al caer.
- **Menú → Estado:** muestra los dones y Códices de la mazmorra.
- **Pruebas:**
  - `every_boon_and_codex_has_a_top_down_text_with_glyphs`: ninguno habla de saltos ni de clavados, y los que dependían del eje vertical no quedan igual.
  - `an_offer_brings_options_from_one_god_and_codices_do_not_repeat`.
  - `the_jade_skin_text_matches_the_life_it_gives`.
  - `the_lightning_of_tlaloc_strikes_on_the_finisher_and_chains_wet_targets`.
  - `burning_ticks_and_combustion_makes_the_burning_dead_explode`.
  - `dodging_with_the_wind_hurts_whoever_is_near`.
  - `the_jade_shield_absorbs_one_hit_and_rebirth_saves_you_once`.
  - `jade_skin_adds_life_and_pacts_bring_their_curses`.
  - `the_obsidian_codex_makes_every_fifth_hit_critical_and_the_moon_doubles_on_stunned`.
  - `the_gift_room_offers_a_boon_and_leaving_the_dungeon_loses_it`.
  - `clearing_a_challenge_room_grants_a_codex`.
  - Siguen en verde las pruebas de los enganches puros de `boons.rs` y `codex.rs`.
- **Hallazgo en la revisión de capturas:** Piel de jade decía "+2 de vida" pero daba +6, porque aquí cada corazón vale 3 de vida. El texto ahora muestra lo real y una prueba lo cuida.
- **Pendiente de balance (058):** los valores vienen del juego anterior y no se han probado jugando en cenital.
- **Capturas:** `docs/capturas/042-oferta-coatlicue.png`, `042-oferta-xiuhtecuhtli.png` y `042-ofrenda.png`.
- 234 pruebas en verde; clippy limpio.

### Tabla de adaptación (de `src/rpg/gifts.rs`)

| Don o Códice | Estado | Texto cenital |
|---|---|---|
| PasoDelViento | se queda | Cada esquiva suelta un vendaval alrededor que hace {n} de daño. |
| RafagaCortante | se queda | Tu esquiva corta a quien atraviesas: {n} de daño. |
| DobleSalto | se reemplaza | Plumas de quetzal: tu esquiva llega 50% más lejos. |
| PiesLigeros | se queda | +{n}% de velocidad y la esquiva se recarga más rápido. |
| Torbellino | se adapta | Tu especial deja un remolino a tu alrededor 3 s que destroza a quien se acerque. |
| EsquivaDivina | se queda | La esquiva perfecta da {n} de tonalli y el contraataque pega x3. |
| RayoDeTlaloc | se queda | El tercer golpe de cada combo llama un rayo: {n} de daño. |
| TormentaEncadenada | se queda | Tus golpes tienen {n}% de saltar como rayo a 2 enemigos cercanos. |
| LluviaFertil | se queda | Cada enemigo derrotado tiene {n}% de curarte 2 de vida. |
| Granizo | se queda | +{n} de daño a tus golpes. |
| Diluvio | se queda | Tus golpes mojan; los rayos hacen {n}% más daño a los mojados. |
| SerpienteDeFuego | se adapta | Tu especial lanza además una Xiuhcóatl que quema. +{n} de daño. |
| FiloArdiente | se queda | Tus golpes queman y hacen +1 de daño. |
| Combustion | se queda | Los enemigos que mueren quemándose explotan. |
| FuegoNuevo | se adapta | Tu especial hace caer fuego del cielo frente a ti. |
| BrasaEterna | se queda | Las quemaduras hacen x{n} de daño. |
| SerpienteDoble | se adapta | La Xiuhcóatl de tu especial sale de dos en dos. |
| FaldaDeSerpientes | se adapta | Tu giro cargado suelta serpientes que muerden: +{n} de daño. |
| ClavadoSismico | se adapta | Tu giro cargado abarca más y hace +{n} de daño. |
| PielDeJade | se queda | +{n} de vida máxima. |
| EscudoDeJade | se queda | Un escudo absorbe un golpe; se recarga en 8 s. |
| Renacer | se queda | Al caer en la mazmorra, renaces una vez con la mitad de vida. |
| SangrePreciosa | se queda | Cada enemigo derrotado da 10 de tonalli y puede curarte. |
| EspejoHumeante | se queda | +60% de daño. Pacto: recibes +1 de daño por golpe. |
| NocheSinLuna | se queda | El frenesí se llena el doble de rápido. Pacto: no te curas en esta mazmorra. |
| CorazonDeJaguar | se queda | 20% de golpes críticos (x2). Pacto: -4 de vida máxima. |
| HumoNegro | se adapta | El frenesí dura 12 s y te cura. Pacto: recibir daño vacía la barra de frenesí. |
| Huracan | se queda | Al esquivar, rayos caen sobre los enemigos cercanos: {n} de daño. |
| LluviaDeFuego | se queda | Tus rayos queman. |
| SerpienteDeLava | se adapta | Tu giro cargado deja a los enemigos ardiendo. |
| VendavalDeTierra | se adapta | Tu giro cargado jala a los enemigos cercanos hacia ti. |
| Espejo | se queda | Tras una esquiva perfecta, el siguiente don que tomes se duplica. |
| Serpiente | se adapta | El tercer golpe del combo aturde 0.6 s. |
| Jaguar | se adapta | Recibir daño ya no te frena, pero curas la mitad. |
| Lluvia | se queda | Cada enemigo que muere suelta un rayo sobre el más cercano. |
| Viento | se adapta | Tu esquiva se recarga al instante, pero cuesta 10 de tonalli. |
| FuegoNuevo | se queda | Durante el frenesí, cada enemigo derrotado lo alarga 1 s. |
| Obsidiana | se queda | Cada quinto golpe es crítico. |
| Colibri | se reemplaza | Cada esquiva deja una ráfaga donde empezó: 2 de daño. |
| Luna | se adapta | Los enemigos aturdidos reciben el doble de daño. |
| Maiz | se queda | Limpiar una sala sin recibir daño da +4 de vida máxima (hasta +12). |
| Huesos | se reemplaza | El cacao vale el doble, pero los consumibles curan la mitad. |
| Sol | se adapta | Si limpias una sala en menos de 30 s, sus enemigos dan el doble de experiencia. |
| Ehecatl | se adapta | El tercer golpe del combo lanza una cuchilla de viento. |
