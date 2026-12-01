mod art;
mod boons;
mod biomes;
mod boss;
mod calendar;
mod audio;
mod canvas;
mod codice;
mod choice;
mod codex;
mod combat;
mod debug;
mod descent;
mod dialogue;
mod flow;
mod font;
mod game;
mod hazards;
mod items;
mod level;
mod light;
mod meta;
mod player;
mod refuge;
mod render;
mod rng;
mod rooms;
mod rpg;
mod run;
mod scenery;
mod sprites;
mod terrain;
#[cfg(test)]
mod tests;
mod ui;
mod village;
mod xolotl;

use macroquad::prelude::*;

use flow::Scene;
use game::{Game, State};
use items::{Set, Slot};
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
/// Escenas: title, refugio, diario, xolotl, nivel1..nivel9, jefe6, aldea, habitantes, hablar, prologo, penacho, resumen, sala, puertas, bendicion, pacto, jefe3, jefe9, play, build, menu, equip, mictlan, ambush, temple, boss. Con QZ_AUTO=1 pelea un piloto automático.
fn setup_scene(g: &mut Game, scene: &str) {
    let place = |g: &mut Game, tx: f32, ty: f32| {
        g.player.pos = vec2(tx * TS + 4.0, ty * TS - 20.0);
        g.checkpoint = g.player.pos;
        g.player.safe = g.player.pos;
        g.cam = vec2((g.player.pos.x - art::VW / 2.0).max(0.0), g.level.height_px() - art::VH);
    };
    match scene {
        "title" => {}
        "refugio" => g.scene = Scene::Tamoanchan,
        "prologo" => g.go(flow::Event::Prologo),
        "xolotl" => {
            g.scene = Scene::Tamoanchan;
            g.go(flow::Event::EntrarPortal);
            g.xolotl.pos = g.player.pos + macroquad::prelude::vec2(16.0, 11.0);
            g.xolotl.bite_t = 0.2;
        }
        "aldea" | "habitantes" | "hablar" => {
            g.scene = Scene::Tamoanchan;
            g.save.huesos = 180;
            g.save.habitantes = ["amanteca", "ehecatzin", "tlacuilo", "pochteca"].iter().map(|s| s.to_string()).collect();
            g.save.estadisticas.partidas = 3;
            g.save.estadisticas.zona_max = 4;
            g.save.estadisticas.codices = 1;
            g.refuge.mode = match scene {
                "habitantes" => refuge::Mode::Habitantes,
                "hablar" => refuge::Mode::Hablar,
                _ => refuge::Mode::Main,
            };
            if scene == "hablar" {
                let ctx = g.dialogue_ctx();
                let d = dialogue::pick(dialogue::Npc::Cihuacoatl, &ctx, &|_| false).unwrap().0;
                g.refuge.talk = Some((dialogue::Npc::Cihuacoatl, d, 0));
            }
        }
        "penacho" => {
            g.scene = Scene::Tamoanchan;
            g.go(flow::Event::EntrarPortal);
            for id in [boons::BoonId::Granizo, boons::BoonId::Diluvio] {
                g.build.add(boons::Owned { id, rarity: boons::Rarity::Comun }, 1);
            }
        }
        "sala" => {
            g.scene = Scene::Tamoanchan;
            g.go(flow::Event::EntrarPortal);
        }
        "puertas" => {
            g.scene = Scene::Tamoanchan;
            g.go(flow::Event::EntrarPortal);
            g.room_cleared();
            g.amb_done = vec![true; g.amb_done.len()];
            g.player.pos.x = g.doors[0].pos.x - 40.0;
            g.cam.x = (g.player.pos.x - art::VW * 0.375).max(0.0);
        }
        "codices" => {
            g.scene = Scene::Tamoanchan;
            g.go(flow::Event::EntrarPortal);
            g.room_cleared();
            for c in [codex::CodexId::Serpiente, codex::CodexId::Luna, codex::CodexId::Sol] {
                g.codices.add(c);
            }
            g.build.add(boons::Owned { id: boons::BoonId::Granizo, rarity: boons::Rarity::Rara }, 1);
            g.state = State::Menu;
        }
        "bendicion" | "pacto" => {
            g.scene = Scene::Tamoanchan;
            g.go(flow::Event::EntrarPortal);
            g.run.depth = 4;
            let god = if scene == "pacto" { boons::God::Tezcatlipoca } else { boons::God::Tlaloc };
            g.open_choice(god);
        }
        "diario" => {
            g.scene = Scene::Tamoanchan;
            g.pending_daily = true;
            g.go(flow::Event::EntrarPortal);
        }
        "jefe6" | "jefe9" => {
            let depth = if scene == "jefe6" { 6 } else { 9 };
            g.scene = Scene::Tamoanchan;
            g.go(flow::Event::EntrarPortal);
            let last = rooms::level_rooms(g.run.seed, depth).len() - 1;
            g.load_room(depth, last, None);
        }
        n if n.starts_with("nivel") => {
            // QZ_SCENE=nivel1..nivel9 (y QZ_SEED para variar la forma): primera sala de combate del nivel
            let depth: u8 = n[5..].parse().unwrap_or(1);
            g.scene = Scene::Tamoanchan;
            g.go(flow::Event::EntrarPortal);
            g.load_room(depth.clamp(1, rooms::LEVELS), 0, None);
        }
        "jefe3" => {
            g.scene = Scene::Tamoanchan;
            g.go(flow::Event::EntrarPortal);
            let last = rooms::level_rooms(g.run.seed, 3).len() - 1;
            g.load_room(3, last, None);
        }
        "resumen" => {
            g.scene = Scene::Partida;
            g.kills = 23;
            g.best_combo = 17;
            g.play_time = 412.0;
            place(g, 130.0, 9.0);
            g.go(flow::Event::Murio);
        }
        "play" => {
            g.scene = Scene::Partida;
            g.state = State::Playing;
            place(g, 14.0, 8.0);
        }
        "build" => {
            g.scene = Scene::Partida;
            g.state = State::Playing;
            g.equip.put(Slot::Cabeza, Set::Fuego);
            g.equip.put(Slot::Capa, Set::Fuego);
            g.equip.put(Slot::Arma, Set::Fuego);
            place(g, 78.0, 9.0);
        }
        "menu" => {
            g.scene = Scene::Partida;
            g.state = State::Menu;
            place(g, 30.0, 9.0);
        }
        "equip" => {
            g.scene = Scene::Partida;
            g.state = State::Menu;
            g.equip.put(Slot::Cabeza, Set::Jade);
            g.equip.put(Slot::Capa, Set::Jade);
            g.equip.put(Slot::Arma, Set::Viento);
            place(g, 30.0, 9.0);
        }
        "mictlan" => {
            g.scene = Scene::Partida;
            g.state = State::Playing;
            g.equip.put(Slot::Cabeza, Set::Viento);
            g.equip.put(Slot::Capa, Set::Viento);
            g.equip.put(Slot::Arma, Set::Jade);
            place(g, 150.0, 9.0);
        }
        "ambush" => {
            g.scene = Scene::Partida;
            g.state = State::Playing;
            g.equip.put(Slot::Cabeza, Set::Fuego);
            g.player.hp = 7;
            place(g, 42.0, 9.0);
        }
        "temple" => {
            g.scene = Scene::Partida;
            g.state = State::Playing;
            g.equip.put(Slot::Arma, Set::Fuego);
            place(g, 115.0, 9.0);
        }
        "boss" => {
            g.scene = Scene::Partida;
            g.state = State::Playing;
            g.equip.put(Slot::Arma, Set::Jade);
            place(g, 212.0, 9.0);
        }
        other => eprintln!("[debug] escena desconocida: {other}"),
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // con QZ_SEED, el azar del combate también es fijo: las pruebas del piloto se pueden reproducir
    let fixed = std::env::var("QZ_SEED").ok().and_then(|v| v.parse::<u64>().ok());
    rand::srand(fixed.unwrap_or(miniquad::date::now() as u64));
    prevent_quit();
    // el juego es el RPG cenital (pivote, tickets 026–058). El plataformas anterior sigue disponible para consulta
    // con `QZ_JUEGO=plataformas` o con sus escenas de depuración (`QZ_SCENE=nivel1`, …); su versión completa está en
    // la etiqueta `v-plataformas`.
    let scene = std::env::var("QZ_SCENE").ok();
    let platformer = std::env::var("QZ_JUEGO").is_ok_and(|j| j == "plataformas") || scene.as_deref().is_some_and(|s| s != "cenital");
    if !platformer {
        rpg::run().await;
        return;
    }
    let mut g = Game::new().await;

    let shot = std::env::var("QZ_SHOT").ok();
    // QZ_SPEED=N: N actualizaciones por cuadro dibujado (pruebas de humo largas más rápidas)
    let speed: u32 = std::env::var("QZ_SPEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1).max(1);
    let god = std::env::var("QZ_GOD").is_ok_and(|v| !v.is_empty() && v != "0");
    let autopilot = std::env::var("QZ_AUTO").is_ok_and(|v| !v.is_empty() && v != "0");
    let shot_frame: u32 = std::env::var("QZ_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(90);
    let mut frames = 0u32;
    // vigilante del piloto (ticket 013): 14 400 actualizaciones (4 min a 60 por segundo) en la misma sala de la
    // misma partida = traba. Cuenta también el tiempo en las elecciones de puerta y bendición.
    let mut watch_key = (0, 0u8, 0usize);
    let mut watch_since = 0u32;
    let mut stuck = false;
    // rendimiento (ticket 017): tiempo real entre cuadros y el peor cuadro, sin contar los primeros 30
    let (mut perf_sum, mut perf_n, mut perf_max) = (0.0f32, 0u32, 0.0f32);
    if let Ok(scene) = std::env::var("QZ_SCENE") {
        setup_scene(&mut g, &scene);
        // las escenas que saltan de nivel dejan el letrero del nivel 1 encimado: solo el último vale
        if g.notices.len() > 1 {
            let last = g.notices.len() - 1;
            g.notices.drain(..last);
        }
    }
    // QZ_EQUIP=quetzal|viento|fuego|jade: viste las 3 ranuras con un set (capturas del ticket 022)
    if let Ok(e) = std::env::var("QZ_EQUIP") {
        let set = match e.as_str() {
            "viento" => Set::Viento,
            "fuego" => Set::Fuego,
            "jade" => Set::Jade,
            _ => Set::Quetzal,
        };
        for slot in [Slot::Cabeza, Slot::Capa, Slot::Arma] {
            g.equip.put(slot, set);
        }
    }

    loop {
        let dt = if speed > 1 { 1.0 / 60.0 } else { get_frame_time().min(1.0 / 30.0) };
        for _ in 0..speed {
            if autopilot {
                if g.scene == Scene::Partida && g.state == State::Playing {
                    g.autopilot(frames);
                } else {
                    // fuera de la partida, el piloto confirma para recorrer el ciclo completo
                    game::auto::set(0, if frames.is_multiple_of(40) { game::auto::ATK } else { 0 });
                }
            }
            if god {
                // depuración: vida llena siempre, para probar el recorrido completo del descenso
                g.player.hp = g.stats().max_hp;
            }
            g.update(dt);
            frames += 1;
            if autopilot && g.scene == Scene::Partida {
                let key = (g.runs, g.run.depth, g.run.room);
                if key != watch_key {
                    watch_key = key;
                    watch_since = frames;
                } else if frames - watch_since > 60 * 240 {
                    stuck = true;
                    break;
                }
            }
        }
        g.draw();
        let real_dt = get_frame_time();
        if frames > 30 * speed {
            perf_sum += real_dt;
            perf_n += 1;
            perf_max = perf_max.max(real_dt);
        }
        if (shot.is_some() && frames >= shot_frame) || stuck {
            if stuck {
                eprintln!("[debug] TRABA: 4 min en la misma sala");
            }
            if let Some(path) = &shot {
                get_screen_data().export_png(path);
            }
            g.persist();
            eprintln!(
                "[debug] semilla={} frames={} escena={:?} nivel_mictlan={} sala={} huesos={} descensos={} estado={:?} vida={} muertes={} bajas={} combo_max={} frenesi={:.0} emboscadas={:?} oleada={} xolotl_revivio={}",
                g.run.seed, frames, g.scene, g.run.depth, g.run.room + 1, g.run.bones, g.runs, g.state, g.player.hp, g.deaths, g.kills, g.best_combo, g.player.frenzy, g.amb_done, g.amb_wave, g.xolotl.revived
            );
            if perf_n > 0 {
                eprintln!("[debug] rendimiento: fps_medio={:.1} peor_cuadro={:.1}ms cuadros={}", perf_n as f32 / perf_sum, perf_max * 1000.0, perf_n);
            }
            for e in g.enemies.iter().filter(|e| !e.dead) {
                eprintln!(
                    "[debug] enemigo {:?} pos=({:.0},{:.0}) vida={} escudo={} estado={} despierto={} aparece={:.2} en_solido={} jugador=({:.0},{:.0}) nivel={}x{}",
                    e.kind, e.pos.x, e.pos.y, e.hp, e.shield_hp, e.state, e.awake, e.spawn_t, g.level.solid_at(e.pos.x, e.pos.y), g.player.pos.x, g.player.pos.y, g.level.w, g.level.h
                );
            }
            if stuck {
                // código de salida distinto de cero: un script de humo puede detectar la traba
                std::process::exit(2);
            }
            break;
        }
        if g.quit || is_quit_requested() {
            g.persist();
            break;
        }
        next_frame().await;
    }
}
