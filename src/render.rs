//! Dibujo del mundo: fondos por capas, tiles, decoración, objetos, enemigos, jugador, proyectiles y partículas.

use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::art::{self, hex, px_rect, with_alpha, RH, RW, VH, VW};
use crate::font;
use crate::flow::Scene;
use crate::game::*;
use crate::rooms::{Exit, Reward};
use crate::items::*;
use crate::level::{PLAT, SOLID, SPIKE, TS, WATER};
use crate::scenery;

impl Game {
    /// Luces del cuadro (ticket 017): el aura de Quetzalcóatl, los proyectiles y las recompensas.
    /// Los biomas agregan las suyas (lava, antorchas, agua) en los tickets 019–021.
    pub(crate) fn gather_lights(&mut self) {
        use crate::light::Light;
        let dark = crate::hazards::draws_darkness(self.run.depth) && self.scene == Scene::Partida;
        let mut ls = std::mem::take(&mut self.light.lights);
        ls.clear();
        let pc = self.player.center();
        // en las Aguas oscuras el aura es la única luz (el radio de la antigua textura de oscuridad)
        if dark {
            ls.push(Light::new(pc, 78.0, Color::new(0.62, 0.66, 0.7, 1.0), 1.0));
        } else {
            ls.push(Light::new(pc, 40.0, Color::new(0.35, 1.0, 0.75, 1.0), 0.1));
        }
        for pr in self.projs.iter().filter(|p| !p.dead) {
            let (c, r, i) = match pr.kind {
                PK::Fire => (Color::new(1.0, 0.55, 0.15, 1.0), 26.0, 0.45),
                PK::Wind => (Color::new(0.7, 1.0, 0.95, 1.0), 16.0, 0.2),
                PK::Skull => (Color::new(0.55, 1.0, 0.45, 1.0), 20.0, 0.35),
                PK::Shard => (Color::new(0.75, 0.5, 1.0, 1.0), 14.0, 0.3),
                PK::Wave => (Color::new(0.4, 0.9, 1.0, 1.0), 20.0, 0.3),
                PK::Rain => (Color::new(0.5, 0.7, 1.0, 1.0), 10.0, 0.15),
                PK::Arrow => continue,
            };
            ls.push(Light::new(pr.pos, r, c, i));
        }
        // luces del escenario: decoraciones que brillan y la superficie del agua
        let (cx, cy) = (self.cam.x, self.cam.y);
        let (tx0, tx1) = ((cx / TS) as i32 - 2, ((cx + VW) / TS) as i32 + 2);
        let (ty0, ty1) = ((cy / TS) as i32 - 2, ((cy + VH) / TS) as i32 + 2);
        let water = water_kind(self.scene == Scene::Partida, self.run.depth);
        for ty in ty0..ty1 {
            for tx in tx0..tx1 {
                let t = self.level.get(tx, ty);
                let (x, y) = (tx as f32 * TS, ty as f32 * TS);
                if t == WATER && self.level.get(tx, ty - 1) != WATER && tx % 2 == 0 {
                    let c = match water {
                        1 => Color::new(0.3, 0.9, 0.85, 1.0),
                        2 => Color::new(1.0, 0.2, 0.15, 1.0),
                        _ => Color::new(0.5, 0.9, 1.0, 1.0),
                    };
                    ls.push(Light::new(vec2(x + TS, y + 2.0), 26.0, c, 0.22));
                }
                if let Some((zone, i, _)) = self.deco_at(tx, ty) {
                    if let Some((c, r, k, dy)) = deco_light(zone, i) {
                        let flick = 1.0 + (self.time * 7.0 + x).sin() * 0.06;
                        ls.push(Light::new(vec2(x + TS / 2.0, y + dy), r * flick, c, k));
                    }
                }
            }
        }
        // aura de los jefes (ticket 024)
        if self.boss_active {
            if let Some(e) = self.enemies.iter().find(|e| e.kind == EK::Boss && !e.dead) {
                let (c, k) = match self.boss_kind() {
                    crate::boss::BossKind::Tezcatlipoca => (Color::new(0.6, 0.4, 1.0, 1.0), 0.3),
                    crate::boss::BossKind::Itzpapalotl => (Color::new(1.0, 0.4, 0.3, 1.0), 0.32),
                    crate::boss::BossKind::Mictlantecuhtli => (Color::new(0.45, 1.0, 0.7, 1.0), 0.35),
                };
                ls.push(Light::new(e.center() - vec2(0.0, 10.0), 60.0, c, k));
            }
        }
        // enemigos preparando un golpe: luz roja que late (ticket 023)
        for e in self.enemies.iter().filter(|e| !e.dead && e.state == 1 && e.kind != EK::Boss && e.spawn_t <= 0.0) {
            let pulse = 0.75 + (self.time * 14.0).sin() * 0.25;
            ls.push(Light::new(e.center(), 22.0, Color::new(1.0, 0.25, 0.15, 1.0), 0.3 * pulse));
        }
        for pk in self.pickups.iter().filter(|p| !p.taken) {
            ls.push(Light::new(pk.pos, 14.0, Color::new(1.0, 0.85, 0.5, 1.0), 0.18));
        }
        self.light.lights = ls;
    }

    /// Hornea el terreno de la sala si cambió de nivel (ticket 018).
    pub(crate) fn ensure_terrain(&mut self) {
        if self.terrain.as_ref().is_some_and(|t| t.matches(&self.level)) {
            return;
        }
        let t0 = std::time::Instant::now();
        let l = &self.level;
        let w = l.w as i32;
        let zone = |tx: i32| l.zone_at_tile(tx.clamp(0, w - 1));
        let seed = (l.serial % 9973) as i32;
        let mut chunks = Vec::new();
        let mut x0 = 0;
        while x0 < w {
            let x1 = (x0 + crate::terrain::CHUNK).min(w);
            let cv = crate::terrain::bake(l, x0, x1, &zone, &self.scenery.tile_src, seed);
            chunks.push((x0, cv.to_texture()));
            x0 = x1;
        }
        if std::env::var("QZ_SHOT").is_ok() {
            eprintln!("[debug] terreno horneado: {}x{} bloques en {:.0} ms", l.w, l.h, t0.elapsed().as_secs_f32() * 1000.0);
        }
        self.terrain = Some(crate::terrain::Terrain { serial: l.serial, base: l.tiles.iter().map(|&t| t == SOLID).collect(), w: l.w, h: l.h, chunks });
    }

