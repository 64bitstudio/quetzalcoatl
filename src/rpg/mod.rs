//! RPG de acción cenital (pivote de `docs/definiciones/rpg-cenital.md`).
//!
//! Se construye junto al juego de plataformas y lo reemplaza cuando llega a paridad (estrategia de los tickets
//! 027–058). Mientras tanto se entra con `QZ_SCENE=cenital cargo run`.

pub mod motion;
pub mod world;
pub mod zone;

use macroquad::prelude::*;

use crate::art::{RH, RW, VH, VW};

/// Bucle propio del modo cenital (escena de depuración). Respeta `QZ_SHOT`, `QZ_FRAMES` y `QZ_AUTO` como el
/// bucle principal.
pub async fn run() {
    let mut w = world::World::new();
    // QZ_ZONA=<zona>[:x,y]: empieza en esa zona (en su `@`, o en el tile x,y). Para capturas y pruebas a mano.
    if let Ok(v) = std::env::var("QZ_ZONA") {
        let (id, at) = v.split_once(':').map_or((v.as_str(), None), |(a, b)| (a, Some(b)));
        w.enter(id, 0);
        if let Some((x, y)) = at.and_then(|p| p.split_once(',')).and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))) {
            w.place(x, y);
        }
    }
    let rt = render_target(RW, RH);
    rt.texture.set_filter(FilterMode::Nearest);
    let shot = std::env::var("QZ_SHOT").ok();
    let shot_frame: u32 = std::env::var("QZ_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(90);
    let autopilot = std::env::var("QZ_AUTO").is_ok_and(|v| !v.is_empty() && v != "0");
    let mut frames = 0u32;
    loop {
        let dt = if shot.is_some() { 1.0 / 60.0 } else { get_frame_time().min(1.0 / 30.0) };
        let input = if autopilot { world::Input::auto(frames) } else { world::Input::keyboard() };
        w.update(dt, input);
        frames += 1;
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        cam.render_target = Some(rt.clone());
        set_camera(&cam);
        w.draw(&rt);
        set_default_camera();
        clear_background(BLACK);
        let s = crate::render::fit_scale(screen_width(), screen_height());
        let (sw, sh) = (RW as f32 * s, RH as f32 * s);
        let ox = ((screen_width() - sw) / 2.0).floor();
        let oy = ((screen_height() - sh) / 2.0).floor();
        draw_texture_ex(&rt.texture, ox, oy, WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() });
        if let Some(path) = &shot {
            if frames >= shot_frame {
                get_screen_data().export_png(path);
                eprintln!("[debug] cenital frames={} zona={} heroe=({:.1},{:.1}) mira={:?} vida={} caidas={} avisos={:?}", frames, w.zone.id, w.hero.pos.x, w.hero.pos.y, w.hero.facing, w.hero.hp, w.hero.falls, w.seen);
                break;
            }
        }
        if is_key_pressed(KeyCode::Escape) || is_quit_requested() {
            break;
        }
        next_frame().await;
    }
}
