//! Jefes de los niveles 3, 6 y 9 (ticket 010, HU-9 de `docs/definiciones/roguelite-mictlan.md`):
//! - **Tezcatlipoca** (nivel 3 y el nivel lineal viejo): salto con onda, abanico de obsidiana, invocación y
//!   embestida. Con la mitad de vida se vuelve **Itztlacoliuhqui**, señor de la obsidiana helada: más rápido
//!   y con pilares de hielo que brotan del suelo.
//! - **Itzpapálotl** (nivel 6, decisión P10): la mariposa de obsidiana vuela, se lanza en picada (y queda
//!   expuesta al aterrizar), dispara navajas y en su segunda fase hace llover cuchillas e invoca tzitzimime.
//! - **Mictlantecuhtli** (nivel 9): manos de esqueleto que brotan del suelo, cráneos y esqueletos. Al 60 % salta
//!   **la trampa del mito**: la codorniz grita, Quetzalcóatl cae y los huesos de la humanidad se esparcen; el señor
//!   del Mictlán es inmune hasta que los recuperas todos, y luego pelea enfurecido.
//!
//! Todo ataque tiene una pausa de aviso (`windup`) de al menos 0.5 s con "!" sobre el jefe, y los ataques de
//! área marcan el suelo antes de golpear (`Mark`).

use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::art::{hex, px_rect, with_alpha};
use crate::audio::Sfx;
use crate::game::*;
use crate::level::TS;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BossKind {
    Tezcatlipoca,
    Itzpapalotl,
    Mictlantecuhtli,
}

impl BossKind {
    pub fn for_depth(depth: u8) -> BossKind {
        match depth {
            6 => BossKind::Itzpapalotl,
            9 => BossKind::Mictlantecuhtli,
            _ => BossKind::Tezcatlipoca,
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            BossKind::Tezcatlipoca => "Tezcatlipoca, el Espejo Humeante",
            BossKind::Itzpapalotl => "Itzpapálotl, la Mariposa de Obsidiana",
            BossKind::Mictlantecuhtli => "Mictlantecuhtli, Señor del Mictlán",
        }
    }
    pub fn short(self) -> &'static str {
        match self {
            BossKind::Tezcatlipoca => "Tezcatlipoca",
            BossKind::Itzpapalotl => "Itzpapálotl",
            BossKind::Mictlantecuhtli => "Mictlantecuhtli",
        }
    }
    pub fn defeated(self) -> String {
        let a = if self == BossKind::Itzpapalotl { "derrotada" } else { "derrotado" };
        format!("¡{} ha sido {a}!", self.short())
    }
    pub fn hp(self) -> i32 {
        match self {
            BossKind::Tezcatlipoca => 200,
            BossKind::Itzpapalotl => 230,
            BossKind::Mictlantecuhtli => 300,
        }
    }
}

/// Huesos sagrados que se esparcen en la trampa de Mictlantecuhtli.
pub const SACRED_BONES: u32 = 5;

/// Fase del jefe: 1 y 2 para Tezcatlipoca e Itzpapálotl (cambia a la mitad de la vida); Mictlantecuhtli
/// tiene 1 (> 60 %), 2 (la trampa: huesos esparcidos) y 3 (enfurecido, ya con los huesos).
pub fn phase(kind: BossKind, hp: i32, max: i32, trap_done: bool) -> u8 {
    match kind {
        BossKind::Mictlantecuhtli => {
            if hp * 5 > max * 3 {
                1
            } else if !trap_done {
                2
            } else {
                3
            }
        }
        _ => {
            if hp * 2 < max {
                2
            } else {
                1
            }
        }
    }
}

