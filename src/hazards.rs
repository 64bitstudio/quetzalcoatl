//! Peligros propios de cada nivel del Mictlán (ticket 009). Los coloca `rooms::hazards` (puro) y aquí
//! cobran vida mientras la sala no esté despejada: siempre avisan antes de dañar (telegrafía) y ninguno
//! bloquea el camino de forma permanente. Los niveles 7 (robo de corazones) y 8 (oscuridad) son efectos
//! globales: `heart_steal` y `draws_darkness`.

use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::art::{hex, px_rect, with_alpha, VH, VW};
use crate::audio::Sfx;
use crate::game::*;
use crate::level::{HazardDef, HazardKind, SOLID, TS};

/// Momento del ciclo de un peligro.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Calma,
    Aviso,
    Activo,
}

/// Ciclo de `period` s que termina con `warn` s de aviso y `active` s de peligro.
pub fn cycle(t: f32, period: f32, warn: f32, active: f32) -> Phase {
    let m = t.rem_euclid(period);
    if m < period - warn - active {
        Phase::Calma
    } else if m < period - active {
        Phase::Aviso
    } else {
        Phase::Activo
    }
}

/// Segundos transcurridos dentro de la fase activa (0 si no está activa).
fn active_time(t: f32, period: f32, active: f32) -> f32 {
    let m = t.rem_euclid(period);
    (m - (period - active)).max(0.0)
}

/// (periodo, aviso, activo) de cada peligro cíclico.
pub fn timing(k: HazardKind) -> (f32, f32, f32) {
    match k {
        HazardKind::Cerros => (6.0, 1.2, 1.6),
        HazardKind::Navajas => (3.2, 0.8, 0.7),
        HazardKind::Viento => (6.5, 1.2, 2.0),
        HazardKind::Flechas => (3.6, 1.0, 0.4),
        HazardKind::Humo => (4.5, 1.0, 1.4),
        HazardKind::Meteoros => (4.2, 1.0, 0.4),
        HazardKind::Corriente(_) | HazardKind::Bandera => (1.0, 0.0, 1.0),
    }
}

/// Cuánto entra cada cerro desde su pared (fracción del ancho, 0..=`CRUSH_MAX`): sube, se sostiene y vuelve.
pub const CRUSH_MAX: f32 = 0.36;
pub fn crush_extent(t: f32) -> f32 {
    let (period, _, active) = timing(HazardKind::Cerros);
    if cycle(t, period, 0.0, active) != Phase::Activo {
        return 0.0;
    }
    let a = active_time(t, period, active);
    let ramp = 0.3;
    let f = if a < ramp { a / ramp } else if a > active - ramp { (active - a) / ramp } else { 1.0 };
    f.clamp(0.0, 1.0) * CRUSH_MAX
}

/// Dirección de la ráfaga de viento en el ciclo actual (alterna).
pub fn wind_dir(t: f32) -> f32 {
    let (period, _, _) = timing(HazardKind::Viento);
    if ((t / period).floor() as i64).rem_euclid(2) == 0 {
        1.0
    } else {
        -1.0
    }
}

/// Estandartes: daño que recibe un enemigo protegido (la mitad, redondeando a favor del jugador).
pub fn banner_damage(dmg: i32, protected: bool) -> i32 {
    if protected {
        (dmg + 1) / 2
    } else {
        dmg
    }
}

pub const BANNER_RADIUS: f32 = 72.0;
pub const BANNER_HP: i32 = 5;

pub struct Hazard {
    pub def: HazardDef,
    pub t: f32,
    pub hp: i32,
    pub hit_cd: f32,
    /// Flechas: centro del blanco elegido al empezar el aviso, y piso bajo él.
    pub aim: Vec2,
    prev: Phase,
    /// Enemigos ya golpeados en esta activación.
    hit: Vec<usize>,
}

