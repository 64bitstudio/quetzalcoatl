mod art;
mod audio;
mod canvas;
mod combat;
mod font;
mod game;
mod items;
mod level;
mod scenery;
mod skills;
mod sprites;
#[cfg(test)]
mod tests;
mod ui;

use macroquad::prelude::*;

use game::{Game, State};
use items::{Set, Slot, SLOTS};
use level::TS;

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

/// Escenas de depuración para capturas automáticas:
/// `QZ_SCENE=<escena> QZ_SHOT=salida.png cargo run`
/// Escenas: title, play, build, menu, equip, mictlan, ambush, temple, boss. Con QZ_AUTO=1 pelea un piloto automático.
fn setup_scene(g: &mut Game, scene: &str) {
    let give_all = |g: &mut Game| {
        for slot in SLOTS {
            for set in items::SETS {
                g.inv.add(slot, set);
            }
        }
    };
    let place = |g: &mut Game, tx: f32, ty: f32| {
        g.player.pos = vec2(tx * TS + 4.0, ty * TS - 20.0);
        g.checkpoint = g.player.pos;
        g.player.safe = g.player.pos;
        g.cam = vec2((g.player.pos.x - 160.0).max(0.0), g.level.height_px() - 180.0);
    };
    match scene {
        "title" => {}
        "play" => {
            g.state = State::Playing;
            place(g, 14.0, 8.0);
        }
        "build" => {
            g.state = State::Playing;
            give_all(g);
            g.equip.put(Slot::Cabeza, Set::Fuego);
            g.equip.put(Slot::Capa, Set::Fuego);
            g.equip.put(Slot::Arma, Set::Fuego);
            g.skills.owned[1] = [true, true, false, false];
            place(g, 78.0, 9.0);
        }
        "menu" => {
            g.state = State::Menu;
            g.player.points = 3;
            g.skills.owned[0] = [true, true, false, false];
            g.skills.owned[2] = [true, false, false, false];
            g.menu_b = 0;
            g.menu_t = 2;
            place(g, 30.0, 9.0);
        }
        "equip" => {
            g.state = State::Menu;
            g.menu_tab = 1;
            give_all(g);
            g.equip.put(Slot::Cabeza, Set::Jade);
            g.equip.put(Slot::Capa, Set::Jade);
            g.equip.put(Slot::Arma, Set::Viento);
            place(g, 30.0, 9.0);
        }
        "mictlan" => {
            g.state = State::Playing;
            give_all(g);
            g.equip.put(Slot::Cabeza, Set::Viento);
            g.equip.put(Slot::Capa, Set::Viento);
            g.equip.put(Slot::Arma, Set::Jade);
            place(g, 150.0, 9.0);
        }
        "ambush" => {
            g.state = State::Playing;
            give_all(g);
            g.equip.put(Slot::Cabeza, Set::Fuego);
            g.skills.owned[0] = [true, true, false, false];
            g.player.hp = 7;
            place(g, 42.0, 9.0);
        }
        "temple" => {
            g.state = State::Playing;
            give_all(g);
            g.skills.owned[1] = [true, true, true, false];
            g.equip.put(Slot::Arma, Set::Fuego);
            place(g, 115.0, 9.0);
        }
        "boss" => {
            g.state = State::Playing;
            give_all(g);
            g.equip.put(Slot::Arma, Set::Jade);
            place(g, 212.0, 9.0);
        }
        other => eprintln!("[debug] escena desconocida: {other}"),
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    rand::srand(miniquad::date::now() as u64);
    let mut g = Game::new().await;

    let shot = std::env::var("QZ_SHOT").ok();
    let autopilot = std::env::var("QZ_AUTO").is_ok();
    let shot_frame: u32 = std::env::var("QZ_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(90);
    let mut frames = 0u32;
    if let Ok(scene) = std::env::var("QZ_SCENE") {
        setup_scene(&mut g, &scene);
    }

    loop {
        let dt = get_frame_time().min(1.0 / 30.0);
        if autopilot && g.state == State::Playing {
            g.autopilot(frames);
        }
        g.update(dt);
        g.draw();
        frames += 1;
        if let Some(path) = &shot {
            if frames == shot_frame {
                get_screen_data().export_png(path);
                eprintln!(
                    "[debug] frames={} estado={:?} vida={} nivel={} muertes={} bajas={} combo_max={} frenesi={:.0} emboscadas={:?} oleada={}",
                    frames, g.state, g.player.hp, g.player.lvl, g.deaths, g.kills, g.best_combo, g.player.frenzy, g.amb_done, g.amb_wave
                );
                break;
            }
        }
        if g.quit {
            break;
        }
        next_frame().await;
    }
}
