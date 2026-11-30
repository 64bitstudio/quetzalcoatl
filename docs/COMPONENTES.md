# Pantallas y componentes de UI

| Pantalla | Dónde | Qué muestra |
|---|---|---|
| Título | `ui.rs::draw_title` | Logo, personaje animado, historia, controles |
| HUD | `ui.rs::draw_hud` / `draw_combat_hud` | Vida, tonalli, nivel/XP, frenesí, equipo, combo, estado de emboscada |
| Menú (Tab) | `ui.rs::draw_menu` | Tu build: bendiciones, maldiciones y Códices |
| Caída | `ui.rs::draw_dead` | Animación "Has caído" antes del resumen |
| Letreros del prólogo | `render.rs::draw_signs` | Estaca con amate; el texto del tutorial aparece al acercarse |
| Tamoanchan | `refuge.rs::draw_refuge` | Aldea ilustrada que crece + menú: Descender, Crear habitantes (costo y desbloqueo), Hablar (con "¡nuevo!"), Arma y atavíos; cuadro de diálogo |
| Puertas | `render.rs::draw_doors` | Arco con cabezas de serpiente; encima, ícono y nombre de la recompensa (o "Nivel N"); "Arriba / E: entrar" al pararse frente a una abierta |
| Elección de bendición/pacto | `choice.rs::draw_choice` | 3 cartas (2 en pactos + "Rechazar") con ícono del dios, rareza, descripción y maldición |
| HUD del descenso | `ui.rs::draw_hud` | "NIVEL n - SALA r/total" y huesos de la partida, arriba al centro |
| Peligros | `hazards.rs::draw_hazards` | Cerros con grietas de aviso, navajas que destellan antes de brotar, estandarte con aura y barra de vida, blanco rojo de flechas, respiradero que brilla antes del humo |
| Agua | `render.rs::draw_world` | Tile translúcido con oleaje animado (más oscuro en el nivel 8) |
| Oscuridad (nivel 8) | `light.rs` (ambiente casi negro) + aura en `render.rs::gather_lights` | Solo se ve lo que alumbra Quetzalcóatl, los proyectiles y las recompensas (ticket 017) |
| HUD: Xólotl | `ui.rs::draw_hud` | Silueta de xolo y reviviciones que le quedan en el nivel (gris si ya no) |
| Xólotl en el mundo | `xolotl.rs::draw_xolotl` | Xoloitzcuintle gris con collar de jade (correr, saltar, morder, quieto) detrás del jugador; círculo ámbar sobre el enemigo marcado |
| HUD: bendiciones y Códices | `ui.rs::draw_hud` | Gemas del color de cada dios, marcas de amate por Códice y maldiciones activas en morado |
| Aviso de guardado | `ui.rs::draw_save_msg` | En título y Tamoanchan si el guardado estaba dañado (se respaldó) o no se pudo escribir |
| Resumen | `ui.rs::draw_resumen` | Al morir o ganar: burla de Mictlantecuhtli, lugar alcanzado, huesos rescatados/conservados, tiempo, bajas, combo, bendiciones/Códices, semilla |

Con el pivote a roguelite se agregan Tamoanchan, elección de puertas/bendiciones y resumen de partida (ver definición).