impl Hazard {
    pub fn new(def: HazardDef) -> Hazard {
        Hazard { def, t: def.phase, hp: BANNER_HP, hit_cd: 0.0, aim: Vec2::ZERO, prev: Phase::Calma, hit: Vec::new() }
    }
    fn rect(&self) -> Rect {
        Rect::new(self.def.x, self.def.y, self.def.w, self.def.h)
    }
    pub fn phase(&self) -> Phase {
        let (p, w, a) = timing(self.def.kind);
        cycle(self.t, p, w, a)
    }
    /// Rectángulos que dañan ahora mismo.
    fn harm_rects(&self) -> Vec<Rect> {
        let d = &self.def;
        match d.kind {
            HazardKind::Cerros => {
                let e = crush_extent(self.t) * d.w;
                if e <= 0.0 {
                    return Vec::new();
                }
                vec![Rect::new(d.x, d.y, e, d.h), Rect::new(d.x + d.w - e, d.y, e, d.h)]
            }
            HazardKind::Navajas if self.phase() == Phase::Activo => vec![Rect::new(d.x, d.y + 6.0, d.w, TS - 6.0)],
            HazardKind::Humo if self.phase() == Phase::Activo => vec![Rect::new(d.x - 4.0, d.y, d.w + 8.0, d.h)],
            _ => Vec::new(),
        }
    }
}

/// Teyollocualoyan: al recibir daño, el enemigo más cercano te arranca corazón y se cura.
pub fn heart_steal(depth: u8) -> bool {
    depth == 7
}

/// Apanohualoyan: aguas oscuras, visibilidad reducida.
pub fn draws_darkness(depth: u8) -> bool {
    depth == 8
}

impl Game {
    pub(crate) fn load_hazards(&mut self) {
        self.hazards = self.level.hazards.iter().map(|d| Hazard::new(*d)).collect();
    }

    /// ¿El enemigo `i` está protegido por un estandarte en pie?
    pub(crate) fn banner_protects(&self, i: usize) -> bool {
        let c = self.enemies[i].center();
        !self.run.cleared
            && self.hazards.iter().any(|h| h.def.kind == HazardKind::Bandera && h.hp > 0 && (h.rect().center() - c).length() < BANNER_RADIUS)
    }

    /// Los golpes del jugador también rompen estandartes.
    pub(crate) fn hit_banners(&mut self, hb: Rect, swing: u32) {
        let mut broke = None;
        for h in self.hazards.iter_mut() {
            if h.def.kind == HazardKind::Bandera && h.hp > 0 && h.hit_cd <= 0.0 && hb.overlaps(&h.rect()) {
                h.hp -= 1;
                h.hit_cd = 0.25;
                let _ = swing;
                if h.hp <= 0 {
                    broke = Some(h.rect().center());
                }
            }
        }
        if let Some(c) = broke {
            self.burst(c, 30, hex(0xf2c14e), 90.0, 0.7, 60.0);
            self.ftext(c - vec2(0.0, 18.0), "¡Estandarte roto!", hex(0xf2c14e));
            self.audio.play(Sfx::Shield);
        }
    }

