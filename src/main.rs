//! Quetzalcóatl — RPG de acción cenital (`src/rpg/`, definición en `docs/definiciones/rpg-cenital.md`).
//!
//! El juego de plataformas anterior se retiró en el ticket 059; su versión completa está en la etiqueta git
//! `v-plataformas`.

mod art;
mod boons;
mod calendar;
mod canvas;
mod codice;
mod codex;
mod font;
mod items;
mod iso;
mod light;
mod mundo;
mod rng;
mod rpg;
mod scenery;
mod sprites;
mod terrain;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Quetzalcóatl".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: false,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    prevent_quit();
    // QZ_MAPA=archivo.png: vista cenital del mundo abierto (una casilla por píxel) con QZ_SEED y QZ_BANDERAS
    if let Ok(path) = std::env::var("QZ_MAPA") {
        let mut m = mundo::Mundo::new(std::env::var("QZ_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(21));
        if let Ok(b) = std::env::var("QZ_BANDERAS") {
            m = m.con_banderas(b.split(',').filter(|s| !s.is_empty()).map(String::from).collect());
        }
        let n = mundo::LADO as u16;
        let mut img = Image::gen_image_color(n, n, BLACK);
        for (i, c) in m.vista_cenital().iter().enumerate() {
            // export_png invierte las filas: se escribe de abajo arriba para que el norte quede arriba
            img.set_pixel(i as u32 % n as u32, n as u32 - 1 - i as u32 / n as u32, Color::from_rgba(c[0], c[1], c[2], 255));
        }
        img.export_png(&path);
        return;
    }
    // QZ_HOJA=iso: hoja de personajes isométricos (ticket 065)
    if std::env::var("QZ_HOJA").is_ok_and(|h| h == "iso") {
        iso::hoja();
        return;
    }
    // QZ_ISO=1: escena de prueba del motor isométrico (ticket 060)
    if std::env::var("QZ_ISO").is_ok() {
        iso::run_demo().await;
        return;
    }
    rpg::run().await;
}
