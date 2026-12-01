# 053 — Acto 3: Los huesos preciosos y los 3 finales

## Objetivo
`docs/definiciones/rpg-cenital.md`. H6, HU-7, contenido propuesto (P3). Niveles 7–9, Mictecacíhuatl condicional, caída de los huesos y 3 finales.

## Criterios de aceptación (TDD)
- Prueba de la regla de finales: cada final es alcanzable con alguna combinación de banderas.
- Al menos 2 decisiones mayores con consecuencias.
- Validador en verde; borrador para revisión del PO.
- `cargo test` y `cargo clippy --all-targets -- -D warnings` en verde.

## Hecho
- **Contenido del acto 3 (borrador, resumen para el PO en `docs/historia/acto3.md`):**
  - misión `huesos` con 5 pasos;
  - escenas de Mictecacíhuatl, la prueba del caracol (con la caída de los huesos) y los 3 finales;
  - diálogos `k01`, `k02`, `mt1`, `caida`, `x13`–`x15` y `c23`.
- **Decisiones mayores:**
  - **Mictecacíhuatl aliada, sola o enemiga (`micteca`).** Sus opciones dependen del trato del acto 1. Cambia el compañero disponible, la caída de los huesos y el final.
  - **La prueba del caracol (`mictlan_prueba`):** astucia o fuerza. Cambia el final.
  - **Lo que se puede hacer en la caída** depende del espejo (acto 1) y de Mictecacíhuatl.
- **Regla de finales (`src/rpg/endings.rs`):** pura, sobre las banderas de los tres actos.
  - Elige entre "El Quinto Sol camina", "Gente de huesos rotos" y "La noche de Tezcatlipoca".
  - El efecto `Final` la aplica y el menú de Estado muestra el final alcanzado.
- **Robustez:** las escenas del acto las abre la misión (efecto `Escena`), no un disparador de primera victoria. Así corren aunque los niveles se hubieran superado antes.
- **Pruebas:**
  - `every_ending_is_reachable_with_some_combination_of_decisions` (recorre todas las combinaciones);
  - `the_rule_rewards_care_and_punishes_making_an_enemy_of_mictecacihuatl`;
  - `the_whole_story_reaches_each_of_the_three_endings`: el piloto en modo dios juega los tres actos completos tres veces, una por final;
  - los validadores, en verde.
- **Capturas:**
  - `docs/capturas/053-decision-mictecacihuatl.png`
  - `053-prueba-del-caracol.png`
  - `053-final-quinto-sol.png`
- 290 pruebas en verde; clippy limpio.
