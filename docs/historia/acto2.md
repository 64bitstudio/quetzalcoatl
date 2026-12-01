# Acto 2 — El reino de los descarnados (borrador para revisión del PO)

Ticket 052. Todo el texto es **borrador de Claude** (decisión P8), pendiente de revisión del PO y del riesgo cultural
P4. Los ids entre paréntesis son los de `assets/historia/`.

## Resumen

Al vencer a Tezcatlipoca se abre la misión `quinto_sol` ("El Sol que no camina"). En Teotihuacan los dioses
encendieron el Quinto Sol: Nanahuatzin saltó a la hoguera y se volvió Sol (mito de la *Leyenda de los Soles*). Pero el
Sol no camina, y las tzitzimime, las estrellas que devoran, bajan cada noche a apagar la hoguera. Un guerrero águila
la defiende. El acto termina al vencer a Itzpapálotl en Temiminaloyan, el sexto nivel del Mictlán.

## Recorrido

| Paso de la misión `quinto_sol` | Dónde | Qué pasa |
|---|---|---|
| `teotihuacan` | Teotihuacan, al sur (salida F de Tamoanchan) | Escena `llegada_teotihuacan`: la Calzada y el guerrero pidiendo ayuda. Ehécatl lo anuncia en Tamoanchan (`e08`). |
| `hoguera` | Teotihuacan | Hay que vencer a todas las tzitzimime de la Calzada (condición nueva `ZonaLimpia`). |
| `aguila` | Teotihuacan | Escena `aguila_hoguera` y diálogo `g01`: ¿el guerrero baja con el grupo o salta al fuego como Nanahuatzin? (**decisión 4**). Si salta, escena `salto`. |
| `bajar` | Mictlán, niveles 4–6 | Al vencer a Itzpapálotl, escena `fin_acto2` y diálogo `i01`: soltar o encerrar a las tzitzimime (**decisión 5**). La misión se cumple (+250 xp) y pone `acto = 3`. |

## Decisiones mayores y sus consecuencias

| Decisión | Bandera | Consecuencias en el acto 2 | Lo que deja para después |
|---|---|---|---|
| 4. El guerrero águila baja o salta al fuego (`g01`) | `aguila_destino` 1/2 | **Compañero disponible:** si baja, se une al grupo (átlatl, lluvia de dardos, grito de guerra). Si salta, escena `salto` ("el Sol se movió un paso"). Cihuacóatl (`c22`), Ehécatl (`e07`), Xólotl (`x10`) y el propio guerrero (`g02`) lo comentan. | El Sol más cerca de caminar (finales, 053). |
| 5. Soltar o encerrar a las tzitzimime (`i01`) | `itz_trato` 1/2 | Xólotl lo comenta (`x11`/`x12`). | Itzpapálotl advierte del eclipse si se sueltan; si se encierran, "el Mictlán pesa más" (acto 3 y finales). |

## Región nueva

- **Teotihuacan** (`assets/mapas/teotihuacan.txt`, bioma `teotihuacan`):
  - la Calzada de los Muertos, las pirámides del Sol y de la Luna y la Ciudadela;
  - la hoguera divina (un altar con braseros);
  - tzitzimime y murciélagos.
- **Guerrero águila:** nuevo habitante con la letra `g` en los mapas. Usa su arte de compañero del 047.

## Para revisar

- El texto de `acto2.ron`, las escenas del acto en `escenas.ron` y la misión `quinto_sol`.
- La representación del sacrificio de Nanahuatzin y del guerrero que lo imita (decisión 4).
- Arte: los templos menores de la Calzada reusan la casa de paja de Tamoanchan, y las pirámides, el templo rojo.
