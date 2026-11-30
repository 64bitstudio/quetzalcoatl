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

## Alcance diferido (planeado en otros tickets)

- **Recompensas de las puertas:** bendiciones y pactos listos (004); Códices listos (005); el tianguis (tienda) no está en ningún ticket — decidir si se agrega.
- **Balance de bendiciones:** valores iniciales sin prueba manual (p. ej. Espejo humeante +60%, Corazón de jaguar 20% crítico); revisar en el ticket 013.
- **Jefes 6 y 9:** las salas de jefe de los niveles 6 y 9 usan a Tezcatlipoca hasta el ticket 010 (Itzpapálotl, Mictlantecuhtli).
- **Huesos:** se cuentan en la partida y salen en el resumen, pero aún no se guardan (regla del 50% en el ticket 007).
- **Nivel lineal anterior:** convertido en prólogo (006); el mapa completo sigue para escenas de depuración.
- **Armas y atavíos:** desde el 007 se desbloquean con habitantes de la aldea (costos 20–150 huesos; revisar en el balance 013).
- **Biomas:** los 9 niveles reutilizan el arte de las 4 zonas actuales hasta el ticket 009.

## Juego (detectado en sesiones anteriores)

- **Salas con islas entre huecos:** el piloto automático cae seguido en el bloque de huecos de 2 tiles; para un jugador es un salto normal, pero conviene revisarlo al balancear (ticket 013).
- **Balance sin prueba manual:** el combate frenético y las emboscadas solo se probaron con el piloto automático; falta jugarlo.
- **Jefe:** Tezcatlipoca se ve algo delgado frente al personaje; opción de hacerlo más grande y con más animación (entra en ticket 010).
- **Fuente:** la fuente pixel 3×5 se ve gruesa; opción de una 5×7 más fina (podría entrar en ticket 012).
- **Audio:** carga sin errores pero nunca se escuchó en una sesión de prueba.
- **Título:** la primera línea de controles se sale de la pantalla por ambos lados (detectado en el ticket 002; viene del ticket del combate frenético). Arreglo trivial: partirla en dos líneas.