    pub(crate) fn update_hazards(&mut self, dt: f32) {
        if self.run.cleared || self.hazards.is_empty() {
            for h in self.hazards.iter_mut() {
                h.hit_cd -= dt;
            }
            return;
        }
        let pr = self.player.rect();
        let pc = self.player.center();
        let mut hurt: Vec<f32> = Vec::new();
        let mut spawn: Vec<Proj> = Vec::new();
        let mut fx: Vec<(Vec2, usize, Color, f32)> = Vec::new();
        let xolotl_near = self.xolotl_active() && (self.xolotl.center() - pc).length() < 40.0;
        let cam = self.cam;
        for h in self.hazards.iter_mut() {
            h.t += dt;
            h.hit_cd -= dt;
            let ph = h.phase();
            let entered = ph != h.prev;
            h.prev = ph;
            if entered {
                h.hit.clear();
            }
            let d = h.def;
            match d.kind {
                HazardKind::Corriente(dir) => {
                    if h.rect().contains(pc) {
                        // Xólotl, que cruza a los muertos, te ayuda contra la corriente
                        let k = if xolotl_near { 0.4 } else { 1.0 };
                        // empuja solo si no hay pared en el borde de destino (no te mete en la roca)
                        let dx = dir as f32 * 46.0 * k * dt;
                        let p = self.player.pos;
                        let edge = if dx > 0.0 { p.x + PW + dx } else { p.x + dx };
                        if !self.level.solid_at(edge, p.y + 1.0) && !self.level.solid_at(edge, p.y + PH - 1.0) {
                            self.player.pos.x += dx;
                        }
                    }
                    if gen_range(0, 6) == 0 {
                        fx.push((vec2(gen_range(d.x, d.x + d.w), d.y + 1.0), 1, hex(0x9af0e0), dir as f32 * 40.0));
                    }
                }
                HazardKind::Viento => {
                    let dirw = wind_dir(h.t);
                    match ph {
                        Phase::Aviso if gen_range(0, 2) == 0 => {
                            let x = if dirw > 0.0 { cam.x } else { cam.x + VW };
                            fx.push((vec2(x, cam.y + gen_range(10.0, VH - 10.0)), 1, hex(0xd8e0f0), dirw * 120.0));
                        }
                        Phase::Activo => {
                            self.player.vel.x += dirw * 520.0 * dt;
                            for e in self.enemies.iter_mut().filter(|e| !e.dead && e.kind != EK::Boss) {
                                e.vel.x += dirw * 200.0 * dt;
                            }
                            if entered {
                                // navajas de obsidiana que viajan con el viento
                                let x = if dirw > 0.0 { cam.x - 6.0 } else { cam.x + VW + 6.0 };
                                for k in 0..3 {
                                    let y = (pc.y - 40.0 + k as f32 * 40.0 + gen_range(-8.0, 8.0)).clamp(cam.y + 8.0, cam.y + VH - 8.0);
                                    spawn.push(Proj::new(PK::Shard, vec2(x, y), vec2(dirw * 170.0, 0.0), 3.0, 1, 4.0, false, false, false));
                                }
                            }
                            if gen_range(0, 2) == 0 {
                                fx.push((vec2(cam.x + gen_range(0.0, VW), cam.y + gen_range(0.0, VH)), 1, hex(0xd8e0f0), dirw * 260.0));
                            }
                        }
                        _ => {}
                    }
                }
                HazardKind::Flechas => {
                    if entered && ph == Phase::Aviso {
                        // el blanco es donde estás: muévete
                        let x = pc.x.clamp(d.x + 16.0, d.x + d.w - 16.0);
                        let mut y = pc.y;
                        let lvl = &self.level;
                        while y < lvl.height_px() && lvl.tile_at(x, y) != SOLID {
                            y += 2.0;
                        }
                        h.aim = vec2(x, y);
                    }
                    if entered && ph == Phase::Activo {
                        for k in 0..5 {
                            let x = h.aim.x - 16.0 + k as f32 * 8.0 + gen_range(-2.0, 2.0);
                            spawn.push(Proj::new(PK::Arrow, vec2(x, cam.y - 8.0 - k as f32 * 6.0), vec2(0.0, 300.0), 3.0, 1, 3.0, false, false, false));
                        }
                    }
                }
                HazardKind::Meteoros => {
                    if entered && ph == Phase::Aviso {
                        // cae cerca de ti, no siempre encima
                        let x = (pc.x + gen_range(-70.0, 70.0)).clamp(d.x + 16.0, d.x + d.w - 16.0);
                        let mut y = pc.y - 40.0;
                        let lvl = &self.level;
                        while y < lvl.height_px() && lvl.tile_at(x, y) != SOLID {
                            y += 2.0;
                        }
                        h.aim = vec2(x, y);
                    }
                    if entered && ph == Phase::Activo {
                        let from = vec2(h.aim.x - 60.0, cam.y - 12.0);
                        let v = (h.aim - from).normalize_or_zero() * 300.0;
                        spawn.push(Proj::new(PK::Fire, from, v, 6.0, 1, 3.0, false, false, true));
                    }
                }
                HazardKind::Cerros => {
                    if ph == Phase::Aviso && gen_range(0, 3) == 0 {
                        for x in [d.x + 2.0, d.x + d.w - 2.0] {
                            fx.push((vec2(x, d.y + gen_range(0.0, d.h)), 1, hex(0xc08a4a), 0.0));
                        }
                    }
                }
                HazardKind::Navajas | HazardKind::Humo => {
                    if ph == Phase::Aviso && gen_range(0, 4) == 0 {
                        let c = if d.kind == HazardKind::Humo { hex(0xff7a30) } else { hex(0xb89aff) };
                        let y = if d.kind == HazardKind::Humo { d.y + d.h - 2.0 } else { d.y + TS - 2.0 };
                        fx.push((vec2(gen_range(d.x, d.x + d.w), y), 1, c, 0.0));
                    }
                    if d.kind == HazardKind::Humo && ph == Phase::Activo {
                        fx.push((vec2(d.x + d.w / 2.0 + gen_range(-4.0, 4.0), d.y + d.h), 2, hex(0x6a6060), -1.0));
                    }
                }
                HazardKind::Bandera => {}
            }
            if self.player.invuln <= 0.0 && h.harm_rects().iter().any(|r| r.overlaps(&pr)) {
                hurt.push(h.def.x + h.def.w / 2.0);
            }
        }
        // los peligros también dañan a los enemigos (puedes atraerlos), una vez por activación
        for h in self.hazards.iter_mut() {
            let rects = h.harm_rects();
            if rects.is_empty() {
                continue;
            }
            for (i, e) in self.enemies.iter_mut().enumerate() {
                if e.dead || e.kind == EK::Boss || e.spawn_t > 0.0 || h.hit.contains(&i) {
                    continue;
                }
                if rects.iter().any(|r| r.overlaps(&e.rect())) {
                    h.hit.push(i);
                    // el golpe final lo da el jugador: que cuente para combo y recompensas
                    e.hp = (e.hp - 1).max(1);
                    e.flash = 0.1;
                }
            }
        }
        if let Some(x) = hurt.first() {
            self.pending_hurt.push((1, *x));
            self.shake = self.shake.max(3.0);
        }
        if !spawn.is_empty() {
            self.audio.play(Sfx::Shoot);
        }
        self.projs.extend(spawn);
        for (p, size, c, vx) in fx {
            let vy = if vx == -1.0 { -40.0 } else { -6.0 };
            let vx = if vx == -1.0 { gen_range(-6.0, 6.0) } else { vx };
            self.parts.push(Part { pos: p, vel: vec2(vx, vy), life: 0.6, max: 0.6, color: c, size: size as f32, grav: 0.0 });
        }
    }

