# Pantallas y componentes de UI

El juego es el RPG cenital (`src/rpg/`). Todas sus pantallas se dibujan sobre una vista lógica de 384×216 con la fuente
y los marcos de códice del rediseño.

| Pantalla | Dónde | Qué muestra |
|---|---|---|
| Ranuras | `mod.rs::choose_slot` | Las 3 aventuras: zona, nivel y tiempo jugado, o vacías; aviso si el guardado anterior se respaldó. |
| Mundo | `world.rs::draw_world` | Terreno 3/4, entidades ordenadas por profundidad, luz por zona, marcas rojas de los ataques que vienen. |
| HUD de combate | `combat.rs::draw_fight_hud` | Nombre de la zona; vida, tonalli y frenesí; nivel y experiencia; atajo de curación (R). |
| HUD de grupo | `combat.rs::draw_party_hud` | Abajo a la izquierda: cada miembro con su vida o "caído", y `>` en quien lleva el mando; "Q: cambiar  G: orden". |
| Barra del guardián | `world.rs::draw_boss_hud` | Arriba al centro, con su nombre y su presentación al entrar a la sala. |
| Diálogo | `world.rs::draw_speech` | Caja con retrato (64×64), nombre del color del actor, texto y opciones; "X recordará esto." al elegir. |
| Escena | `world.rs::draw_hud` | Franjas de cine, diálogo con retrato que se escribe poco a poco, fundidos, "Z sostenida: acelerar" y "X: saltar". |
| Menú | `menu.rs::draw` | Equipo (con comparación), Bolsa, Estado (atributos por origen, dones, final alcanzado, récord del día y tiempo por acto), Grupo, Diario y Opciones. |
| Tienda | `shop.rs::draw` | Tianguis (comprar y vender) y artesano (mejorar), con el cacao y el detalle de cada objeto. |
| Ofrenda de un dios | `gifts.rs::draw_offer` | Dones o Códices para elegir dentro de la mazmorra. |
| Caída | `world.rs::draw_hud` | "Caíste" y vuelta al último altar con nivel y equipo. |

## Detalle por ticket

- **Zona:** el terreno 3/4 ocupa toda la pantalla. Arriba a la izquierda va el nombre de la zona y debajo la vida (cuadros rojos).
- **Avisos de disparadores:** placa centrada abajo durante 3 s.
- **Diálogo** (ticket 031): marco ornamental del color del habitante al pie de la pantalla, con su nombre y la línea actual. Una "E" parpadea para avanzar. Si hay alguien al alcance sin diálogo abierto, abajo se lee "E: hablar". Un "!" amarillo flota sobre quien tiene algo nuevo que decir.
- **Fundido negro** de 0.25 s al cambiar de zona.
- **HUD de combate y progreso:** barras de vida, tonalli y frenesí; nivel con barra de experiencia; el consumible del atajo R con cuántos quedan.
- **Menú** (Esc / I / Tab): panel con marco ornamental y pestañas Equipo · Bolsa · Estado · Grupo · Diario · Opciones. Se navega con flechas o WASD, Enter acepta y Esc vuelve o cierra.
  - **Equipo:** al elegir una pieza, la comparación sale a la derecha (verde lo que mejora, rojo lo que empeora).
  - **Bolsa:** lugares usados abajo.
  - **Estado:** tabla de atributos por origen.
  - **Grupo (ticket 047):** los compañeros reclutados, cada uno en el grupo o en la aldea. Enter lleva o deja (a lo más 2; si ya hay 2, sale el primero). A la derecha: nivel, vida, daño, si ataca de cerca o de lejos, y sus habilidades.
  - **Diario (ticket 050):** misiones abiertas (`·`) y cumplidas (`+`). A la derecha, la marcada: quién la dio y dónde, si es secundaria, y su objetivo actual o la rama elegida. Captura: `docs/capturas/050-diario.png`.
- **Tienda (ticket 055):**
  - **Apertura:** al hablar con el pochteca (tianguis) o con el artesano.
  - **Tianguis:** Comprar y Vender, con izquierda/derecha para cambiar.
  - **Artesano:** la lista del equipo con su nivel (`+n`) y el costo de la siguiente mejora.
  - **Detalle:** a la derecha, la descripción, cuántos se tienen y el material.
  - **Avisos:** al pie sale el resultado ("Compraste…", "No te alcanza el cacao.").
  - **Capturas:** `docs/capturas/055-*.png`.
- **Retratos de diálogo (ticket 047):** 64×64 procedurales (la cabeza de la vista de frente, ampliada sobre el color del personaje, con marco dorado), a la izquierda de la caja de diálogo. Hay retrato de Cihuacóatl, el guerrero águila, Mictecacíhuatl, Xólotl, el eco de Ehécatl y los primeros humanos.
- **HUD de grupo (ticket 046):** abajo a la izquierda; se oculta durante los diálogos.
- Capturas de compañeros: `docs/capturas/047-*.png`.
  - Capturas: `docs/capturas/038-menu-*.png`.

## El juego de plataformas anterior

Sus pantallas se retiraron en el ticket 059. Están en la etiqueta git `v-plataformas`.