    /// Partículas de ambiente de cada bioma (pantalla, sin estado: salen del tiempo y un hash).
    pub(crate) fn draw_ambient_fx(&self, depth: u8, cam_x: f32) {
        let t = self.time;
        match depth {
            1 => {
                // niebla baja sobre el río y gotas rojas que suben
                for i in 0..10 {
                    let speed = 6.0 + (art::hash(i, 1) % 8) as f32;
                    let x = ((art::hash(i, 2) % 600) as f32 - cam_x * 0.6 + t * speed).rem_euclid(VW + 120.0) - 60.0;
                    let y = VH - 30.0 - (art::hash(i, 3) % 60) as f32;
                    let w = 50.0 + (art::hash(i, 4) % 50) as f32;
                    draw_rectangle(x, y, w, 3.0, Color::new(0.6, 0.75, 0.78, 0.06));
                    draw_rectangle(x + 8.0, y + 1.0, w - 16.0, 1.5, Color::new(0.7, 0.85, 0.85, 0.07));
                }
                for i in 0..14 {
                    let x = ((art::hash(i, 5) % 500) as f32 - cam_x * 0.9).rem_euclid(VW);
                    let life = (t * 0.25 + (art::hash(i, 6) % 100) as f32 / 100.0).fract();
                    px_rect(x, VH - life * 90.0, 0.5, 0.5, Color::new(1.0, 0.3, 0.25, 0.8 * (1.0 - life)));
                }
            }
            2 => {
                // brasas que suben de la lava
                for i in 0..26 {
                    let x0 = ((art::hash(i, 7) % 700) as f32 - cam_x * 0.8).rem_euclid(VW + 40.0) - 20.0;
                    let life = (t * (0.18 + (art::hash(i, 8) % 10) as f32 / 60.0) + (art::hash(i, 9) % 100) as f32 / 100.0).fract();
                    let x = x0 + (t * 2.0 + i as f32).sin() * 6.0 * life;
                    let c = if life < 0.4 { hex(0xffe070) } else { hex(0xff7a20) };
                    px_rect(x, VH + 4.0 - life * VH * 0.9, 0.5, 0.5, with_alpha(c, 1.0 - life));
                }
            }
            3 => {
                // destellos de jade en el aire
                for i in 0..20 {
                    let x = ((art::hash(i, 10) % 800) as f32 - cam_x * 0.7).rem_euclid(VW);
                    let y = (art::hash(i, 11) % (VH as u32 - 20)) as f32 + 10.0;
                    let tw = ((t * 2.0 + (art::hash(i, 12) % 100) as f32 / 16.0).sin()).max(0.0);
                    if tw > 0.6 {
                        let a = (tw - 0.6) * 2.5;
                        px_rect(x, y, 0.5, 0.5, Color::new(0.6, 1.0, 0.8, a));
                        px_rect(x - 1.0, y, 0.5, 0.5, Color::new(0.3, 1.0, 0.7, a * 0.5));
                        px_rect(x + 1.0, y, 0.5, 0.5, Color::new(0.3, 1.0, 0.7, a * 0.5));
                        px_rect(x, y - 1.0, 0.5, 0.5, Color::new(0.3, 1.0, 0.7, a * 0.5));
                        px_rect(x, y + 1.0, 0.5, 0.5, Color::new(0.3, 1.0, 0.7, a * 0.5));
                    }
                }
            }
            4 => {
                // ráfagas de viento y polvo de obsidiana
                for i in 0..12 {
                    let y = (art::hash(i, 13) % (VH as u32)) as f32;
                    let x = ((art::hash(i, 14) % 900) as f32 - cam_x * 1.1 - t * (160.0 + (art::hash(i, 15) % 80) as f32)).rem_euclid(VW + 80.0) - 40.0;
                    draw_rectangle(x, y, 18.0 + (art::hash(i, 16) % 20) as f32, 0.5, Color::new(0.85, 0.9, 1.0, 0.25));
                }
                for i in 0..10 {
                    let x = ((art::hash(i, 17) % 600) as f32 - cam_x - t * 120.0).rem_euclid(VW);
                    let y = (art::hash(i, 18) % (VH as u32)) as f32 + (t * 4.0 + i as f32).sin() * 3.0;
                    px_rect(x, y, 0.5, 0.5, hex(0x7a7aa0));
                }
            }
            5 => {
                // papel de amate y ceniza que cae revoloteando
                for i in 0..16 {
                    let life = (t * 0.12 + (art::hash(i, 19) % 100) as f32 / 100.0).fract();
                    let x = ((art::hash(i, 20) % 700) as f32 - cam_x * 0.9 + (t * 1.5 + i as f32).sin() * 10.0).rem_euclid(VW);
                    let c = if i % 3 == 0 { Color::new(0.95, 0.85, 0.6, 0.8) } else { Color::new(0.85, 0.3, 0.2, 0.7) };
                    let w = if ((t * 6.0 + i as f32).sin()) > 0.0 { 1.5 } else { 0.5 };
                    draw_rectangle(x, life * VH, w, 1.0, c);
                }
            }
            6 => {
                // polvo de la fortaleza flotando en la luz
                for i in 0..18 {
                    let x = ((art::hash(i, 21) % 800) as f32 - cam_x * 0.5 + t * 3.0).rem_euclid(VW);
                    let y = ((art::hash(i, 22) % (VH as u32)) as f32 - t * 2.0).rem_euclid(VH);
                    px_rect(x, y, 0.5, 0.5, Color::new(0.8, 0.85, 0.9, 0.35));
                }
            }
            7 => {
                // brasas y ceniza roja
                for i in 0..22 {
                    let x0 = ((art::hash(i, 40) % 700) as f32 - cam_x * 0.8).rem_euclid(VW + 40.0) - 20.0;
                    let life = (t * (0.15 + (art::hash(i, 41) % 10) as f32 / 70.0) + (art::hash(i, 42) % 100) as f32 / 100.0).fract();
                    let x = x0 + (t * 2.0 + i as f32).sin() * 5.0 * life;
                    let c = if i % 4 == 0 { hex(0xff3a2a) } else { hex(0xff8a2a) };
                    px_rect(x, VH + 4.0 - life * VH * 0.9, 0.5, 0.5, with_alpha(c, 1.0 - life));
                }
            }
            9 => {
                // humo que sube sin salida y ceniza
                for i in 0..9 {
                    let life = (t * 0.05 + (art::hash(i, 43) % 100) as f32 / 100.0).fract();
                    let x = ((art::hash(i, 44) % 600) as f32 - cam_x * 0.7).rem_euclid(VW + 60.0) - 30.0 + (t * 0.7 + i as f32).sin() * 8.0;
                    let r = 6.0 + life * 16.0;
                    draw_circle(x, VH - life * (VH + 30.0), r, Color::new(0.55, 0.62, 0.6, 0.07 * (1.0 - life)));
                }
                for i in 0..14 {
                    let x = ((art::hash(i, 45) % 700) as f32 - cam_x * 0.9 + (t + i as f32).sin() * 4.0).rem_euclid(VW);
                    let y = ((art::hash(i, 46) % (VH as u32)) as f32 + t * 6.0).rem_euclid(VH);
                    px_rect(x, y, 0.5, 0.5, Color::new(0.75, 0.8, 0.75, 0.5));
                }
            }
            _ => {}
        }
    }

    /// Partículas que brillan por sí mismas (se dibujan después de la luz): burbujas del nivel 8.
    pub(crate) fn draw_glow_fx(&self, depth: u8, cam_x: f32) {
        if depth != 8 {
            return;
        }
        let t = self.time;
        for i in 0..16 {
            let life = (t * (0.1 + (art::hash(i, 47) % 10) as f32 / 80.0) + (art::hash(i, 48) % 100) as f32 / 100.0).fract();
            let x = ((art::hash(i, 49) % 700) as f32 - cam_x * 0.85).rem_euclid(VW) + (t * 3.0 + i as f32).sin() * 2.0;
            let y = VH + 4.0 - life * VH;
            let a = (1.0 - life) * 0.55;
            draw_circle_lines(x, y, 1.0 + (i % 3) as f32 * 0.5, 0.5, Color::new(0.4, 1.0, 0.9, a));
        }
    }

    /// Muerte de un enemigo (ticket 023): cae girando, se hunde y se desvanece; el murciélago cae en
    /// picada y el Tzitzimitl se deshace hacia arriba.
    pub(crate) fn draw_enemy_death(&self, e: &Enemy) {
        let b = &self.bank;
        let foot = vec2(e.pos.x + e.size.x / 2.0, e.pos.y + e.size.y);
        let flip = e.facing < 0.0;
        let (rot, sink, alpha) = enemy_death(e.dead_t, e.facing);
        let tint = Color::new(1.0, 0.9, 0.9, alpha);
        match e.kind {
            EK::Skeleton => b.skel_hurt.draw_rot_flip(foot.x, foot.y + 1.0 + sink, rot, 0.5, tint, flip),
            EK::Shield => b.shield_hurt.draw_rot_flip(foot.x, foot.y + 1.0 + sink, rot, 0.5, tint, flip),
            EK::Archer => b.archer_hurt.draw_rot_flip(foot.x, foot.y + 1.0 + sink, rot, 0.5, tint, flip),
            EK::Jaguar => b.jaguar.hurt.draw_rot_flip(foot.x, foot.y + 0.5 + sink, rot, 0.5, tint, flip),
            EK::Eagle => b.eagle.hurt.draw_rot_flip(foot.x, foot.y + 0.5 + sink, rot, 0.5, tint, flip),
            EK::Bat => {
                let c = e.center() + vec2(0.0, e.dead_t * e.dead_t * 160.0);
                b.bat[1].draw_rot_flip(c.x, c.y, e.dead_t * 9.0, 0.5, tint, flip);
            }
            EK::Tzitzimitl => {
                let up = e.dead_t * 30.0;
                b.tzitzi[0].draw(foot.x, foot.y + 4.0 - up, flip, 0.5, Color::new(0.8, 0.6, 1.0, alpha * 0.8), false);
            }
            EK::Boss => {}
        }
    }