    /// Dibuja los peligros (detrás de los personajes).
    pub(crate) fn draw_hazards(&self) {
        for h in &self.hazards {
            let d = h.def;
            let ph = if self.run.cleared { Phase::Calma } else { h.phase() };
            let blink = ((self.time * 12.0) as i32) % 2 == 0;
            match d.kind {
                HazardKind::Cerros => {
                    let e = crush_extent(h.t) * d.w;
                    if self.run.cleared {
                        continue;
                    }
                    if ph == Phase::Aviso {
                        // grietas que tiemblan en las paredes
                        for (x, s) in [(d.x, 1.0), (d.x + d.w, -1.0)] {
                            for k in 0..3 {
                                px_rect(x + s * (2.0 + k as f32 * 3.0) - 0.5, d.y + 4.0 + k as f32 * 12.0, 1.0, 8.0, with_alpha(hex(0xe0a050), if blink { 0.9 } else { 0.4 }));
                            }
                        }
                    }
                    if e > 0.0 {
                        for (x, w) in [(d.x, e), (d.x + d.w - e, e)] {
                            draw_rectangle(x, d.y, w, d.h, hex(0x5a321c));
                            px_rect(x, d.y, w, 1.0, hex(0xc08a4a));
                            for k in 0..(w / 8.0) as i32 {
                                px_rect(x + k as f32 * 8.0 + 2.0, d.y + 6.0 + (k % 3) as f32 * 9.0, 3.0, 2.0, hex(0x3a1e10));
                            }
                        }
                    }
                }
                HazardKind::Navajas => {
                    let base = d.y + TS;
                    px_rect(d.x, base - 1.0, d.w, 1.0, with_alpha(hex(0x8a80c0), 0.8));
                    let up = match ph {
                        Phase::Activo => 10.0,
                        Phase::Aviso => 2.0,
                        Phase::Calma => 0.0,
                    };
                    if ph == Phase::Aviso && blink {
                        px_rect(d.x, base - 2.0, d.w, 1.0, hex(0xb89aff));
                    }
                    if up > 0.0 {
                        let n = (d.w / 5.0) as i32;
                        for k in 0..n {
                            let x = d.x + 2.0 + k as f32 * 5.0;
                            let hh = up * (0.7 + 0.3 * ((k * 7) % 3) as f32 / 2.0);
                            draw_triangle(vec2(x - 2.0, base), vec2(x + 0.5, base - hh), vec2(x + 2.5, base), hex(0x241e36));
                            draw_line(x + 0.5, base - hh, x - 1.0, base, 0.5, hex(0xb8b0e0));
                        }
                    }
                }
                HazardKind::Bandera => {
                    let pole = vec2(d.x + d.w / 2.0, d.y + d.h);
                    if h.hp > 0 {
                        if !self.run.cleared {
                            draw_circle_lines(pole.x, pole.y - d.h / 2.0, BANNER_RADIUS, 0.5, with_alpha(hex(0xf2c14e), 0.18 + (self.time * 3.0).sin() * 0.06));
                        }
                        px_rect(pole.x - 0.5, d.y, 1.5, d.h, hex(0x4a2410));
                        let wave = (self.time * 4.0).sin();
                        draw_rectangle(pole.x + 1.0, d.y + 1.0, 9.0 + wave, 12.0, hex(0xf2c14e));
                        for k in 0..3 {
                            px_rect(pole.x + 2.0, d.y + 3.0 + k as f32 * 3.5, 7.0 + wave, 1.0, hex(0xa83a2a));
                        }
                        draw_triangle(vec2(pole.x + 1.0, d.y + 13.0), vec2(pole.x + 10.0 + wave, d.y + 13.0), vec2(pole.x + 5.5, d.y + 17.0), hex(0xf2c14e));
                        // vida del estandarte
                        for k in 0..BANNER_HP {
                            px_rect(pole.x - 5.0 + k as f32 * 2.0, d.y - 3.0, 1.5, 1.0, if k < h.hp { hex(0xf2c14e) } else { hex(0x3a2a1a) });
                        }
                    } else {
                        px_rect(pole.x - 0.5, pole.y - 6.0, 1.5, 6.0, hex(0x4a2410));
                    }
                }
                HazardKind::Meteoros => {
                    if ph == Phase::Aviso && h.aim != Vec2::ZERO {
                        let a = if blink { 0.9 } else { 0.45 };
                        draw_circle_lines(h.aim.x, h.aim.y - 2.0, 10.0 - h.t.rem_euclid(1.0) * 4.0, 0.5, with_alpha(hex(0xff7a30), a));
                        px_rect(h.aim.x - 10.0, h.aim.y - 1.0, 20.0, 1.0, with_alpha(hex(0xff7a30), a));
                    }
                }
                HazardKind::Flechas => {
                    if ph == Phase::Aviso && h.aim != Vec2::ZERO {
                        let a = if blink { 0.8 } else { 0.4 };
                        px_rect(h.aim.x - 18.0, h.aim.y - 1.0, 36.0, 1.0, with_alpha(hex(0xff4040), a));
                        for k in 0..5 {
                            let x = h.aim.x - 16.0 + k as f32 * 8.0;
                            px_rect(x, h.aim.y - 4.0, 0.5, 3.0, with_alpha(hex(0xff4040), a));
                        }
                    }
                }
                HazardKind::Humo => {
                    let vent = vec2(d.x + d.w / 2.0, d.y + d.h);
                    px_rect(vent.x - 5.0, vent.y - 2.0, 10.0, 2.0, hex(0x2a2422));
                    match ph {
                        Phase::Aviso => px_rect(vent.x - 3.0, vent.y - 2.0, 6.0, 1.0, if blink { hex(0xff7a30) } else { hex(0x8a3a10) }),
                        Phase::Activo => {
                            for k in 0..6 {
                                let y = vent.y - k as f32 * 8.0 - (self.time * 30.0) % 8.0;
                                let r = 4.0 + k as f32 * 0.8;
                                draw_circle(vent.x + ((self.time * 5.0 + k as f32).sin() * 2.0), y, r, with_alpha(hex(0x5a5050), 0.75));
                                draw_circle(vent.x, y, r * 0.45, with_alpha(hex(0xff7a30), 0.5));
                            }
                        }
                        Phase::Calma => {}
                    }
                }
                HazardKind::Corriente(_) | HazardKind::Viento => {}
            }
        }
    }

