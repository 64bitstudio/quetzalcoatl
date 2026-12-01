# Acto 1 — El Quinto Sol sin gente (borrador para revisión del PO)

Ticket 051. Todo el texto es **borrador de Claude** (decisión P8): español con términos en náhuatl, pendiente de
revisión del PO y del riesgo cultural P4. Los ids entre paréntesis son los de `assets/historia/`.

## Resumen

Quetzalcóatl despierta en Tamoanchan. Cihuacóatl le pide los huesos de la gente del cuarto sol para molerlos y crear a
la humanidad del Quinto Sol (mito de la *Leyenda de los Soles*). Antes de bajar:

- en Tollan, la ciudad que perdió por las trampas de Tezcatlipoca (el pulque y el espejo humeante), encuentra el
  espejo de su hermano;
- en el borde de Tlalocan, Cihuacóatl recoge agua de lluvia para el metate.

El acto termina al vencer a Tezcatlipoca en Itztépetl, el tercer nivel del Mictlán.

## Recorrido

| Paso de la misión `camino` | Dónde | Qué pasa |
|---|---|---|
| (escena `inicio`) | Tamoanchan | Cihuacóatl despierta a Quetzalcóatl y abre la misión. |
| — (diálogos `c01`, `c08`) | Tamoanchan | Cihuacóatl explica la tarea y pregunta qué hará si Mictlantecuhtli niega los huesos (**decisión 1**). |
| `tollan` | Tollan, al oeste (salida C) | Escena `llegada_tollan` (Xólotl recuerda el pulque). En la escalinata de los atlantes, la escena `espejo` y el diálogo `t01` piden romper o guardar el espejo (**decisión 2**). |
| `tlalocan` | Borde de Tlalocan, al este (salida D) | Cihuacóatl dejó Tamoanchan y está junto al cenote (escena `llegada_tlalocan`). Al hablarle, escena `tlalocan_cihua` y diálogo `c20`: ¿baja con el grupo o vuelve a preparar el metate? (**decisión 3**). |
| `bajar` | Mictlán, niveles 1–3 | Al vencer a Tezcatlipoca (nivel 3), escena `fin_acto1_roto` o `fin_acto1_guardado` según el espejo. La misión se cumple (+120 xp) y pone `acto = 2`. |

## Decisiones mayores y sus consecuencias

| Decisión | Bandera | Consecuencias en el acto 1 | Lo que deja para después |
|---|---|---|---|
| 1. Pedir los huesos con respeto o arrebatarlos (`c08`) | `trato_mictlan` 1/2 | Xólotl lo comenta distinto (`x06`/`x07`). | Mictecacíhuatl aliada o enemiga y finales (acto 3, 053). |
| 2. Romper o guardar el espejo de Tezcatlipoca (`t01`) | `espejo_destino` 1/2 | Escena final distinta (`fin_acto1_roto`/`_guardado`); Xólotl (`x08`/`x09`) y Ehécatl (`e05`/`e06`) lo comentan. | Con el espejo guardado, Tezcatlipoca promete que "verás en el humo cuando Mictlantecuhtli mienta" (acto 3). |
| 3. Cihuacóatl baja con el grupo o vuelve (`c20`) | `cihua_camino` 1/2 | **Compañero disponible:** si baja, se une al grupo (curación y molienda). Si vuelve, da 3 atoles y espera en Tamoanchan (`c21`). | El metate listo o no al volver con los huesos (finales). |

## Regiones nuevas

- **Tollan en ruinas** (`assets/mapas/tollan.txt`, bioma `tollan`):
  - losas ocre agrietadas y el templo con los atlantes;
  - pozos hundidos y muros caídos;
  - descarnados (esqueletos y arqueros) y murciélagos;
  - un altar.
- **Borde de Tlalocan** (`assets/mapas/tlalocan.txt`, bioma `tlalocan`):
  - selva húmeda con un cenote turquesa;
  - jaguares y ahuizotes;
  - un altar.
- **Tamoanchan:** gana las salidas C (oeste, a Tollan) y D (este, a Tlalocan).

## Para revisar

- Todo el texto de `acto1.ron`, las escenas del acto en `escenas.ron` y la misión `camino` en `misiones.ron`.
- Representación de Tezcatlipoca como "hermano y sombra" de Quetzalcóatl, y el episodio del pulque en Tollan.
- Xólotl acompaña desde el principio (la definición dice "se reclutan Xólotl y Cihuacóatl"; Xólotl, gemelo de
  Quetzalcóatl, está con él desde la escena de inicio).
