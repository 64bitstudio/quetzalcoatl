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
    // QZ_ISO=1: escena de prueba del motor isométrico (ticket 060)
    if std::env::var("QZ_ISO").is_ok() {
        iso::run_demo().await;
        return;
    }
    rpg::run().await;
}
