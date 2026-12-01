# 073 — Prólogo mítico: los huesos preciosos

## Objetivo
`docs/definiciones/mundo-abierto-mexica.md`, HU-4. Bajada al Mictlán con Xólotl, el reto del caracol sin agujeros (gusanos y abejas), la huida, las codornices y la creación de la gente del Quinto Sol. Revisión del guion por el PO.

## Criterios de aceptación (TDD)
- El piloto en modo dios completa el prólogo (prueba de punta a punta).
- El reto del caracol se resuelve con astucia, no a golpes (prueba del guion).
- Pruebas y clippy en verde.

## Hecho
- **Una aventura nueva empieza en el prólogo:** `World::prologo` deja el mundo abierto en espera y lleva al héroe a la zona `huesos` (isométrica). La escena `prologo` abre la misión "Los huesos preciosos", que se muestra como "Prólogo" en el rastreador.
- **El mapa** (`assets/mapas/huesos.txt`): Apanohuaya (río con vado y escena de Xólotl), Tepeme Monamictlan (pinchos y esqueletos), la casa de Mictlantecuhtli y la huida por el viento de obsidiana (lanzadardos, remolino y murciélago) hasta el hoyo. Hay avisos en cada paso.
- **El reto del caracol** (`assets/historia/prologo.ron`): soplarlo o romperlo a golpes no sirve y vuelve al reto. Los gusanos lo horadan, y solo entonces aparecen las abejas, que lo hacen sonar y dan los huesos. Mictlantecuhtli es habitante, no enemigo.
- **La huida y la creación** (escena `codornices`): el hoyo, las codornices, los huesos rotos (por eso la gente es de muchos tamaños), Cihuacóatl con su metate en Tamoanchan, la sangre de Quetzalcóatl y los macehualtin. Termina con el sueño y el efecto nuevo `Ir("mundo")`, que despierta al héroe en la cuenca, frente al templo de tule, donde corre el despertar (`inicio`, ahora al entrar al mundo).
- **Modo dios** (`QZ_DIOS`) y **piloto del prólogo** (`QZ_AUTO=prologo`, `World::auto_prologo`).
- **Arreglos que salieron al probar:**
  - el texto de las escenas quedaba tapado por el fundido negro y no se leía en las escenas a oscuras (también afectaba al Fuego Nuevo del 069);
  - Xólotl, pegado al héroe, le ganaba el "hablar" a Mictlantecuhtli: los compañeros ahora ceden el turno;
  - la cámara de las salas dejaba al héroe en la orilla: ahora lo sigue.
- **Pruebas: 245 en verde** (2 nuevas) y clippy limpio:
  - el piloto en modo dios completa el prólogo de punta a punta: huesos, codornices, mundo abierto, despertar y misión de la fundación, junto al templo de tule;
  - el caracol se gana con astucia: a golpes o soplando no hay huesos, las abejas no aparecen sin los gusanos y Mictlantecuhtli no es un enemigo;
  - los validadores de escenas aceptan entrar al mundo abierto y terminar a oscuras solo con cambio de zona.
- **Pendiente del PO:** la revisión del guion (anotada en `docs/PENDIENTES.md`).
- **Capturas:** `docs/capturas/073-inicio-del-prologo.png`, `073-casa-de-mictlantecuhtli.png`, `073-reto-del-caracol.png` y `073-codornices.png`.
