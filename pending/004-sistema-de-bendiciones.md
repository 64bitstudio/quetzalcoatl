# 004 — Sistema de bendiciones v1 (5 dioses, rarezas, duales, pactos)

## Objetivo
Bendiciones orientadas a datos con puntos de enganche en el combate (HU-2, HU-3 y decisión técnica 4 de docs/definiciones/roguelite-mictlan.md): Ehécatl, Tláloc, Xiuhtecuhtli, Coatlicue y pactos malditos de Tezcatlipoca. Incluye migrar como bendiciones las habilidades del árbol actual (Serpiente de fuego, Torbellino, Fuego Nuevo, escudo, Renacer, doble salto).

Definición: `docs/definiciones/roguelite-mictlan.md`

## Criterios de aceptación (TDD)
- Elección de 3 opciones del dios de la puerta, con rareza y descripción.
- Cada dios modifica una acción distinta del moveset; tests unitarios de cada enganche (`al_golpear`, `al_esquivar`, `al_matar`, `al_recibir_daño`, `al_lanzar`).
- Al menos 4 bendiciones duales con sus requisitos (test de elegibilidad).
- Pactos de Tezcatlipoca: se pueden aceptar o rechazar; la maldición se ve en el HUD.
- Las bendiciones se pierden al terminar la partida.