/// Segundos de aviso antes de cada ataque (estado de preparación → duración).
pub fn windup(kind: BossKind, state: u8) -> f32 {
    match (kind, state) {
        (BossKind::Tezcatlipoca, 1) => 0.5,
        (BossKind::Tezcatlipoca, 2) => 0.6,
        (BossKind::Tezcatlipoca, 3) => 0.5,
        (BossKind::Tezcatlipoca, 4) => 0.6,
        (BossKind::Tezcatlipoca, 5) => 0.6,
        (BossKind::Itzpapalotl, 1) => 0.75,
        (BossKind::Itzpapalotl, 2) => 0.6,
        (BossKind::Itzpapalotl, 3) => 0.5,
        (BossKind::Itzpapalotl, 4) => 0.6,
        (BossKind::Mictlantecuhtli, 1) => 0.8,
        (BossKind::Mictlantecuhtli, 2) => 0.6,
        (BossKind::Mictlantecuhtli, 3) => 0.7,
        _ => 0.5,
    }
}

/// ¿El jefe está preparando un ataque (se dibuja "!")?
pub fn winding(state: u8) -> bool {
    matches!(state, 1..=5)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarkKind {
    /// Pilar de obsidiana helada (Itztlacoliuhqui).
    Pilar,
    /// Mano de esqueleto que brota (Mictlantecuhtli).
    Mano,
    /// Cuchillas que caen del cielo (Itzpapálotl).
    Navajas,
}

/// Ataque de área: marca el suelo `warn` s y luego daña `active` s en una columna sobre el piso.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub kind: MarkKind,
    pub x: f32,
    pub floor: f32,
    pub w: f32,
    pub h: f32,
    pub t: f32,
    pub warn: f32,
    pub active: f32,
    pub hit: bool,
}

impl Mark {
    pub fn new(kind: MarkKind, x: f32, floor: f32) -> Mark {
        let (w, h) = match kind {
            MarkKind::Pilar => (18.0, 44.0),
            MarkKind::Mano => (20.0, 36.0),
            MarkKind::Navajas => (22.0, 60.0),
        };
        Mark { kind, x, floor, w, h, t: 0.0, warn: 0.85, active: 0.45, hit: false }
    }
    pub fn harmful(&self) -> bool {
        self.t >= self.warn && self.t < self.warn + self.active
    }
    pub fn done(&self) -> bool {
        self.t >= self.warn + self.active
    }
    pub fn rect(&self) -> Rect {
        Rect::new(self.x - self.w / 2.0, self.floor - self.h, self.w, self.h)
    }
}

/// Efectos que la IA pide al juego (para no pelear con el préstamo del jefe).
#[derive(Default)]
struct Fx {
    projs: Vec<Proj>,
    summon: Vec<(EK, Vec2)>,
    marks: Vec<Mark>,
    shake: f32,
    roar: bool,
    notice: Option<(String, u32)>,
    trap: bool,
}

impl Game {
    pub fn boss_kind(&self) -> BossKind {
        BossKind::for_depth(self.run.depth)
    }

    /// Mictlantecuhtli es inmune mientras los huesos sagrados estén esparcidos.
    pub fn boss_immune(&self) -> bool {
        self.boss_kind() == BossKind::Mictlantecuhtli && self.sacred_left > 0
    }

    /// ¿El cuerpo del jefe daña al tocarlo? Itzpapálotl aterrizada queda expuesta.
    pub fn boss_contact(&self, state: u8) -> bool {
        !(self.boss_kind() == BossKind::Itzpapalotl && state == 12)
    }

    /// Piso bajo una x de la arena (para marcas y huesos).
    fn floor_at(&self, x: f32, from_y: f32) -> f32 {
        let mut y = from_y.max(0.0);
        while y < self.level.height_px() && !self.level.solid_at(x, y) {
            y += 2.0;
        }
        (y / TS).floor() * TS
    }

    fn arena_span(&self) -> (f32, f32) {
        ((self.level.arena_x as f32 + 1.5) * TS, self.level.width_px() - 1.5 * TS)
    }

