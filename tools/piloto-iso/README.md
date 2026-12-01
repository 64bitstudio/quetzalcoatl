# Piloto visual isométrico (spike, no es parte del juego)

Programa aparte que dibuja una escena fija de México-Tenochtitlan en 1325 para fijar el estilo visual
(`docs/definiciones/mundo-abierto-mexica.md`, D7). El PO aprobó el resultado el 2026-12-01; los detalles de los
personajes quedan para el gameplay (ver `docs/PENDIENTES.md`).

- `src/main.rs`: mundo de vóxeles (1 casilla = 8 vóxeles), trazado de rayos isométrico 2:1 con sol, sombras,
  oclusión ambiental y agua con profundidad. Escribe la escena y un minimapa cenital.
- `src/chars.rs`: personajes de vóxeles finos (4 por vóxel del mundo).
- `hud.py`: maqueta de la interfaz encima de la escena (Pillow, con la fuente del juego).

```sh
cd tools/piloto-iso
cargo run --release -- mundo.png   # escena (960×540 ×2) + minimapa.png; ~2 s
cargo run --release -- lamina      # hoja de personajes (lamina.png)
python3 hud.py mundo.png escena.png
```

No es de tiempo real (~1.5 s por cuadro): el juego hornea trozos y sprites (D7). Las capturas aprobadas están en
`docs/definiciones/img/`.