    /// Decoración sobre la superficie del bloque (zona, índice, volteada), si le toca una.
    pub(crate) fn deco_at(&self, tx: i32, ty: i32) -> Option<(usize, usize, bool)> {
        if self.level.get(tx, ty) != SOLID || self.level.get(tx, ty - 1) == SOLID || self.level.get(tx, ty - 1) == PLAT {
            return None;
        }
        let zone = self.level.zone_at_tile(tx);
        let h = art::hash(tx as i64, ty as i64 * 7 + 3);
        if (h % 100) >= self.scenery.deco_chance[zone] {
            return None;
        }
        Some((zone, (h / 100) as usize % self.scenery.deco[zone].len(), (h / 7).is_multiple_of(2)))
    }

    pub(crate) fn draw(&mut self) {
        self.bank.player.ensure(&self.equip, None);
        self.bank.player.ensure(&self.equip, self.plume());
        let mut screen_cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        screen_cam.render_target = Some(self.rt.clone());
        set_camera(&screen_cam);
        clear_background(BLACK);
        if self.scene == Scene::Titulo {
            self.draw_title();
        } else if self.scene == Scene::Tamoanchan {
            self.draw_refuge();
        } else if self.scene == Scene::Resumen {
            self.draw_resumen();
        } else {
            self.draw_bg();
            let sx = if self.shake > 0.0 { gen_range(-self.shake, self.shake) } else { 0.0 };
            let sy = if self.shake > 0.0 { gen_range(-self.shake, self.shake) } else { 0.0 };
            let cx = ((self.cam.x + sx) * 2.0).round() / 2.0;
            let cy = ((self.cam.y + sy) * 2.0).round() / 2.0;
            let mut wc = Camera2D::from_display_rect(Rect::new(cx, cy, VW, VH));
            wc.render_target = Some(self.rt.clone());
            set_camera(&wc);
            self.ensure_terrain();
            self.draw_world(cx, cy);
            set_camera(&screen_cam);
            let fz = self.level.zone_at_tile(((cx + VW / 2.0) / TS) as i32);
            self.scenery.draw_fg(fz, cx);
            if self.scene == Scene::Partida {
                self.draw_ambient_fx(self.run.depth, cx);
            }
            self.gather_lights();
            let dark = crate::hazards::draws_darkness(self.run.depth) && self.scene == Scene::Partida;
            let depth = if self.scene == Scene::Partida { self.run.depth } else { 0 };
            self.light.render(vec2(cx, cy), crate::light::ambient(depth, dark));
            set_camera(&screen_cam);
            self.light.composite();
            if self.scene == Scene::Partida {
                self.draw_glow_fx(self.run.depth, cx);
            }
            self.draw_hud();
            match self.state {
                State::Menu => self.draw_menu(),
                State::Dead => self.draw_dead(),
                State::Choice => self.draw_choice(),
                State::Playing => {}
            }
        }
        set_default_camera();
        clear_background(BLACK);
        let s = fit_scale(screen_width(), screen_height());
        let (w, h) = (RW as f32 * s, RH as f32 * s);
        let ox = ((screen_width() - w) / 2.0).floor();
        let oy = ((screen_height() - h) / 2.0).floor();
        draw_texture_ex(&self.rt.texture, ox, oy, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), flip_y: true, ..Default::default() });
    }

    /// Elementos animados del cielo (se dibujan entre el cielo y las demás capas).
    pub(crate) fn draw_sky_fx(&self, zone: usize, alpha: f32) {
        match zone {
            2 => {
                for i in 0..18 {
                    let fx = ((art::hash(i, 7) % 400) as f32 - self.cam.x * 0.3 + self.time * 4.0).rem_euclid(360.0) - 20.0;
                    let fy = 30.0 + (art::hash(i, 8) % 110) as f32 + (self.time * 1.3 + i as f32).sin() * 6.0;
                    draw_circle(fx, fy, 2.5, with_alpha(hex(0x5affc8), alpha * 0.18));
                    px_rect(fx - 0.5, fy - 0.5, 1.0, 1.0, with_alpha(hex(0xc8fff0), alpha * 0.9));
                }
            }
            // nivel 4: cráneos que flotan entre las nubes (moodboard 2)
            7 => {
                for i in 0..5 {
                    let x = ((art::hash(i, 30) % 500) as f32 - self.cam.x * 0.15 + self.time * 2.0).rem_euclid(VW + 40.0) - 20.0;
                    let y = 24.0 + (art::hash(i, 31) % 70) as f32 + (self.time * 0.8 + i as f32).sin() * 4.0;
                    let r = 5.0 + (art::hash(i, 32) % 4) as f32;
                    draw_circle(x, y, r, with_alpha(hex(0xd8d4e4), alpha * 0.85));
                    draw_rectangle(x - r * 0.55, y + r * 0.5, r * 1.1, r * 0.6, with_alpha(hex(0xc0bcd0), alpha * 0.85));
                    for ex in [-0.4, 0.4] {
                        draw_circle(x + ex * r, y + 0.5, r * 0.28, with_alpha(hex(0x10122a), alpha));
                    }
                }
            }
            3 => {
                let c = vec2(160.0, 52.0);
                draw_circle(c.x, c.y, 30.0, with_alpha(hex(0xff8a30), alpha * 0.15));
                draw_circle(c.x, c.y, 26.0, with_alpha(hex(0xffd080), alpha));
                draw_circle(c.x, c.y, 24.0, with_alpha(hex(0x050204), alpha));
                for k in 0..14 {
                    let ang = self.time * 0.25 + k as f32 * 0.449;
                    let r = 27.5 + (self.time * 2.0 + k as f32).sin() * 1.5;
                    px_rect(c.x + ang.cos() * r, c.y + ang.sin() * r, 1.0, 1.0, with_alpha(hex(0xfff0c0), alpha * 0.8));
                }
            }
            _ => {}
        }
    }

    pub(crate) fn draw_bg(&self) {
        let center = self.cam.x + VW / 2.0;
        let z = self.level.zone_at_tile((center / TS) as i32);
        self.draw_zone_bg(z, 1.0);
        // la transición entre zonas solo existe en el nivel lineal; cada sala tiene una zona fija
        if z + 1 < 4 && self.level.zone.is_none() {
            let b = self.level.zone_starts[z + 1] as f32 * TS;
            let fade = 200.0;
            if center > b - fade {
                let a = ((center - (b - fade)) / fade).clamp(0.0, 1.0);
                self.draw_zone_bg(z + 1, a);
            }
        }
    }

    pub(crate) fn draw_zone_bg(&self, z: usize, alpha: f32) {
        let layers = &self.scenery.bg[z];
        let tint = Color::new(1.0, 1.0, 1.0, alpha);
        for (i, l) in layers.iter().enumerate() {
            let off = self.cam.x * l.factor + self.time * l.drift;
            if l.factor == 0.0 && l.drift == 0.0 {
                draw_texture_ex(&l.tex, 0.0, l.y, tint, DrawTextureParams { dest_size: Some(scenery::static_size(l)), ..Default::default() });
            } else {
                let mut x = (-(off.rem_euclid(l.w)) * 2.0).round() / 2.0;
                while x < VW {
                    draw_texture_ex(&l.tex, x, l.y, tint, DrawTextureParams { dest_size: Some(vec2(l.w, l.h)), ..Default::default() });
                    x += l.w;
                }
            }
            if i == 0 {
                self.draw_sky_fx(z, alpha);
            }
        }
    }

    pub(crate) fn draw_world(&self, cx: f32, cy: f32) {
        let tx0 = (cx / TS).floor() as i32 - 1;
        let tx1 = tx0 + (VW / TS) as i32 + 3;
        let ty0 = (cy / TS).floor() as i32 - 1;
        let ty1 = ty0 + (VH / TS) as i32 + 3;
        let mut decos = Vec::new();
        // terreno horneado (ticket 018): una textura por cada 16 bloques
        if let Some(t) = &self.terrain {
            for (bx, tex) in &t.chunks {
                let (x, w) = (*bx as f32 * TS, tex.width() / 2.0);
                if x + w < cx - TS || x > cx + VW + TS {
                    continue;
                }
                draw_texture_ex(tex, x, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, tex.height() / 2.0)), ..Default::default() });
            }
        }
        let baked = |tx: i32, ty: i32| self.terrain.as_ref().is_some_and(|t| t.baked(tx, ty));
        for ty in ty0..ty1 {
            for tx in tx0..tx1 {
                if tx < 0 || tx >= self.level.w as i32 || ty < 0 || ty >= self.level.h as i32 {
                    continue;
                }
                let zone = self.level.zone_at_tile(tx);
                let t = self.level.get(tx, ty);
                let (x, y) = (tx as f32 * TS, ty as f32 * TS);
                match t {
                    SOLID => {
                        let top = self.level.get(tx, ty - 1) != SOLID;
                        let set = if top { &self.scenery.top[zone] } else { &self.scenery.fill[zone] };
                        // la variante 2 de relleno es un bloque especial (glifo, cráneo): que sea rara
                        let v = if top { scenery::variant(tx, ty, 3) } else if scenery::variant(tx, ty, 9) == 0 { 2 } else { scenery::variant(tx, ty, 2) };
                        // muros temporales (emboscada, puerta del jefe): bloque a bloque como antes
                        if !baked(tx, ty) {
                            set[v].draw(x, y, false, 0.5, WHITE, false);
                            if self.level.get(tx - 1, ty) != SOLID {
                                px_rect(x, y, 1.0, TS, Color::new(0.0, 0.0, 0.05, 0.35));
                            }
                            if self.level.get(tx + 1, ty) != SOLID {
                                px_rect(x + TS - 1.5, y, 1.5, TS, Color::new(0.0, 0.0, 0.05, 0.45));
                            }
                        }
                        if let Some((z, i, flip)) = self.deco_at(tx, ty) {
                            decos.push((z, i, x + TS / 2.0, y, flip));
                        }
                    }
                    PLAT => self.scenery.plat[zone].draw(x, y, false, 0.5, WHITE, false),
                    SPIKE => self.scenery.spike.draw(x, y, false, 0.5, WHITE, false),
                    WATER => {
                        // 0: agua, 1: aguas oscuras (nivel 8), 2: río de sangre (nivel 1)
                        let kind = water_kind(self.scene == Scene::Partida, self.run.depth);
                        self.scenery.water[kind].draw(x, y, false, 0.5, WHITE, false);
                        if self.level.get(tx, ty - 1) != WATER {
                            // superficie con oleaje
                            let c = match kind {
                                1 => hex(0x4ae0d0),
                                2 => hex(0xff6a5a),
                                _ => hex(0x9af0e0),
                            };
                            for k in 0..4 {
                                let ox = ((self.time * 6.0 + tx as f32 * 2.0 + k as f32 * 4.0) % TS).floor();
                                px_rect(x + ox, y + ((self.time * 3.0 + k as f32).sin() * 0.5).round(), 3.0, 0.5, with_alpha(c, 0.8));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some((l, r)) = self.ambush_bounds() {
            for wx in [l, r - TS] {
                for k in 0..self.level.h {
                    let y = k as f32 * TS + ((self.time * 6.0 + k as f32).sin()) * 2.0;
                    draw_rectangle(wx, y, TS, TS, with_alpha(hex(0x8a2ab8), 0.25));
                    px_rect(wx + 7.5 + (self.time * 9.0 + k as f32).sin() * 4.0, y, 1.0, TS, with_alpha(hex(0xd08aff), 0.6));
                }
            }
        }
        for (zone, i, x, y, flip) in decos {
            self.scenery.deco[zone][i].draw(x, y, flip, 0.5, WHITE, false);
            if zone == 5 && i == 2 {
                // grieta de lava que late
                let a = 0.35 + (self.time * 3.0 + x * 0.1).sin() * 0.2;
                draw_circle(x, y - 2.5, 5.0, with_alpha(hex(0xff8a1a), a * 0.5));
            }
            if zone == 1 && i == 1 {
                self.draw_flame(vec2(x, y - 9.0), 1.0);
            }
            if zone == 2 && i == 2 {
                for dx in [-5.5, -3.0, -0.5, 1.5] {
                    let fl = if (self.time * 9.0 + dx).sin() > 0.0 { 0.5 } else { 0.0 };
                    px_rect(x + dx + fl, y - 8.0 + dx.abs() * 0.2, 0.5, 1.5, hex(0xffb020));
                }
            }
        }
        self.draw_hazards();
        self.draw_boss_marks();
        self.draw_doors();
        self.draw_signs();
        // altares
        for a in &self.altars {
            if a.lit {
                draw_circle(a.pos.x, a.pos.y - 12.0, 14.0 + (self.time * 6.0).sin(), with_alpha(hex(0xff9a30), 0.12));
            }
            self.bank.altar.draw(a.pos.x, a.pos.y, false, 0.5, WHITE, false);
        }
        // objetos
        for pk in &self.pickups {
            let (x, y) = (pk.pos.x, pk.pos.y);
            match pk.kind {
                PickK::Feather => {
                    draw_circle(x, y, 7.0 + (self.time * 4.0).sin(), with_alpha(hex(0x3fd68a), 0.2));
                    self.bank.feather.draw(x, y, false, 0.5, WHITE, false);
                }
                PickK::Cacao => self.bank.cacao.draw(x, y, false, 0.5, WHITE, false),
                PickK::Boon(g) => {
                    let gc = hex(g.color());
                    draw_circle(x, y, 10.0 + (self.time * 4.0).sin() * 1.5, with_alpha(gc, 0.22));
                    draw_circle(x, y, 6.5, with_alpha(gc, 0.3));
                    self.bank.god_icons[g as usize].draw(x, y, false, 0.5, WHITE, false);
                }
                PickK::Codex(_) => {
                    draw_circle(x, y, 9.0 + (self.time * 4.0).sin(), with_alpha(hex(0xf0dcb0), 0.2));
                    self.bank.codex.draw(x, y, false, 0.5, WHITE, false);
                }
                PickK::Pact => {
                    draw_circle(x, y, 10.0 + (self.time * 4.0).sin() * 1.5, with_alpha(hex(0xb05ae0), 0.25));
                    self.bank.god_icons[4].draw(x, y, false, 0.5, WHITE, false);
                }
                PickK::Sacred => {
                    draw_circle(x, y, 10.0 + (self.time * 5.0).sin() * 1.5, with_alpha(hex(0xfff2c0), 0.3));
                    draw_circle_lines(x, y, 13.0, 0.5, with_alpha(hex(0xffd23f), 0.7));
                    self.bank.bones.draw(x, y, false, 0.5, WHITE, false);
                }
                PickK::Bones(_) => {
                    draw_circle(x, y, 7.0 + (self.time * 4.0).sin(), with_alpha(hex(0xe8e2cc), 0.18));
                    self.bank.bones.draw(x, y, false, 0.5, WHITE, false);
                }
            }
        }
        for e in &self.enemies {
            if e.pos.x + 60.0 < cx || e.pos.x - 60.0 > cx + VW {
                continue;
            }
            if e.dead {
                if e.kind != EK::Boss && e.dead_t < DEATH_TIME {
                    self.draw_enemy_death(e);
                }
                continue;
            }
            self.draw_enemy(e);
        }
        if self.state != State::Dead {
            self.draw_xolotl();
            self.draw_player_world();
        }
        for pr in &self.projs {
            let (x, y) = (pr.pos.x, pr.pos.y);
            let flip = pr.vel.x < 0.0;
            match pr.kind {
                PK::Wind => {
                    let sc = 0.5 * (pr.r / 5.0).max(1.0);
                    self.bank.wind.draw(x, y, flip, sc, with_alpha(WHITE, 0.95), false);
                }
                PK::Fire => {
                    draw_circle(x, y, 6.0, with_alpha(hex(0xff6a10), 0.25));
                    self.bank.fire_head.draw(x, y, flip, 0.5, WHITE, false);
                }
                PK::Rain => {
                    draw_circle(x, y, 7.0, with_alpha(hex(0xff6a10), 0.3));
                    self.bank.meteor.draw(x, y, false, 0.5, WHITE, false);
                }
                PK::Skull => {
                    draw_circle(x, y, 6.5, with_alpha(hex(0x8a3ab8), 0.35));
                    self.bank.skull.draw(x, y, flip, 0.5, WHITE, false);
                }
                PK::Shard => self.bank.shard.draw_rot(x, y, pr.vel.y.atan2(pr.vel.x), 0.5, WHITE),
                PK::Arrow => self.bank.arrow.draw_rot(x, y, pr.vel.y.atan2(pr.vel.x), 0.5, WHITE),
                PK::Wave => {
                    for k in 0..4 {
                        let h = 4.0 + ((pr.t * 20.0 + k as f32).sin().abs()) * 7.0;
                        let c = if pr.friendly { if k % 2 == 1 { hex(0xe0c890) } else { hex(0x8a6a48) } } else if k % 2 == 1 { hex(0x5a5078) } else { hex(0x1a1626) };
                        px_rect(x - 3.0 + k as f32 * 1.5, y + 6.0 - h, 1.5, h, c);
                    }
                }
            }
        }
        for p in &self.parts {
            let a = (p.life / p.max).clamp(0.0, 1.0);
            px_rect(p.pos.x, p.pos.y, p.size * 0.75, p.size * 0.75, with_alpha(p.color, a.sqrt()));
        }
        for t in &self.texts {
            font::draw_centered(&t.text, t.pos.x, t.pos.y, 1.0, with_alpha(t.color, (t.t / 0.4).min(1.0)));
        }
    }

    pub(crate) fn draw_flame(&self, p: Vec2, s: f32) {
        draw_circle(p.x, p.y, 7.0 * s, with_alpha(hex(0xff8a30), 0.15));
        for k in 0..5 {
            let f = k as f32;
            let h = (3.0 + ((self.time * 11.0 + f * 1.7).sin() + 1.0) * 1.8) * s;
            let x = p.x - 2.0 * s + f * s;
            let c = [hex(0xff3a10), hex(0xff6a10), hex(0xffb020), hex(0xff6a10), hex(0xff3a10)][k];
            px_rect(x, p.y - h, s.max(0.5), h, c);
            px_rect(x, p.y - h * 0.5, s.max(0.5), h * 0.5, hex(0xfff0a0));
        }
    }

    pub(crate) fn draw_enemy(&self, e: &Enemy) {
        let foot = vec2(e.pos.x + e.size.x / 2.0, e.pos.y + e.size.y);
        let c = e.center();
        if e.spawn_t > 0.0 {
            // portal de aparición
            let r = 4.0 + (0.6 - e.spawn_t.min(0.6)) * 18.0;
            draw_circle(c.x, c.y, r, with_alpha(hex(0x5a1a7a), 0.5));
            draw_circle_lines(c.x, c.y, r, 0.5, hex(0xd08aff));
            return;
        }
        let tele = e.state == 1 && e.kind != EK::Boss;
        let blink = ((self.time * 18.0) as i32) % 2 == 0;
        let flash = e.flash > 0.0 || (tele && blink && e.timer < 0.25);
        let tint = if e.burn > 0.0 { Color::new(1.0, 0.72, 0.55, 1.0) } else if tele { Color::new(1.0, 0.8, 0.75, 1.0) } else { WHITE };
        let flip = e.facing < 0.0;
        let walk = ((e.t * 8.0) as usize) % 4;
        // reposo (ticket 023): los de a pie respiran cuando están quietos
        let foot = if e.state == 0 && e.vel.x.abs() <= 5.0 && matches!(e.kind, EK::Skeleton | EK::Shield | EK::Archer | EK::Jaguar) {
            foot + vec2(0.0, ((e.t * 2.5).sin() * 0.5).round() * 0.5)
        } else {
            foot
        };
        let b = &self.bank;
        if tele {
            // anticipación (ticket 023): un halo que late detrás del enemigo mientras prepara el golpe
            let pulse = 0.5 + (self.time * 14.0).sin() * 0.5;
            draw_circle(c.x, c.y - 2.0, 9.0 + pulse * 2.0, with_alpha(hex(0xff3a2a), 0.12 + pulse * 0.1));
        }
        match e.kind {
            EK::Skeleton => {
                let s = match e.state {
                    _ if e.flash > 0.05 || e.stun > 0.0 => &b.skel_hurt,
                    1 => &b.skel_windup,
                    2 => &b.skel_strike,
                    _ => &b.skeleton[if e.vel.x.abs() > 5.0 { walk } else { 0 }],
                };
                s.draw(foot.x, foot.y + 1.0, flip, 0.5, tint, flash);
            }
            EK::Shield => {
                let s = if e.flash > 0.05 || e.stun > 0.0 {
                    if e.shield_hp > 0 { &b.shield_hurt } else { &b.skel_hurt }
                } else if e.shield_hp > 0 {
                    match e.state {
                        1 => &b.shield_windup,
                        2 => &b.shield_bash,
                        _ => &b.shield[if e.vel.x.abs() > 5.0 { walk } else { 0 }],
                    }
                } else {
                    match e.state {
                        1 => &b.skel_windup,
                        2 => &b.skel_strike,
                        _ => &b.skeleton[if e.vel.x.abs() > 5.0 { walk } else { 0 }],
                    }
                };
                s.draw(foot.x, foot.y + 1.0, flip, 0.5, tint, flash);
            }
            EK::Archer => {
                if e.state == 1 {
                    // línea de mira punteada
                    let a = c - vec2(0.0, 3.0);
                    let d = (self.player.center() - a).normalize_or_zero();
                    for k in 0..12 {
                        if (k + (self.time * 20.0) as i32) % 3 != 0 {
                            let q = a + d * (8.0 + k as f32 * 7.0);
                            px_rect(q.x, q.y, 1.0, 1.0, with_alpha(hex(0xff4040), 0.6));
                        }
                    }
                }
                let s = if e.flash > 0.05 || e.stun > 0.0 {
                    &b.archer_hurt
                } else if e.state == 1 {
                    &b.archer_draw
                } else {
                    &b.archer[if e.vel.x.abs() > 5.0 { walk } else { 0 }]
                };
                s.draw(foot.x, foot.y + 1.0, flip, 0.5, tint, flash);
            }
            EK::Jaguar | EK::Eagle => {
                let set = if e.kind == EK::Jaguar { &b.jaguar } else { &b.eagle };
                let s = if e.stun > 0.0 {
                    &set.hurt
                } else {
                    match e.state {
                        1 => &set.windup,
                        2 => &set.strike,
                        _ => {
                            if e.kind == EK::Eagle {
                                &set.run[((e.t * 6.0) as usize) % 4]
                            } else if e.vel.x.abs() > 5.0 {
                                &set.run[((e.t * 10.0) as usize) % 4]
                            } else {
                                &set.run[0]
                            }
                        }
                    }
                };
                s.draw(foot.x, foot.y + 0.5, flip, 0.5, tint, flash);
            }
            EK::Bat => {
                let f = if e.state == 0 { 1 } else { ((e.t * if e.state == 1 { 24.0 } else { 12.0 }) as usize) % 4 };
                b.bat[f].draw(c.x, c.y, flip, 0.5, tint, flash);
            }
            EK::Tzitzimitl => {
                let glow = if tele { 0.3 } else { 0.12 };
                draw_circle(c.x, c.y, 14.0, with_alpha(hex(0x8a3ab8), glow + (e.t * 3.0).sin() * 0.04));
                b.tzitzi[((e.t * 5.0) as usize) % 4].draw(foot.x, foot.y + 4.0, flip, 0.5, tint, flash);
            }
            EK::Boss => {
                let wind = crate::boss::winding(e.state);
                let bt = wind && ((e.t * 16.0) as i32) % 2 == 0;
                let fl = e.flash > 0.0 || (bt && ((e.t * 32.0) as i32) % 4 == 0);
                let tint = if bt { Color::new(1.0, 0.85, 0.85, 1.0) } else { tint };
                match self.boss_kind() {
                    crate::boss::BossKind::Tezcatlipoca => {
                        let s = match e.state {
                            1 | 11 => &b.boss.leap,
                            2 | 4 | 5 => &b.boss.windup,
                            3 | 90 => &b.boss.summon,
                            41 => &b.boss.charge[((e.t * 10.0) as usize) % 2],
                            _ => &b.boss.idle[((e.t * 2.0) as usize) % 2],
                        };
                        // Itztlacoliuhqui: obsidiana helada
                        let tint = if self.boss_p2 { Color::new(tint.r * 0.75, tint.g * 0.88, tint.b, 1.0) } else { tint };
                        s.draw(foot.x, foot.y + 1.0, flip, boss_scale(crate::boss::BossKind::Tezcatlipoca), tint, fl);
                    }
                    crate::boss::BossKind::Itzpapalotl => {
                        let s = match e.state {
                            11 => &b.itz[4],
                            12 => &b.itz[5],
                            1..=4 => &b.itz[if bt { 5 } else { 2 }],
                            _ => &b.itz[[0, 1, 2, 1][((e.t * 9.0) as usize) % 4]],
                        };
                        if e.state == 12 {
                            // aterrizada y expuesta: estrellas
                            for k in 0..3 {
                                let a = self.time * 8.0 + k as f32 * 2.1;
                                px_rect(c.x + a.cos() * 10.0, e.pos.y - 6.0 + a.sin() * 2.0, 1.0, 1.0, hex(0xfff08a));
                            }
                        }
                        s.draw(foot.x, foot.y + 1.0, flip, boss_scale(crate::boss::BossKind::Itzpapalotl), tint, fl);
                    }
                    crate::boss::BossKind::Mictlantecuhtli => {
                        let s = match e.state {
                            1 | 50 => &b.mict[3],
                            2 | 3 => &b.mict[2],
                            _ => &b.mict[((e.t * 2.0) as usize) % 2],
                        };
                        s.draw(foot.x, foot.y + 1.0, flip, boss_scale(crate::boss::BossKind::Mictlantecuhtli), tint, fl);
                    }
                }
                if wind {
                    let col = if blink { hex(0xffe040) } else { hex(0xff4040) };
                    // el "!" va sobre la cabeza del dibujo, que es más alto que el hitbox (ticket 024)
                    let extra = (boss_scale(self.boss_kind()) - 0.5) * 2.0 * e.size.y;
                    font::draw_centered("!", c.x, e.pos.y - 14.0 - extra, 2.0, col);
                }
            }
        }
        // aviso de ataque
        if tele {
            let y = e.pos.y - 12.0 - if e.kind == EK::Jaguar || e.kind == EK::Eagle { 8.0 } else { 0.0 };
            let col = if blink { hex(0xffe040) } else { hex(0xff4040) };
            font::draw_centered("!", c.x, y, 2.0, col);
        }
        // aturdido en el aire: estrellitas
        if e.stun > 0.3 && !e.on_ground && e.kind != EK::Boss {
            for k in 0..3 {
                let a = self.time * 8.0 + k as f32 * 2.1;
                px_rect(c.x + a.cos() * 6.0, e.pos.y - 4.0 + a.sin() * 2.0, 1.0, 1.0, hex(0xfff08a));
            }
        }
        if e.kind != EK::Boss && e.hp < e.max_hp {
            let w = e.size.x.max(10.0);
            px_rect(e.pos.x - 0.5, e.pos.y - 5.5, w + 1.0, 2.5, hex(0x140810));
            px_rect(e.pos.x, e.pos.y - 5.0, w * e.hp.max(0) as f32 / e.max_hp as f32, 1.5, hex(0xd8343a));
        }
        if e.kind == EK::Shield && e.shield_hp > 0 {
            for k in 0..e.shield_hp {
                px_rect(e.pos.x + k as f32 * 2.0, e.pos.y - 8.0, 1.5, 1.5, hex(0xd8a030));
            }
        }
    }

    pub(crate) fn draw_player_world(&self) {
        let p = &self.player;
        let st = self.stats();
        if self.state == State::Dead {
            // muerte (ticket 022): cae hacia atrás desde la pose de daño y queda tendido, apagándose
            if let Some(set) = self.bank.player.get(&self.equip, self.plume()) {
                let (rot, tint) = death_fall(self.state_t, p.facing);
                let foot = vec2(p.pos.x + PW / 2.0, p.pos.y + PH);
                set.hurt.draw_rot_flip(foot.x, foot.y, rot, 0.5, tint, p.facing < 0.0);
            }
            return;
        }
        if p.invuln > 0.0 && p.dash_t <= 0.0 && ((self.time * 20.0) as i32) % 2 == 0 && p.hurt_flash <= 0.0 {
            return;
        }
        let Some(set) = self.bank.player.get(&self.equip, self.plume()) else { return };
        let prog = if p.attack_dur > 0.0 { (1.0 - p.attack_t / p.attack_dur).clamp(0.0, 0.999) } else { 1.0 };
        let f3 = (prog * 3.0) as usize;
        let f2 = if prog < 0.35 { 0 } else { 1 };
        let spr = if p.dash_t > 0.0 {
            &set.dodge
        } else if p.hurt_flash > 0.0 || (p.invuln > 0.75 && p.dash_t <= 0.0) {
            &set.hurt
        } else if p.mv == Move::Slam {
            &set.slam
        } else if p.attack_t > 0.0 {
            match p.mv {
                Move::G2 => &set.combo2[f3],
                Move::G3 => &set.combo3[f3],
                Move::Launch => &set.launch[f2],
                Move::Air => &set.air[f2],
                _ => &set.attack[f3],
            }
        } else if p.gliding {
            &set.glide
        } else if !p.on_ground {
            if p.vel.y < 0.0 {
                &set.jump
            } else {
                &set.fall
            }
        } else if p.vel.x.abs() > 10.0 {
            &set.run[((p.anim * 9.0) as usize) % 6]
        } else {
            &set.idle[((self.time * 3.0) as usize) % 4]
        };
        let foot = vec2(p.pos.x + PW / 2.0, p.pos.y + PH);
        let flip = p.facing < 0.0;
        let c = p.center();
        if p.dash_t > 0.0 {
            for k in 1..4 {
                spr.draw(foot.x - p.facing * k as f32 * 7.0, foot.y, flip, 0.5, with_alpha(hex(0xbfe4ff), 0.35 - k as f32 * 0.08), true);
            }
        }
        if p.frenzy_t > 0.0 {
            draw_circle(c.x, c.y, 16.0 + (self.time * 10.0).sin(), with_alpha(hex(0xffd23f), 0.12));
            for k in 1..3 {
                spr.draw(foot.x - p.vel.x * 0.02 * k as f32, foot.y - p.vel.y * 0.015 * k as f32, flip, 0.5, with_alpha(hex(0xffd23f), 0.3 - k as f32 * 0.1), true);
            }
        }
        if p.mv == Move::Slam {
            for k in 1..4 {
                spr.draw(foot.x, foot.y - k as f32 * 6.0, flip, 0.5, with_alpha(hex(0xfff2c0), 0.3 - k as f32 * 0.07), true);
            }
        }
        spr.draw(foot.x, foot.y, flip, 0.5, WHITE, p.hurt_flash > 0.0);
        if st.shield && p.shield_t <= 0.0 {
            let r = 15.0 + (self.time * 4.0).sin() * 0.5;
            draw_circle(c.x, c.y, r, with_alpha(hex(0x3ec9a0), 0.08));
            draw_circle_lines(c.x, c.y, r, 0.5, with_alpha(hex(0x8fe0c4), 0.6 + (self.time * 4.0).sin() * 0.2));
        }
        let swinging = matches!(p.mv, Move::G1 | Move::G2 | Move::G3 | Move::Air | Move::Launch) && p.attack_t > 0.0 && (0.3..0.85).contains(&prog);
        if swinging {
            let col = if p.crit_next || p.frenzy_t > 0.0 {
                hex(0xffd23f)
            } else {
                match self.equip.weapon {
                    Set::Fuego => hex(0xffa040),
                    Set::Viento => hex(0xdff4ff),
                    Set::Jade => hex(0x8fe0c4),
                    Set::Quetzal => hex(0xfff2c0),
                }
            };
            let reach = st.melee_range / 20.0;
            match p.mv {
                Move::G3 => self.bank.slash.draw(c.x + p.facing * 2.0, c.y, flip, 0.5 * (reach + 0.5), with_alpha(col, 0.9), false),
                Move::Launch => {
                    let rot = -std::f32::consts::FRAC_PI_2;
                    self.bank.slash.draw_rot(c.x + p.facing * 8.0, c.y + 4.0, rot, 0.5 * reach.max(0.8), with_alpha(col, 0.8));
                }
                _ => self.bank.slash.draw(c.x + p.facing * 2.0, c.y - 1.0, flip, 0.5 * reach.max(0.8), with_alpha(col, 0.75), false),
            }
        }
    }

    /// Puertas de salida con la recompensa visible encima (HU-1).
    fn draw_doors(&self) {
        let pr = self.player.rect();
        for d in &self.doors {
            let s = if d.open { &self.bank.door_open } else { &self.bank.door };
            if d.open {
                draw_circle(d.pos.x, d.pos.y - 12.0, 15.0 + (self.time * 3.0).sin(), with_alpha(hex(0x8a3ab8), 0.12));
            }
            s.draw(d.pos.x, d.pos.y, false, 0.5, WHITE, false);
            let a = if d.open { 1.0 } else { 0.55 };
            let iy = d.pos.y - 34.0 + (self.time * 2.5 + d.pos.x).sin() * 1.0;
            let tint = with_alpha(WHITE, a);
            let label = match (d.reward, d.exit) {
                (Some(rw), _) => {
                    match rw {
                        Reward::Pluma => self.bank.feather.draw(d.pos.x, iy, false, 0.5, tint, false),
                        Reward::Curacion => self.bank.cacao.draw(d.pos.x, iy, false, 0.5, tint, false),
                        Reward::Huesos => self.bank.bones.draw(d.pos.x, iy, false, 0.5, tint, false),
                        Reward::Bendicion(g) => self.bank.god_icons[g as usize].draw(d.pos.x, iy, false, 0.5, tint, false),
                        Reward::Pacto => self.bank.god_icons[4].draw(d.pos.x, iy, false, 0.5, tint, false),
                        Reward::Codice => self.bank.codex.draw(d.pos.x, iy, false, 0.5, tint, false),
                    }
                    rw.label().to_string()
                }
                (None, Exit::Nivel) => format!("Nivel {}", self.run.depth + 1),
                (None, Exit::Refugio) => "Tamoanchan".to_string(),
                (None, Exit::Sala) => String::new(),
            };
            if !label.is_empty() {
                font::draw_centered(&label, d.pos.x, iy - 12.0, 1.0, with_alpha(hex(0xf0dcb0), a));
            }
            if d.exit == Exit::Nivel && d.reward.is_some() {
                font::draw_centered(&format!("Nivel {}", self.run.depth + 1), d.pos.x, d.pos.y + 2.0, 1.0, with_alpha(hex(0xd08aff), a));
            }
            if d.open && d.rect().overlaps(&pr) {
                font::draw_centered("Arriba / E: entrar", d.pos.x, d.pos.y - 50.0, 1.0, WHITE);
            }
        }
    }

    /// Color del penacho: el dios dominante, solo durante una partida.
    pub(crate) fn plume(&self) -> Option<crate::boons::God> {
        if self.scene == Scene::Partida {
            self.build.dominant_god()
        } else {
            None
        }
    }

    /// Letreros del prólogo: estaca con hoja de amate; el texto aparece al acercarse.
    fn draw_signs(&self) {
        let pc = self.player.center();
        for (pos, i) in &self.signs {
            px_rect(pos.x - 0.5, pos.y - 14.0, 1.5, 14.0, hex(0x5e3618));
            px_rect(pos.x - 6.0, pos.y - 18.0, 12.0, 8.0, hex(0xe8dcb8));
            px_rect(pos.x - 4.0, pos.y - 16.0, 8.0, 1.0, hex(0xa83a2a));
            px_rect(pos.x - 4.0, pos.y - 13.5, 6.0, 1.0, hex(0x1d7a62));
            let d = (pc.x - pos.x).abs();
            if d < 90.0 {
                let a = (1.0 - (d - 50.0).max(0.0) / 40.0).clamp(0.0, 1.0);
                let lines = font::wrap(crate::level::PROLOGUE_SIGNS[*i as usize], 34);
                let h = lines.len() as f32 * 7.0 + 4.0;
                let x = (pos.x - 70.0).max(self.cam.x + 2.0).min(self.cam.x + VW - 142.0);
                let y = pos.y - 24.0 - h;
                draw_rectangle(x, y, 140.0, h, Color::new(0.06, 0.03, 0.08, 0.85 * a));
                for (k, l) in lines.iter().enumerate() {
                    font::draw(l, x + 3.0, y + 2.0 + k as f32 * 7.0, 1.0, with_alpha(hex(0xf0dcb0), a));
                }
            }
        }
    }
}

/// Escala del render target a la ventana: entera si casi llena la ventana (píxeles parejos);
/// si la entera dejaría mucho borde negro (p. ej. 768x432 en 1280x720), fraccionaria (ticket 015).
pub fn fit_scale(sw: f32, sh: f32) -> f32 {
    let fit = (sw / RW as f32).min(sh / RH as f32);
    let whole = fit.floor();
    if whole >= 1.0 && whole / fit >= 0.8 {
        whole
    } else {
        fit
    }
}

#[cfg(test)]
mod fit_tests {
    use super::*;

    #[test]
    fn the_game_fills_the_window() {
        // ventana por defecto: la escala entera (1x) dejaría 40% de borde, se usa la fraccionaria
        assert!((fit_scale(1280.0, 720.0) - 1280.0 / RW as f32).abs() < 1e-4);
        // pantalla completa 1920x1080 (2.5x): se usa 2x, píxeles parejos
        assert_eq!(fit_scale(1920.0, 1080.0), 2.0);
        // 1536x864 es exactamente 2x
        assert_eq!(fit_scale(1536.0, 864.0), 2.0);
        // ventana más chica que el render target: se reduce
        assert!(fit_scale(640.0, 360.0) < 1.0);
    }
}

/// Qué agua se dibuja: aguas oscuras en el nivel 8, río de sangre en el nivel 1, agua clara en el resto
/// (p. ej. el día Atl o el prólogo).
pub fn water_kind(in_run: bool, depth: u8) -> usize {
    match (in_run, depth) {
        (true, 8) => 1,
        (true, 1) => 2,
        _ => 0,
    }
}

/// Luz de una decoración: (color, radio, intensidad, altura sobre el bloque).
pub fn deco_light(zone: usize, i: usize) -> Option<(Color, f32, f32, f32)> {
    match (zone, i) {
        // prólogo: antorchas del templo y velas del Mictlán
        (1, 1) => Some((Color::new(1.0, 0.6, 0.2, 1.0), 34.0, 0.45, -9.0)),
        (2, 2) => Some((Color::new(1.0, 0.75, 0.3, 1.0), 22.0, 0.3, -8.0)),
        // nivel 2: grietas de lava
        (5, 2) => Some((Color::new(1.0, 0.45, 0.1, 1.0), 30.0, 0.42, -2.0)),
        // nivel 3: cristales de obsidiana con reflejo de jade
        (6, _) => Some((Color::new(0.25, 1.0, 0.65, 1.0), 20.0, 0.26, -10.0)),
        // nivel 5: braseros; nivel 6: antorchas de fuego frío
        (8, 2) => Some((Color::new(1.0, 0.55, 0.2, 1.0), 32.0, 0.42, -6.0)),
        (9, 2) => Some((Color::new(0.4, 0.8, 1.0, 1.0), 30.0, 0.4, -12.0)),
        // nivel 7: corazones en ofrenda; nivel 8: hongos luminosos; nivel 9: braseros de fuego fantasma
        (10, 1) | (10, 2) => Some((Color::new(1.0, 0.25, 0.2, 1.0), 24.0, 0.35, -5.0)),
        (11, _) => Some((Color::new(0.3, 1.0, 0.9, 1.0), 26.0, 0.55, -6.0)),
        (12, 0) => Some((Color::new(0.5, 1.0, 0.75, 1.0), 30.0, 0.45, -12.0)),
        _ => None,
    }
}

#[cfg(test)]
mod scene_light_tests {
    use super::*;

    #[test]
    fn each_river_has_its_own_water() {
        assert_eq!(water_kind(true, 1), 2, "Apanohuaya: río de sangre");
        assert_eq!(water_kind(true, 8), 1, "Aguas oscuras");
        assert_eq!(water_kind(true, 4), 0, "agua del día Atl en otro nivel");
        assert_eq!(water_kind(false, 1), 0, "el prólogo usa agua clara");
    }

    #[test]
    fn glowing_decorations_light_the_biomes_of_the_moodboard() {
        assert!(deco_light(5, 2).is_some(), "lava del nivel 2");
        assert!((0..3).all(|i| deco_light(6, i).is_some()), "cristales del nivel 3");
        assert!(deco_light(8, 2).is_some() && deco_light(9, 2).is_some(), "braseros y antorchas de 5 y 6");
        assert!((0..3).all(|i| deco_light(11, i).is_some()), "hongos del nivel 8: lo único que alumbra además del aura");
        assert!(deco_light(10, 1).is_some() && deco_light(12, 0).is_some());
        assert!(deco_light(4, 0).is_none());
    }
}

/// Giro y tinte de la caída al morir: medio segundo para caer de espaldas (90°) y luego se apaga.
pub fn death_fall(t: f32, facing: f32) -> (f32, Color) {
    let k = (t / 0.5).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - k) * (1.0 - k);
    let rot = -facing.signum() * ease * std::f32::consts::FRAC_PI_2;
    let fade = 1.0 - ((t - 0.6) / 1.4).clamp(0.0, 1.0) * 0.55;
    (rot, Color::new(fade, fade * 0.95, fade * 0.95, 1.0))
}

#[cfg(test)]
mod death_tests {
    use super::*;

    #[test]
    fn the_hero_falls_backwards_and_fades() {
        let (r0, c0) = death_fall(0.0, 1.0);
        assert_eq!(r0, 0.0);
        assert_eq!(c0.r, 1.0);
        let (r1, _) = death_fall(0.5, 1.0);
        assert!((r1 + std::f32::consts::FRAC_PI_2).abs() < 1e-4, "de frente a la derecha cae hacia la izquierda");
        let (rl, _) = death_fall(2.0, -1.0);
        assert!(rl > 0.0, "de frente a la izquierda cae hacia la derecha");
        let (_, c2) = death_fall(2.2, 1.0);
        assert!(c2.r < 0.5, "al final está apagado");
    }
}

/// Duración de la animación de muerte de los enemigos.
pub const DEATH_TIME: f32 = 0.6;

/// Giro, hundimiento y opacidad de un enemigo que muere: cae hacia atrás (contrario a donde mira).
pub fn enemy_death(t: f32, facing: f32) -> (f32, f32, f32) {
    let k = (t / (DEATH_TIME * 0.6)).clamp(0.0, 1.0);
    let rot = -facing.signum() * k * 1.4;
    let sink = ((t - DEATH_TIME * 0.4) / (DEATH_TIME * 0.6)).clamp(0.0, 1.0) * 4.0;
    let alpha = 1.0 - ((t - DEATH_TIME * 0.3) / (DEATH_TIME * 0.7)).clamp(0.0, 1.0);
    (rot, sink, alpha)
}

#[cfg(test)]
mod enemy_death_tests {
    use super::*;

    #[test]
    fn enemies_fall_back_sink_and_vanish() {
        let (r0, s0, a0) = enemy_death(0.0, 1.0);
        assert_eq!((r0, s0, a0), (0.0, 0.0, 1.0));
        let (r, _, _) = enemy_death(DEATH_TIME * 0.6, 1.0);
        assert!(r < -1.0, "mirando a la derecha cae hacia la izquierda");
        let (r, _, _) = enemy_death(DEATH_TIME * 0.6, -1.0);
        assert!(r > 1.0);
        let (_, s, a) = enemy_death(DEATH_TIME, 1.0);
        assert!(s > 3.5 && a <= 0.0, "al terminar está hundido e invisible");
    }
}

/// Escala de dibujo de cada jefe (el hitbox no cambia; decisión P2 de la definición del rediseño).
/// Tezcatlipoca se ve 1.5 veces más grande que antes; los otros dos, algo más imponentes.
pub fn boss_scale(k: crate::boss::BossKind) -> f32 {
    match k {
        crate::boss::BossKind::Tezcatlipoca => 0.75,
        crate::boss::BossKind::Itzpapalotl => 0.55,
        crate::boss::BossKind::Mictlantecuhtli => 0.6,
    }
}

#[cfg(test)]
mod boss_scale_tests {
    use super::*;
    use crate::boss::BossKind;

    #[test]
    fn tezcatlipoca_is_drawn_at_least_half_again_as_big() {
        assert!(boss_scale(BossKind::Tezcatlipoca) >= 0.5 * 1.5, "antes se dibujaba a 0.5");
        for k in [BossKind::Itzpapalotl, BossKind::Mictlantecuhtli] {
            assert!(boss_scale(k) >= 0.5);
        }
    }
}