    pub(crate) fn update_boss(&mut self, dt: f32) {
        let Some(bi) = self.boss_idx else { return };
        if !self.boss_active || self.enemies[bi].dead {
            return;
        }
        let kind = self.boss_kind();
        let pc = self.player.center();
        let span = self.arena_span();
        let floor_y = self.floor_at(pc.x, pc.y);
        let ph = {
            let e = &self.enemies[bi];
            phase(kind, e.hp, e.max_hp, self.trap_done)
        };
        let mut fx = Fx::default();
        let summoned_alive = self.enemies.iter().filter(|e| e.summoned && !e.dead).count();
        let transform = kind == BossKind::Tezcatlipoca && ph == 2 && !self.boss_p2;
        if transform {
            self.boss_p2 = true;
        }
        {
            let e = &mut self.enemies[bi];
            e.t += dt;
            e.flash -= dt;
            e.timer -= dt;
            match kind {
                BossKind::Tezcatlipoca => tezcatlipoca(e, dt, pc, ph, transform, summoned_alive, floor_y, &mut fx),
                BossKind::Itzpapalotl => itzpapalotl(e, dt, pc, ph, summoned_alive, floor_y, span, &mut fx),
                BossKind::Mictlantecuhtli => mictlantecuhtli(e, dt, pc, ph, self.trap_started, summoned_alive, floor_y, &mut fx),
            }
            if kind != BossKind::Itzpapalotl {
                e.vel.y = (e.vel.y + GRAV * dt).min(400.0);
                let (hx, g) = move_body(&self.level, &mut e.pos, &mut e.vel, e.size, dt, false);
                e.on_ground = g;
                if hx && e.state == 41 {
                    fx.shake = 6.0;
                    e.state = 0;
                    e.timer = 0.8;
                    e.facing = -e.facing;
                }
            }
        }
        // marcas en el suelo: siempre sobre el piso real
        for mut m in fx.marks {
            m.x = m.x.clamp(span.0, span.1);
            m.floor = self.floor_at(m.x, m.floor - 3.0 * TS);
            self.boss_marks.push(m);
        }
        for (k, p) in fx.summon {
            let mut b = Enemy::new(k, p.x, p.y);
            b.awake = true;
            b.summoned = true;
            if k == EK::Bat {
                b.state = 4;
            }
            b.spawn_t = 0.5;
            self.enemies.push(b);
            self.burst(p - vec2(0.0, 12.0), 12, hex(0x8a3ab8), 40.0, 0.5, 0.0);
        }
        if fx.trap {
            self.bones_trap();
        }
        if fx.roar {
            self.audio.play(Sfx::Roar);
        }
        if let Some((t, c)) = fx.notice {
            self.notice(t, hex(c));
        }
        if !fx.projs.is_empty() {
            self.audio.play(Sfx::Shoot);
        }
        self.projs.extend(fx.projs);
        self.shake = self.shake.max(fx.shake);
        // humo del espejo / polvo de obsidiana / cenizas
        if gen_range(0, 3) == 0 {
            let e = &self.enemies[bi];
            let c = e.center();
            let (col, p) = match kind {
                BossKind::Tezcatlipoca => (if self.boss_p2 { hex(0xbfe0ff) } else { hex(0x8a8aa8) }, vec2(c.x + gen_range(-6.0, 6.0), e.pos.y + e.size.y - 4.0)),
                BossKind::Itzpapalotl => (hex(0xc08aff), c + vec2(gen_range(-20.0, 20.0), gen_range(-10.0, 10.0))),
                BossKind::Mictlantecuhtli => (hex(0x6a5a50), vec2(c.x + gen_range(-10.0, 10.0), e.pos.y + 8.0)),
            };
            self.parts.push(Part { pos: p, vel: vec2(gen_range(-5.0, 5.0), -20.0), life: 1.0, max: 1.0, color: col, size: 2.0, grav: -8.0 });
        }
    }

    /// Avanza las marcas de área y daña a quien esté encima cuando se activan.
    pub(crate) fn update_boss_marks(&mut self, dt: f32) {
        if self.boss_marks.is_empty() {
            return;
        }
        let pr = self.player.rect();
        let mut hurt = None;
        for m in self.boss_marks.iter_mut() {
            let was = m.harmful();
            m.t += dt;
            if m.harmful() && !was {
                self.shake = self.shake.max(3.0);
            }
            if m.harmful() && !m.hit && m.rect().overlaps(&pr) {
                m.hit = true;
                hurt = Some((1, m.x));
            }
        }
        if let Some(h) = hurt {
            if self.player.invuln <= 0.0 && self.player.dash_t <= 0.0 {
                self.pending_hurt.push(h);
            }
        }
        self.boss_marks.retain(|m| !m.done());
    }