    /// Aguas oscuras: la luz solo alcanza alrededor de Quetzalcóatl (coordenadas de pantalla).
    pub(crate) fn draw_darkness(&self) {
        if !draws_darkness(self.run.depth) || self.scene != crate::flow::Scene::Partida {
            return;
        }
        let c = self.player.center() - self.cam;
        let (w, h) = (VW * 2.0, VH * 2.0);
        draw_texture_ex(&self.scenery.darkness, c.x - w / 2.0, c.y - h / 2.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    }

    /// Teyollocualoyan: el enemigo más cercano se come tu corazón y se cura.
    pub(crate) fn steal_heart(&mut self, from: Vec2, dmg: i32) {
        if !heart_steal(self.run.depth) {
            return;
        }
        let best = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.dead && e.kind != EK::Boss && (e.center() - from).length() < 140.0)
            .min_by(|a, b| (a.1.center() - from).length().partial_cmp(&(b.1.center() - from).length()).unwrap())
            .map(|(i, _)| i);
        if let Some(i) = best {
            let e = &mut self.enemies[i];
            e.hp = (e.hp + dmg * 2).min(e.max_hp);
            let c = e.center();
            self.ftext(c - vec2(0.0, 14.0), "¡Devora tu corazón!", hex(0xff5a6a));
            for k in 0..8 {
                let p = from.lerp(c, k as f32 / 7.0);
                self.parts.push(Part { pos: p, vel: vec2(0.0, -10.0), life: 0.5, max: 0.5, color: hex(0xff3040), size: 2.0, grav: 0.0 });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cyclic_hazard_warns_before_hurting() {
        for k in [HazardKind::Cerros, HazardKind::Navajas, HazardKind::Viento, HazardKind::Flechas, HazardKind::Humo, HazardKind::Meteoros] {
            let (p, w, a) = timing(k);
            assert!(w >= 0.8, "{k:?}: aviso de al menos 0.8 s");
            assert!(p > w + a + 0.5, "{k:?}: hay calma entre ciclos");
            // recorriendo el ciclo, antes de cada fase activa hay aviso
            let mut prev = cycle(0.0, p, w, a);
            for i in 1..2000 {
                let ph = cycle(i as f32 * p / 1000.0, p, w, a);
                if ph == Phase::Activo && prev != Phase::Activo {
                    assert_eq!(prev, Phase::Aviso, "{k:?}: se activó sin aviso");
                }
                prev = ph;
            }
        }
    }

    #[test]
    fn crushing_hills_always_leave_a_gap() {
        // la sala más angosta (descenso) tiene 18 tiles útiles: queda hueco de al menos 3 tiles
        let inner = 18.0;
        for i in 0..1000 {
            let e = crush_extent(i as f32 * 0.01);
            assert!(e <= CRUSH_MAX);
            assert!(inner * (1.0 - 2.0 * e) >= 3.0);
        }
        assert!((0..1000).any(|i| crush_extent(i as f32 * 0.01) > 0.3), "sí llegan a cerrarse");
    }

    #[test]
    fn wind_alternates_direction() {
        let (p, _, _) = timing(HazardKind::Viento);
        assert_eq!(wind_dir(0.5), -wind_dir(p + 0.5));
    }

    #[test]
    fn banners_halve_damage() {
        assert_eq!(banner_damage(4, true), 2);
        assert_eq!(banner_damage(3, true), 2, "redondea a favor del jugador");
        assert_eq!(banner_damage(1, true), 1);
        assert_eq!(banner_damage(4, false), 4);
    }

    #[test]
    fn global_effects_belong_to_their_levels() {
        assert!(heart_steal(7) && !heart_steal(6));
        assert!(draws_darkness(8) && !draws_darkness(1));
    }
}
