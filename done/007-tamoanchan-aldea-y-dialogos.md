# 007 — Tamoanchan: aldea que crece, NPCs y diálogos

## Objetivo
Refugio entre partidas (HU-5, HU-6, HU-7 de docs/definiciones/roguelite-mictlan.md). Huesos: se conserva el 50% al morir (decisión P2). Desbloqueos horizontales según la regla de horizontalidad. Requiere resolver antes P8 (autoría y tono de la narrativa).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Resumen de partida al morir (nivel, tiempo, bajas, combo máximo, huesos) y regreso a Tamoanchan.
- Test: al morir se conserva el 50% de los huesos de la partida (redondeo definido).
- Crear habitantes cuesta huesos y desbloquea opciones horizontales; test que ningún desbloqueo supera el tope de poder permanente.
- Sistema de diálogos con condiciones (nivel alcanzado, jefe visto, muertes, Códice encontrado); test de selección de diálogo.
- La aldea cambia visualmente al crecer.

## Hecho
- **Resumen y regreso:** al caer o ganar, el Resumen muestra la burla de Mictlantecuhtli según el nivel (`dialogue::death_taunt`), el lugar alcanzado, los huesos rescatados y conservados, tiempo, bajas, combo, bendiciones y Códices; luego se vuelve a Tamoanchan.
- **Huesos (P2):** `village::bones_kept` conserva la mitad redondeada hacia arriba al caer y todos al ganar; se suman a `save.huesos`. Prueba `half_the_bones_survive_a_fall`.
- `src/village.rs`: **9 habitantes** con nombres en náhuatl y costo de 20 a 150 huesos.
  - **Desbloqueos horizontales:** Bastón, Xiuhcóatl y Lanza; atavíos de Viento, Fuego y Jade; más Códices (Tlacuilo); siempre 3 puertas (Pochteca); más duales (Tlamatini).
  - **Poder permanente topado:** +1 vida (Ticitl) y +1 revivir de Xólotl, que usa el 008 y quitará el `allow(dead_code)` temporal y comentado.
  - Prueba `permanent_power_never_exceeds_the_cap`, que también cubre un guardado manipulado con ids repetidos.
  - El selector de arma y atavíos solo ofrece lo desbloqueado; lo bloqueado vuelve a Quetzal (`saved_equip`).
- `src/dialogue.rs`: **19 diálogos** (Cihuacóatl 7, Xólotl 5, eco de Ehécatl 4, primeros humanos 3) con condiciones por partidas, muertes, nivel alcanzado (incluye el aviso del jefe del nivel 3), victorias, habitantes y Códices. `pick` da el primer diálogo no visto o repite el último. Al terminar de leerlo se guarda en `dialogos_vistos`. Pruebas de prioridad, condiciones, repetición y burlas. **La narrativa es un borrador para revisión del PO (P8).**
- `src/refuge.rs`: Tamoanchan con la aldea dibujada (templo, una casa por habitante con techo de su color, habitantes, fogata desde 2, milpa desde 3, mercado con el Pochteca) y un menú: Descender, Crear habitantes, Hablar (con "¡nuevo!" y cuadro de diálogo) y Arma y atavíos.
- **Integración de la aldea:** `RoomOpts` en `rooms.rs` (3 puertas, más Códices), `dual_bias` en `boons::offer` (Tlamatini), vida extra en `Game::stats` y `estadisticas.codices`.
- **Pruebas:** `cargo test` 81/81 (69 previas + 5 de `village` + 5 de `dialogue` + 1 de opciones de sala + 1 de duales). `clippy` estricto limpio.
- **Prueba de humo** sin modo invencible (semilla 22, desde el título): 10 partidas en 40 000 frames; quedaron en disco 193 huesos (la mitad de lo rescatado en cada caída) y las estadísticas de muertes, bajas y Códices. Sin panics.
- **Revisión visual:** aldea con estructuras, lista de habitantes, diálogo de Cihuacóatl y Resumen con la burla. Se corrigió la línea de estadísticas que se metía bajo el panel.
- **Hallazgo:** después de editar no hay que confiar en `clippy` para las capturas, porque no regenera el binario; hay que correr `cargo build`. Las primeras capturas salieron del binario anterior.