    /// La trampa del mito: la codorniz grita, Quetzalcóatl cae y los huesos se esparcen por la arena.
    fn bones_trap(&mut self) {
        self.trap_started = true;
        self.sacred_left = SACRED_BONES;
        let pc = self.player.center();
        self.player.vel = vec2(0.0, -260.0);
        self.player.invuln = self.player.invuln.max(1.0);
        self.shake = 9.0;
        self.slowmo = 0.8;
        self.audio.play(Sfx::Roar);
        self.notice("¡Una codorniz grita! Se te caen los huesos de la humanidad", hex(0xff8a8a));
        self.notice("Mictlantecuhtli es inmune hasta que los recuperes", hex(0xe8e2cc));
        let (l, r) = self.arena_span();
        for k in 0..SACRED_BONES {
            // repartidos por toda la arena: hay que moverse entre sus ataques
            let x = l + (r - l) * (k as f32 + 0.5) / SACRED_BONES as f32 + gen_range(-10.0, 10.0);
            self.pickups.push(Pickup { kind: PickK::Sacred, pos: vec2(x, pc.y - 10.0), base_y: pc.y, vy: -200.0 - gen_range(0.0, 120.0), t: 0.0, taken: false });
        }
        self.burst(pc, 40, hex(0xe8e2cc), 120.0, 1.0, 60.0);
    }

    pub(crate) fn recover_sacred_bone(&mut self, pos: Vec2) {
        self.sacred_left = self.sacred_left.saturating_sub(1);
        let got = SACRED_BONES - self.sacred_left;
        self.ftext(pos - vec2(0.0, 10.0), format!("Hueso sagrado {got}/{SACRED_BONES}"), hex(0xfff2c0));
        self.burst(pos, 24, hex(0xfff2c0), 70.0, 0.8, 0.0);
        self.audio.play(Sfx::LevelUp);
        if self.sacred_left == 0 {
            self.trap_done = true;
            self.notice("¡Recuperaste los huesos! Mictlantecuhtli se enfurece", hex(0xffd23f));
            self.shake = 6.0;
        }
    }

