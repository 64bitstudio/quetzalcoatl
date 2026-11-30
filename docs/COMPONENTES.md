# Pantallas y componentes de UI

| Pantalla | Dónde | Qué muestra |
|---|---|---|
| Título | `ui.rs::draw_title` | Logo, personaje animado, historia, controles |
| HUD | `ui.rs::draw_hud` / `draw_combat_hud` | Vida, tonalli, nivel/XP, frenesí, equipo, combo, estado de emboscada |
| Menú (Tab) | `ui.rs::draw_menu` | Tu build: bendiciones, maldiciones y Códices |
| Caída | `ui.rs::draw_dead` | Animación "Has caído" antes del resumen |
| Selector de atavíos | `ui.rs::draw_outfit` | En Tamoanchan: arma sagrada, cabeza y capa (arriba/abajo, izq/der) con su descripción; se guarda |
| Letreros del prólogo | `render.rs::draw_signs` | Estaca con amate; el texto del tutorial aparece al acercarse |
| Tamoanchan (provisional) | `ui.rs::draw_tamoanchan` | Refugio entre partidas: estadísticas guardadas (descensos, victorias, mejor combo, bajas), Enter para descender, Esc al título |
| Puertas | `render.rs::draw_doors` | Arco con cabezas de serpiente; encima, ícono y nombre de la recompensa (o "Nivel N"); "Arriba / E: entrar" al pararse frente a una abierta |
| Elección de bendición/pacto | `choice.rs::draw_choice` | 3 cartas (2 en pactos + "Rechazar") con ícono del dios, rareza, descripción y maldición |
| HUD del descenso | `ui.rs::draw_hud` | "NIVEL n - SALA r/total" y huesos de la partida, arriba al centro |
| HUD: bendiciones y Códices | `ui.rs::draw_hud` | Gemas del color de cada dios, marcas de amate por Códice y maldiciones activas en morado |
| Aviso de guardado | `ui.rs::draw_save_msg` | En título y Tamoanchan si el guardado estaba dañado (se respaldó) o no se pudo escribir |
| Resumen | `ui.rs::draw_resumen` | Al morir o ganar: zona alcanzada, tiempo, bajas, combo máximo, nivel/habilidades, semilla |

Con el pivote a roguelite se agregan Tamoanchan, elección de puertas/bendiciones y resumen de partida (ver definición).
