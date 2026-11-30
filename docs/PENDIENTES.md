# Pendientes para revisar con el PO

Lista viva de cosas que salen durante el trabajo y que no bloquean el ticket en curso. Se revisan todas juntas al final.

## Decisiones abiertas de la definición

- ~~P7, P8, P9~~ resueltas el 2026-11-29 (teclado en v1; narrativa borrador de Claude; prólogo jugable corto).
- **Revisar la narrativa** escrita para Tamoanchan (ticket 007) — es borrador.
- **P4 — Revisión cultural:** no hay revisor externo de nombres/representación; sigue como riesgo.

## Infra y proceso

- **SonarQube:** bloqueado hasta que se genere `SONARQUBE_CLI_TOKEN_VM` en `~/dev-infra/.env`.
- **CI/Jenkins:** decidido "sin CI ni infra" por ahora; reconsiderar `bootstrap-project-branches.sh` + Jenkinsfile más adelante.
- **Mejora de hook (regla 10):** el QA post-merge avisa "no hay CI en main" en cada PR aunque no tener CI fue decisión del PO.
  Propuesta: que el hook lea un indicador del repo (p. ej. archivo `.no-ci`) y omita ese aviso. Es infra compartida, no se tocó.
- **Mejora de hook (regla 10):** `qa-review-pr-create.sh` es PostToolUse y **no corre si el comando de Bash termina con error**,
  aunque `gh pr create` sí haya creado el PR (pasó con el PR #7, encadenado a un script que falló). Se detectó y se corrió a
  mano. Propuesta: registrarlo también en PostToolUseFailure, o que `qa-review-pr-merge.sh` bloquee el merge si el PR no
  tiene comentario de QA.

- **Mejora continua (regla 10, del QA de 008–012):** (1) convención del equipo: no guardar índices de `Vec`s que se compactan con `retain` en estado que dura más de un cuadro (causó que Xólotl pudiera traer un pacto); se puede vigilar en el gate de QA con un grep. (2) Las pruebas de salas deben recorrer las combinaciones de opciones (ya se agregó una). (3) Extraer a funciones puras la lógica con criterios TDD que vive en `Game` (se hizo con los récords del Tonalli).

## Alcance diferido (planeado en otros tickets)

- **Recompensas de las puertas:** bendiciones y pactos listos (004); Códices listos (005); el tianguis (tienda) no está en ningún ticket — decidir si se agrega.
- **Balance de bendiciones:** valores iniciales sin prueba manual (p. ej. Espejo humeante +60%, Corazón de jaguar 20% crítico); revisar en el ticket 013.
- ~~**Jefes 6 y 9:**~~ Itzpapálotl y Mictlantecuhtli implementados en el 010.
- **Mictecacíhuatl (HU-9 la menciona entre paréntesis):** el 010 implementa solo a Mictlantecuhtli; no aparece su consorte. Decidir si se agrega (p. ej. como tercera fase o invocación).
- ~~**Huesos:**~~ se guardan desde el 007 (la mitad al caer).
- **Nivel lineal anterior:** convertido en prólogo (006); el mapa completo sigue para escenas de depuración.
- **Armas y atavíos:** desde el 007 se desbloquean con habitantes de la aldea (costos 20–150 huesos; revisar en el balance 013).
- ~~**Biomas:**~~ cada nivel tiene su bioma, forma de sala y peligro desde el 009.

## Decisiones tomadas sobre la marcha (revisar)

- **Pregunta del QA (HU-10), decisión del PO:** la partida diaria tiene la misma semilla para todos, pero las mejoras de la aldea (3 puertas, más Códices, más duales, +1 vida, revivir extra de Xólotl) la cambian entre jugadores. ¿El Tonalli del día debe ignorar la aldea? Y "mejor resultado del día": hoy se guarda el oficial completo y de las prácticas solo el mejor nivel.
- **Numerales (012):** el criterio pide "puntos y barras"; las unidades usan barras de 5 y puntos (convención maya/mixteca), aunque en las fuentes mexicas suelen ser solo puntos. Banderas (20), plumas (400) y bolsas (8000) sí son mexicas. Revisar con el riesgo cultural P4.

- **Hora del Tonalli del día (011):** el día cambia a medianoche del centro de México (UTC−6, sin horario de verano), igual para todos los jugadores. Alternativa: hora local de cada jugador (pero entonces la semilla no sería la misma a la misma hora en todo el mundo).
- **Récord del día (011):** se guarda el intento oficial (el primero del día) y el mejor nivel de práctica; la línea copiable sale en el resumen (tecla C) y también se imprime en la terminal.
- **Partida diaria y Soles (011):** el Tonalli del día siempre se juega en el Sol 1 para que sea comparable; los desbloqueos de la aldea sí aplican.
- **Modificadores de los 20 signos (011):** propuesta de diseño (p. ej. Miquiztli −1 vida y huesos ×2, Ácatl lluvia de flechas); revisar en el balance 013.
- ~~**Sin pantalla durante parte del trabajo (008–011):**~~ las capturas y pruebas del piloto se hicieron antes de fusionar (PRs #9–#13).

## Juego (detectado en sesiones anteriores)

- **Salas con islas entre huecos:** el piloto automático cae seguido en el bloque de huecos de 2 tiles; para un jugador es un salto normal, pero conviene revisarlo al balancear (ticket 013).
- **Balance sin prueba manual:** el combate frenético y las emboscadas solo se probaron con el piloto automático; falta jugarlo.
- **Jefe:** Tezcatlipoca se ve algo delgado frente al personaje; el 010 le dio fase de Itztlacoliuhqui (tinte helado y pilares) pero no cambió su tamaño.
- **Fuente:** la fuente pixel 3×5 se ve gruesa; opción de una 5×7 más fina (podría entrar en ticket 012).
- **Audio:** carga sin errores pero nunca se escuchó en una sesión de prueba.
- ~~**Título:** la primera línea de controles se salía de la pantalla.~~ Resuelto en el 008 (tres líneas, con Q: Xólotl).

## Balance y piloto (ticket 013)

- **Duración de partida (P6, meta 20–30 min):** con el piloto en modo invencible, 13 partidas completas (niveles 1→9, semillas 11, 21, 31 y 41) duraron entre 15 y 22 min de juego, con una **media de 17.8 min**. Ese tiempo es solo de acción: el reloj se detiene en las elecciones de puertas, bendiciones y menús, y el piloto nunca muere ni duda. Una persona va más lento y además elige y lee, así que **probablemente** queda dentro de 20–30 min, pero **falta validarlo jugando**. No se cambiaron números de balance sin esos datos. Si al jugar sale corto, la palanca más directa es sumar una sala por nivel (hoy hay 5–7).
- **Dificultad con el piloto que sí muere:** en 22 partidas (semillas 7 y 8) siempre cayó en los niveles 2–3, en unos 2–4 min, aun con Xólotl reviviéndolo. El piloto pelea mucho peor que una persona (no esquiva con intención), así que esto no mide la dificultad real; sirve de referencia para comparar cambios futuros.
- **Límites del piloto (no son trabas del juego):** el piloto no encuentra la ruta hacia un enemigo que está en una cornisa a más de 3 tiles de altura; el vigilante lo detecta como `TRABA` y corta la corrida. En el prólogo, un enemigo volador a veces lo empuja al mismo foso. Ninguna de las dos le pasa a una persona, que puede rodear o saltar a tiempo.
- **Mejora continua (regla 10):** el vigilante de trabas y `QZ_SEED`, que ahora también fija el azar del combate, permiten reproducir cualquier traba exacta. Propuesta: una prueba de humo con el piloto (`QZ_RUNLOG`, 3 semillas) como paso fijo antes de cerrar tickets que toquen salas o enemigos.