    /// Dibuja marcas de área, la mira de la picada y el aura de inmunidad.
    pub(crate) fn draw_boss_marks(&self) {
        let blink = ((self.time * 14.0) as i32) % 2 == 0;
        for m in &self.boss_marks {
            let r = m.rect();
            if m.t < m.warn {
                let a = if blink { 0.85 } else { 0.4 };
                let c = match m.kind {
                    MarkKind::Pilar => hex(0x9ad8ff),
                    MarkKind::Mano => hex(0xff5a4a),
                    MarkKind::Navajas => hex(0xc08aff),
                };
                px_rect(r.x, m.floor - 1.0, r.w, 1.0, with_alpha(c, a));
                for k in 0..3 {
                    let x = r.x + 3.0 + k as f32 * (r.w - 6.0) / 2.0;
                    px_rect(x, m.floor - 4.0 - (m.t / m.warn) * 4.0, 1.0, 2.0, with_alpha(c, a));
                }
                if m.kind == MarkKind::Navajas {
                    // sombra que crece: algo cae
                    let s = m.t / m.warn;
                    draw_ellipse(m.x, m.floor - 1.0, r.w * 0.5 * s, 2.0, 0.0, with_alpha(BLACK, 0.4));
                }
            } else {
                let k = ((m.t - m.warn) / 0.12).min(1.0);
                match m.kind {
                    MarkKind::Pilar => {
                        let h = r.h * k;
                        draw_rectangle(r.x + 2.0, m.floor - h, r.w - 4.0, h, hex(0x6ab0e0));
                        px_rect(r.x + 4.0, m.floor - h, 2.0, h, hex(0xeaf6ff));
                        draw_triangle(vec2(r.x + 2.0, m.floor - h), vec2(m.x, m.floor - h - 8.0), vec2(r.x + r.w - 2.0, m.floor - h), hex(0xbfe0ff));
                    }
                    MarkKind::Mano => {
                        let h = r.h * k;
                        let b = hex(0xd8ccb0);
                        px_rect(m.x - 2.0, m.floor - h, 4.0, h, b);
                        for f in 0..4 {
                            let x = m.x - 7.0 + f as f32 * 4.5;
                            px_rect(x, m.floor - h - 6.0 + (f as f32 - 1.5).abs() * 2.0, 2.0, 8.0, b);
                        }
                    }
                    MarkKind::Navajas => {
                        for f in 0..4 {
                            let x = r.x + 3.0 + f as f32 * 5.0;
                            let y = m.floor - r.h * (1.0 - k) - 10.0;
                            draw_triangle(vec2(x - 2.0, y), vec2(x + 2.0, y), vec2(x, y + 10.0), hex(0x3e3260));
                            draw_line(x, y, x, y + 9.0, 0.5, hex(0xc08aff));
                        }
                    }
                }
            }
        }
        let Some(bi) = self.boss_idx else { return };
        let e = &self.enemies[bi];
        if e.dead || !self.boss_active {
            return;
        }
        // mira de la picada de Itzpapálotl
        if self.boss_kind() == BossKind::Itzpapalotl && e.state == 1 {
            let a = e.center();
            let d = (e.home - a).normalize_or_zero();
            let len = (e.home - a).length();
            let mut s = 6.0;
            while s < len {
                if ((s / 6.0) as i32 + (self.time * 20.0) as i32) % 2 == 0 {
                    let q = a + d * s;
                    px_rect(q.x, q.y, 1.5, 1.5, with_alpha(hex(0xff4040), 0.8));
                }
                s += 6.0;
            }
            draw_circle_lines(e.home.x, e.home.y, 6.0 + (self.time * 10.0).sin(), 0.5, hex(0xff4040));
        }
        if self.boss_immune() {
            let c = e.center();
            for k in 0..3 {
                let r = 26.0 + k as f32 * 4.0 + (self.time * 3.0 + k as f32).sin() * 2.0;
                draw_circle_lines(c.x, c.y, r, 0.5, with_alpha(hex(0xe8e2cc), 0.5 - k as f32 * 0.12));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn tezcatlipoca(e: &mut Enemy, dt: f32, pc: Vec2, ph: u8, transform: bool, summoned: usize, floor: f32, fx: &mut Fx) {
    let k = BossKind::Tezcatlipoca;
    let p2 = ph == 2;
    let idle = if p2 { 0.7 } else { 1.2 };
    let d = pc - e.center();
    if transform {
        // se vuelve Itztlacoliuhqui: obsidiana helada
        e.state = 90;
        e.timer = 1.2;
        fx.roar = true;
        fx.shake = 8.0;
        fx.notice = Some(("¡Itztlacoliuhqui, señor de la obsidiana helada!".into(), 0x9ad8ff));
        return;
    }
    match e.state {
        0 => {
            e.vel.x = approach(e.vel.x, 0.0, 600.0 * dt);
            e.facing = if d.x >= 0.0 { 1.0 } else { -1.0 };
            if e.timer <= 0.0 {
                let n = if p2 { 5 } else { 4 };
                let s = match gen_range(0, n) {
                    0 => 1,
                    1 => 2,
                    2 if summoned < 3 => 3,
                    2 | 3 => 4,
                    _ => 5,
                };
                e.state = s;
                e.timer = windup(k, s);
                e.volleys = 0;
            }
        }
        1 => {
            e.vel.x = 0.0;
            if e.timer <= 0.0 {
                e.vel.y = -400.0;
                e.vel.x = (d.x * 1.1).clamp(-200.0, 200.0);
                e.state = 11;
                e.on_ground = false;
            }
        }
        11 => {
            if e.on_ground && e.vel.y >= 0.0 {
                fx.shake = 5.0;
                let fy = e.pos.y + e.size.y - 6.0;
                let c = e.center();
                for dir in [-1.0, 1.0] {
                    fx.projs.push(Proj::new(PK::Wave, vec2(c.x + dir * 14.0, fy), vec2(dir * 150.0, 0.0), 6.0, 1, 1.8, false, false, false));
                }
                e.state = 0;
                e.timer = idle;
            }
        }
        2 => {
            e.vel.x = 0.0;
            if e.timer <= 0.0 {
                let c = e.center() - vec2(0.0, 10.0);
                let base = (pc - c).normalize_or_zero();
                let ang = base.y.atan2(base.x);
                for k in -2..=2 {
                    let a = ang + k as f32 * 0.17;
                    fx.projs.push(Proj::new(PK::Shard, c, vec2(a.cos(), a.sin()) * 140.0, 3.0, 1, 3.0, false, false, false));
                }
                e.volleys += 1;
                if p2 && e.volleys < 2 {
                    e.timer = 0.45;
                } else {
                    e.state = 0;
                    e.timer = idle;
                }
            }
        }
        3 => {
            if e.timer <= 0.0 {
                let c = e.center();
                for k in 0..(3usize.saturating_sub(summoned)).min(2) {
                    fx.summon.push((EK::Bat, vec2(c.x + if k == 0 { -24.0 } else { 24.0 }, c.y)));
                }
                fx.roar = true;
                e.state = 0;
                e.timer = idle;
            }
        }
        4 => {
            e.vel.x = 0.0;
            if e.timer <= 0.0 {
                e.state = 41;
                e.timer = 1.6;
            }
        }
        41 => {
            e.vel.x = e.facing * if p2 { 280.0 } else { 230.0 };
            if e.timer <= 0.0 {
                e.state = 0;
                e.timer = idle;
            }
        }
        5 => {
            // pilares de obsidiana helada bajo el jugador y a sus lados
            e.vel.x = 0.0;
            if e.timer <= 0.0 {
                for dx in [0.0, -52.0, 52.0] {
                    fx.marks.push(Mark::new(MarkKind::Pilar, pc.x + dx, floor));
                }
                fx.shake = 3.0;
                e.state = 0;
                e.timer = idle;
            }
        }
        90 => {
            e.vel.x = 0.0;
            if e.timer <= 0.0 {
                e.state = 5;
                e.timer = windup(k, 5);
            }
        }
        _ => e.state = 0,
    }
}

#[allow(clippy::too_many_arguments)]
fn itzpapalotl(e: &mut Enemy, dt: f32, pc: Vec2, ph: u8, summoned: usize, floor: f32, span: (f32, f32), fx: &mut Fx) {
    let k = BossKind::Itzpapalotl;
    let p2 = ph == 2;
    let idle = if p2 { 0.8 } else { 1.3 };
    let hover_y = 2.6 * TS;
    let d = pc - e.center();
    match e.state {
        0 => {
            // revolotea sobre el jugador
            let tx = (pc.x + (e.t * 1.3).sin() * 60.0 - e.size.x / 2.0).clamp(span.0, span.1 - e.size.x);
            let ty = hover_y + (e.t * 2.4).sin() * 6.0;
            e.vel = vec2((tx - e.pos.x) * 2.5, (ty - e.pos.y) * 3.0);
            e.facing = if d.x >= 0.0 { 1.0 } else { -1.0 };
            if e.timer <= 0.0 {
                let s = match gen_range(0, if p2 { 6 } else { 4 }) {
                    0 | 1 => 1,
                    2 | 3 => 2,
                    4 => 3,
                    _ if summoned < 2 => 4,
                    _ => 1,
                };
                e.state = s;
                e.timer = windup(k, s);
                if s == 1 {
                    e.home = pc;
                }
            }
        }
        1 => {
            // apunta (se dibuja la mira) y se queda quieta
            e.vel *= 0.85;
            if e.timer > 0.2 {
                e.home = pc;
            }
            if e.timer <= 0.0 {
                e.state = 11;
                e.timer = 1.2;
            }
        }
        11 => {
            let dir = (e.home - e.center()).normalize_or_zero();
            e.vel = dir * 360.0;
            e.facing = if dir.x >= 0.0 { 1.0 } else { -1.0 };
            let landed = e.pos.y + e.size.y >= floor - 1.0;
            if landed || e.timer <= 0.0 || (e.center() - e.home).length() < 8.0 {
                e.pos.y = e.pos.y.min(floor - e.size.y);
                e.state = 12;
                e.timer = 1.2;
                e.vel = Vec2::ZERO;
                fx.shake = 4.0;
                if p2 {
                    let c = vec2(e.center().x, e.pos.y + e.size.y - 6.0);
                    for s in [-1.0, 1.0] {
                        fx.projs.push(Proj::new(PK::Wave, c + vec2(s * 12.0, 0.0), vec2(s * 140.0, 0.0), 6.0, 1, 1.6, false, false, false));
                    }
                }
            }
        }
        12 => {
            // aterrizó: expuesta un momento
            e.vel = Vec2::ZERO;
            if e.timer <= 0.0 {
                e.state = 13;
            }
        }
        13 => {
            e.vel = vec2(0.0, -170.0);
            if e.pos.y <= hover_y {
                e.volleys += 1;
                if p2 && e.volleys % 2 == 1 {
                    e.state = 1;
                    e.timer = windup(k, 1);
                    e.home = pc;
                } else {
                    e.state = 0;
                    e.timer = idle;
                }
            }
        }
        2 => {
            e.vel *= 0.85;
            if e.timer <= 0.0 {
                let c = e.center();
                let base = (pc - c).normalize_or_zero();
                let ang = base.y.atan2(base.x);
                let n = if p2 { 2 } else { 1 };
                for i in -n..=n {
                    let a = ang + i as f32 * 0.22;
                    fx.projs.push(Proj::new(PK::Shard, c, vec2(a.cos(), a.sin()) * 150.0, 3.0, 1, 3.0, false, false, false));
                }
                e.state = 0;
                e.timer = idle;
            }
        }
        3 => {
            e.vel *= 0.85;
            if e.timer <= 0.0 {
                for dx in [0.0, -60.0, 60.0] {
                    fx.marks.push(Mark::new(MarkKind::Navajas, pc.x + dx, floor));
                }
                e.state = 0;
                e.timer = idle;
            }
        }
        4 => {
            e.vel *= 0.85;
            if e.timer <= 0.0 {
                let c = e.center();
                fx.summon.push((EK::Tzitzimitl, vec2(c.x + 30.0 * e.facing, c.y)));
                fx.roar = true;
                e.state = 0;
                e.timer = idle;
            }
        }
        _ => e.state = 0,
    }
    // vuelo libre dentro de la arena
    e.pos += e.vel * dt;
    e.pos.x = e.pos.x.clamp(span.0 - TS, span.1 - e.size.x + TS);
    e.pos.y = e.pos.y.clamp(TS, floor - e.size.y);
    e.on_ground = e.state == 12;
}

#[allow(clippy::too_many_arguments)]
fn mictlantecuhtli(e: &mut Enemy, dt: f32, pc: Vec2, ph: u8, trap_started: bool, summoned: usize, floor: f32, fx: &mut Fx) {
    let k = BossKind::Mictlantecuhtli;
    let enraged = ph == 3;
    let idle = match ph {
        1 => 1.3,
        2 => 1.0,
        _ => 0.7,
    };
    let d = pc - e.center();
    if ph >= 2 && !trap_started && e.state != 50 {
        e.state = 50;
        e.timer = 1.0;
        fx.trap = true;
        return;
    }
    match e.state {
        0 => {
            // camina lento hacia ti
            e.facing = if d.x >= 0.0 { 1.0 } else { -1.0 };
            let sp = if enraged { 55.0 } else { 35.0 };
            e.vel.x = approach(e.vel.x, if d.x.abs() > 30.0 { e.facing * sp } else { 0.0 }, 300.0 * dt);
            if e.timer <= 0.0 {
                let s = match gen_range(0, 3) {
                    0 => 1,
                    1 => 2,
                    _ if summoned < 3 => 3,
                    _ => 1,
                };
                e.state = s;
                e.timer = windup(k, s);
            }
        }
        1 => {
            e.vel.x = 0.0;
            if e.timer <= 0.0 {
                fx.marks.push(Mark::new(MarkKind::Mano, pc.x, floor));
                let n = if enraged { 4 } else { 2 };
                for i in 0..n {
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    fx.marks.push(Mark::new(MarkKind::Mano, pc.x + side * (50.0 + (i / 2) as f32 * 45.0 + gen_range(0.0, 15.0)), floor));
                }
                fx.shake = 4.0;
                e.state = 0;
                e.timer = idle;
            }
        }
        2 => {
            e.vel.x = 0.0;
            if e.timer <= 0.0 {
                let c = e.center() - vec2(0.0, 18.0);
                let base = (pc - c).normalize_or_zero();
                let ang = base.y.atan2(base.x);
                let n = if enraged { 2 } else { 1 };
                for i in -n..=n {
                    let a = ang + i as f32 * 0.3;
                    fx.projs.push(Proj::new(PK::Skull, c, vec2(a.cos(), a.sin()) * 95.0, 4.0, 1, 4.0, false, false, false));
                }
                e.state = 0;
                e.timer = idle;
            }
        }
        3 => {
            e.vel.x = 0.0;
            if e.timer <= 0.0 {
                let c = e.center();
                for s in [-1.0, 1.0] {
                    fx.summon.push((EK::Skeleton, vec2(c.x + s * 40.0, e.pos.y + e.size.y)));
                }
                fx.roar = true;
                e.state = 0;
                e.timer = idle;
            }
        }
        50 => {
            e.vel.x = 0.0;
            if e.timer <= 0.0 {
                e.state = 0;
                e.timer = 0.8;
            }
        }
        _ => e.state = 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bosses_by_level() {
        assert_eq!(BossKind::for_depth(3), BossKind::Tezcatlipoca);
        assert_eq!(BossKind::for_depth(6), BossKind::Itzpapalotl);
        assert_eq!(BossKind::for_depth(9), BossKind::Mictlantecuhtli);
        assert_eq!(BossKind::for_depth(0), BossKind::Tezcatlipoca, "el nivel lineal viejo");
    }

    #[test]
    fn every_boss_has_at_least_two_phases() {
        for k in [BossKind::Tezcatlipoca, BossKind::Itzpapalotl, BossKind::Mictlantecuhtli] {
            let max = k.hp();
            let phases: std::collections::BTreeSet<u8> = (1..=max).flat_map(|hp| [phase(k, hp, max, false), phase(k, hp, max, true)]).collect();
            assert!(phases.len() >= 2, "{k:?}: {phases:?}");
            assert_eq!(phase(k, max, max, false), 1, "empieza en la fase 1");
        }
    }

    #[test]
    fn mictlantecuhtli_trap_needs_the_bones() {
        let k = BossKind::Mictlantecuhtli;
        assert_eq!(phase(k, 290, 300, false), 1);
        assert_eq!(phase(k, 170, 300, false), 2, "al 60 % salta la trampa");
        assert_eq!(phase(k, 170, 300, true), 3, "con los huesos recuperados se enfurece");
    }

    #[test]
    fn every_attack_is_telegraphed() {
        for k in [BossKind::Tezcatlipoca, BossKind::Itzpapalotl, BossKind::Mictlantecuhtli] {
            for s in 1..=5 {
                assert!(winding(s));
                assert!(windup(k, s) >= 0.5, "{k:?} ataque {s}: aviso corto");
            }
        }
        let m = Mark::new(MarkKind::Mano, 0.0, 100.0);
        assert!(!m.harmful() && m.warn >= 0.8, "las marcas avisan antes de dañar");
        let mut m = m;
        m.t = m.warn + 0.01;
        assert!(m.harmful());
        m.t = m.warn + m.active;
        assert!(m.done());
    }
}
