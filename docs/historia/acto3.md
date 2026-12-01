# Acto 3 — Los huesos preciosos y los 3 finales (borrador para revisión del PO)

Ticket 053. Todo el texto es **borrador de Claude** (decisión P8), pendiente de revisión del PO y del riesgo cultural
P4. Los ids entre paréntesis son los de `assets/historia/`.

## Resumen

Al vencer a Itzpapálotl se abre la misión `huesos`. En el Mictlán más hondo aparece Mictecacíhuatl, la señora del
Mictlán. En Chiconahualoyan, el noveno nivel, Mictlantecuhtli pide hacer sonar un caracol sin agujeros (en el mito,
Quetzalcóatl llama a los gusanos para que lo perforen y a las abejas para que lo hagan sonar). Luego manda a sus
codornices, Quetzalcóatl tropieza y los huesos se rompen: por eso la gente es de todos los tamaños y es mortal. De
vuelta en Tamoanchan, Cihuacóatl muele los huesos y Quetzalcóatl los riega con su sangre. El final depende de las
decisiones de los tres actos.

## Recorrido

| Paso de la misión `huesos` | Dónde | Qué pasa |
|---|---|---|
| `bajar` | Mictlán, niveles 7–8 | Al superar el 8, escena `mictecacihuatl` y diálogo `k01` (**decisión 6**). |
| `senora` | — | Se cumple al decidir. |
| `trono` | Mictlán, nivel 9 | Al superarlo, escena `caracol`: diálogo `mt1` (**decisión 7**) y la caída de los huesos (`caida`). |
| `caracol` | — | La regla de finales (`endings.rs`) decide el final. |
| `volver` | Tamoanchan | Escena `final_sol`, `final_rotos` o `final_noche`. La misión se cumple (+400 xp) y la aldea se puebla (`habitantes`). |

## Decisiones mayores del acto 3

| Decisión | Bandera | Opciones | Consecuencias |
|---|---|---|---|
| 6. Mictecacíhuatl (`k01`) | `micteca` 1/2/3 | Depende del trato del acto 1. Con respeto, ella ofrece ayuda (se une). Con arrogancia, hay que ofrecerle copal (se une) o apartarla, y entonces es **enemiga**. Con cualquier trato se puede seguir solo. | **Compañero disponible** (Mictecacíhuatl: maldición y abrazo de la muerte). Como aliada, ahuyenta a las codornices en la caída. Como enemiga, resta 2 puntos al final. Diálogos `x14`, `x15` y `k02`. |
| 7. La prueba del caracol (`mt1`) | `mictlan_prueba` 1/2 | Astucia (gusanos y abejas) o fuerza (romper el caracol). | Suma al final la astucia (la del mito). |

**La caída (`caida`):** las opciones dependen de lo decidido antes.

- Con el espejo guardado (acto 1) se puede ver el hoyo en el humo y salvar huesos.
- Con Mictecacíhuatl aliada, ella espanta a las codornices.
- Si no, solo queda cubrir los huesos con el cuerpo.

## Regla de los 3 finales (`src/rpg/endings.rs`, con prueba)

Suma un punto por cada decisión que cuida a la gente nueva o al Sol:

- respeto con Mictlantecuhtli (acto 1);
- el guerrero que salta al fuego (acto 2);
- Cihuacóatl que prepara el metate (acto 1);
- tzitzimime encerradas (acto 2);
- astucia en el caracol;
- huesos salvados en la caída.

Hacer enemiga a Mictecacíhuatl resta dos.

| Puntos | Final | Escena |
|---|---|---|
| 4 o más | **El Quinto Sol camina**: los huesos casi enteros, Ehécatl sopla y el Sol por fin camina. | `final_sol` |
| 2 o 3 | **Gente de huesos rotos**: el final del mito; gente grande y pequeña, mortal; el Sol camina despacio. | `final_rotos` |
| menos de 2 | **La noche de Tezcatlipoca**: nace poca gente y con miedo; el Sol no camina; Quetzalcóatl promete volver a bajar. | `final_noche` |

El final alcanzado aparece en el menú, pestaña Estado.

## Para revisar

- El texto de `acto3.ron`, las escenas del acto (incluidos los tres finales) y la misión `huesos`.
- La representación del autosacrificio de Quetzalcóatl ("los riego con mi sangre") y de Mictecacíhuatl.
- El peso de cada decisión en la regla de finales.
- La grafía de "Itztépetl" (texto de los actos) frente a "Iztépetl" (nombre del nivel 3 en el juego).
