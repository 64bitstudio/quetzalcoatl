# Medición del tramo: prólogo y era de la fundación (ticket 076)

Mediciones del 2026-12-01 con el piloto del tramo (`World::auto_tramo`): prólogo del Mictlán, despertar en la cuenca y
era de la fundación hasta el Fuego Nuevo de 1455. Para repetirlas:

```bash
cargo test medir_tramo -- --ignored --nocapture                     # duración y dificultad, 3 semillas, con y sin modo dios
QZ_LENTOS=1 QZ_PROLOGO=1 QZ_DIOS=1 QZ_AUTO=tramo QZ_SEED=21 \
  QZ_SHOT=/tmp/x.png QZ_FRAMES=99999999 cargo run --release         # el juego real: cuadros por segundo y cuadros lentos
```

## Duración y dificultad (simulación a 60 cuadros por segundo)

| Semilla | Modo dios | Minutos | Historia | Mictlán | Superficie | Muertes | Cautivos | Nivel | Vida más baja |
|---|---|---|---|---|---|---|---|---|---|
| 21 | sí | 2.4 | 0.4 | 0.3 | 1.8 | 0 | 3 | 4 | 16/16 (sin daño) |
| 7 | sí | 2.4 | 0.4 | 0.3 | 1.8 | 0 | 3 | 4 | 16/16 |
| 1325 | sí | 2.4 | 0.4 | 0.3 | 1.8 | 0 | 3 | 4 | 16/16 |
| 21 | no | 2.6 | 0.4 | 0.3 | 1.9 | 0 | 3 | 4 | 10/16, en la huida del prólogo |
| 7 | no | 2.6 | 0.4 | 0.3 | 1.9 | 0 | 3 | 4 | 10/16, en la huida del prólogo |
| 1325 | no | 2.6 | 0.4 | 0.3 | 1.9 | 0 | 3 | 4 | 10/16, en la huida del prólogo |

**Cómo leer esto:**

- **Las semillas dan lo mismo:** todo el tramo pasa en la cuenca fija; la semilla solo mueve lo de afuera.
- **La cifra es un piso, no una estimación:** el piloto avanza cada línea en 0.1 s y va directo a cada meta.
  - El tramo tiene 90 líneas de diálogo (6 933 caracteres): leerlas a 15 caracteres por segundo toma unos 7.7 minutos.
  - Si una persona camina el doble que el piloto y lee a ese ritmo, el tramo dura unos **12 a 15 minutos**, sin contar exploración libre, altares ni códice.
  - Esto no se ha medido jugando.
- **El combate es fácil para el piloto,** y el piloto pelea peor que una persona:
  - nunca muere y llega al final con la vida llena;
  - lo único que lo lastima es el viento de obsidiana (lanzadardos) en la huida del prólogo;
  - los guerreros tepanecas del tributo (si se les desafía) y de la guerra no lo ponen en aprietos, porque a esas alturas ya es nivel 4.

## Rendimiento del juego real (semilla 21, modo dios)

- **Media de 59.9 cuadros por segundo** a lo largo de las 8 882 actualizaciones del tramo.
- **Un solo cuadro de más de 50 ms:** 220 ms al despertar en la cuenca, cuando se genera el mundo abierto por primera vez. Pasa con la pantalla en negro, entre el fundido de las codornices y el del despertar, así que no se ve.
- **Antes del 076** había 10 cuadros lentos, con el peor de 428 ms:
  - la vista entera se rehacía cada vez que crecía la ciudad;
  - el modelo del héroe con el atuendo de cada rango se armaba en el momento de la captura.
  - Los dos casos se corrigieron.

## Lo que se decide con esto (para el PO)

1. **¿Cuánto debe durar el tramo?** La definición no fija una meta. Con la estimación de 12 a 15 minutos, si la meta es mayor, las palancas son:
   - encuentros en los caminos (patrullas tepanecas, chichimecas en las afueras);
   - misiones secundarias de la era;
   - más pasos del Mictlán en el prólogo.
2. **¿Qué tan difícil?** Con los datos del piloto no se tocó el balance: sin una meta, subir la dificultad sería suponer. Si se quiere más reto, lo directo es:
   - más guerreros por pelea;
   - guerreros de rango (águila o jaguar) en la guerra de 1428;
   - que los arqueros tepanecas acompañen a los de escudo desde el tributo.
