# Pantallas y componentes de UI

| Pantalla | Dónde | Qué muestra |
|---|---|---|
| Título | `ui.rs::draw_title` | Logo, personaje animado, historia, controles |
| HUD | `ui.rs::draw_hud` / `draw_combat_hud` | Vida, tonalli, nivel/XP, frenesí, equipo, combo, estado de emboscada |
| Menú (Tab) | `ui.rs::draw_menu` | Pestañas de árbol de habilidades y equipo con vista previa del personaje |
| Caída | `ui.rs::draw_dead` | Animación "Has caído" antes del resumen |
| Tamoanchan (provisional) | `ui.rs::draw_tamoanchan` | Refugio entre partidas: estadísticas guardadas (descensos, victorias, mejor combo, bajas), Enter para descender, Esc al título |
| Aviso de guardado | `ui.rs::draw_save_msg` | En título y Tamoanchan si el guardado estaba dañado (se respaldó) o no se pudo escribir |
| Resumen | `ui.rs::draw_resumen` | Al morir o ganar: zona alcanzada, tiempo, bajas, combo máximo, nivel/habilidades, semilla |

Con el pivote a roguelite se agregan Tamoanchan, elección de puertas/bendiciones y resumen de partida (ver definición).
