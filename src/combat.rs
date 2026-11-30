//! Combate frenético: cadena de 3 golpes, lanzador, malabares aéreos, clavado, esquiva perfecta
//! con contraataque, contador de combo con rangos, modo Frenesí, IA con ataques telegrafiados
//! y emboscadas por oleadas.

use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::art::hex;
use crate::audio::Sfx;
use crate::game::*;
use crate::items::Set;
use crate::level::{PLAT, SOLID, TS};
use crate::boons::HitKind;
use crate::boons::Ability;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Knock {
    None,
    Light,
    Heavy,
    Launch,
    Juggle,
    Spike,
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub dmg: i32,
    pub dir: f32,
    pub burn: bool,
    pub knock: Knock,
    pub player: bool,
    pub breaker: bool,
    pub crit: bool,
}

impl Hit {
    pub fn new(dmg: i32, dir: f32, knock: Knock) -> Hit {
        Hit { dmg, dir, burn: false, knock, player: true, breaker: false, crit: false }
    }
}

pub const COMBO_TIME: f32 = 2.6;

/// (golpes necesarios, nombre, color)
pub const RANKS: [(u32, &str, u32); 5] =
    [(5, "¡Bien!", 0x9ad8ff), (12, "¡Brutal!", 0x3fd68a), (25, "¡Feroz!", 0xffb020), (40, "¡Divino!", 0xff5a8a), (60, "¡QUETZALCÓATL!", 0xffd23f)];

pub fn rank_of(combo: u32) -> Option<(&'static str, Color)> {
    RANKS.iter().rev().find(|r| combo >= r.0).map(|r| (r.1, hex(r.2)))
}

pub fn xp_mult(combo: u32) -> f32 {
    (1.0 + combo as f32 / 20.0).min(3.0)
}

fn frenzy_pressed() -> bool {
    is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::O) || auto::pressed(auto::FRENZY)
}

pub fn move_dur(m: Move) -> f32 {
    match m {
        Move::G1 | Move::G2 => 0.24,
        Move::G3 => 0.36,
        Move::Launch => 0.3,
        Move::Air => 0.24,
        Move::Slam => 0.15,
        Move::None => 0.0,
    }
}

fn front(e: &Enemy, w: f32, h: f32, yoff: f32) -> Rect {
    let x = if e.facing > 0.0 { e.pos.x + e.size.x - 2.0 } else { e.pos.x - w + 2.0 };
    Rect::new(x, e.pos.y + yoff, w, h)
}

fn is_flyer(k: EK) -> bool {
    matches!(k, EK::Bat | EK::Eagle | EK::Tzitzimitl)
}

impl Game {
    // ------------------------------------------------------------ jugador

    pub(crate) fn player_actions(&mut self, dt: f32, st: &Stats) {
        let frenzy = self.player.frenzy_t > 0.0;
        let tempo = if frenzy { 0.8 } else { 1.0 };
        {
            let p = &mut self.player;
            p.chain_t -= dt;
            p.counter_t -= dt;
            p.dash_age += dt;
            if p.on_ground {
                p.air_hits = 0;
                p.air_dash = true;
            }
            if attack_pressed() {
                p.atk_buf = 0.16;
            } else {
                p.atk_buf -= dt;
            }
            if p.attack_t <= 0.0 && p.mv != Move::Slam {
                p.mv = Move::None;
            }
        }
        let center = self.player.center();
        let facing = self.player.facing;
        let pos = self.player.pos;

        // impacto del clavado
        if self.player.mv == Move::Slam && self.player.on_ground {
            let p = &mut self.player;
            p.mv = Move::Air;
            p.attack_t = 0.12;
            p.attack_dur = 0.12;
            let feet = vec2(center.x, pos.y + PH);
            let os = self.build.on_slam();
            self.shake = self.shake.max(5.0);
            self.hitstop = 0.06;
            self.audio.play(Sfx::Explode);
            self.burst(feet, 26, hex(0xc8b08a), 90.0, 0.5, 120.0);
            self.burst(feet, 12, self.equip.weapon.color(), 70.0, 0.4, 0.0);
            let targets: Vec<(usize, f32)> = self
                .enemies
                .iter()
                .enumerate()
                .filter(|(_, e)| !e.dead && e.spawn_t <= 0.0 && (e.kind != EK::Boss || self.boss_active) && (e.center() - feet).length() < 38.0 * os.radius_mult)
                .map(|(i, e)| (i, (e.center().x - feet.x).signum()))
                .collect();
            for (i, dir) in targets {
                let hit = Hit { breaker: true, burn: st.melee_burn || os.burn, ..Hit::new(st.melee_dmg + 1 + os.extra_dmg, dir, Knock::Launch) };
                self.damage_enemy(i, hit, st);
            }
            for d in [-1.0, 1.0] {
                self.projs.push(Proj::new(PK::Wave, feet + vec2(d * 8.0, -6.0), vec2(d * 170.0, 0.0), 6.0, 2 + st.dmg, 0.45, true, true, false));
            }
        }

        // esquiva (base para todos; con Ráfaga corta a quien atraviesas)
        let dash_cost = self.codices.dash_cost();
        if dash_pressed()
            && self.player.dash_cd <= 0.0
            && self.player.dash_t <= 0.0
            && (self.player.on_ground || self.player.air_dash || self.codices.unlimited_air_dash())
            && self.player.energy >= dash_cost
        {
            self.player.energy -= dash_cost;
            let rafaga = self.power(Ability::Rafaga);
            let p = &mut self.player;
            if !p.on_ground {
                p.air_dash = false;
            }
            let ix = (key_right() as i32 - key_left() as i32) as f32;
            if ix != 0.0 {
                p.facing = ix;
            }
            p.dash_t = if rafaga { 0.2 } else { 0.14 };
            p.dash_cd = st.dash_cd;
            p.dash_age = 0.0;
            p.dash_id += 1;
            p.invuln = p.invuln.max(p.dash_t + 0.04);
            p.attack_t = 0.0;
            p.mv = Move::None;
            let f = p.facing;
            self.audio.play(Sfx::Dash);
            let od = self.build.on_dodge(false);
            if let Some(g) = od.gust {
                let dmg = g + st.dmg;
                self.projs.push(Proj::new(PK::Wind, center, vec2(f * 260.0, 0.0), 8.0, dmg, 0.5, true, true, false));
            }
            if let Some(dmg) = od.storm {
                let near: Vec<usize> = self
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| self.active_enemy(e) && (e.center() - center).length() < 60.0)
                    .map(|(i, _)| i)
                    .collect();
                for i in near {
                    self.lightning(i, dmg, 1.0, false, st);
                }
            }
        }

        // ataques
        let can = self.player.dash_t <= 0.0 && self.player.mv != Move::Slam && self.player.attack_t <= 0.07;
        if self.player.atk_buf > 0.0 && can {
            let p = &mut self.player;
            p.atk_buf = 0.0;
            let mv = if !p.on_ground {
                if key_down() {
                    Move::Slam
                } else if p.air_hits < 3 {
                    p.air_hits += 1;
                    Move::Air
                } else {
                    Move::None
                }
            } else if key_down() {
                Move::Launch
            } else {
                match if p.chain_t > 0.0 { p.chain } else { 0 } {
                    0 => Move::G1,
                    1 => Move::G2,
                    _ => Move::G3,
                }
            };
            if mv != Move::None {
                let dur = move_dur(mv) * tempo;
                p.mv = mv;
                p.attack_t = if mv == Move::Slam { 10.0 } else { dur };
                p.attack_dur = dur;
                p.swing += 1;
                p.crit_next = p.counter_t > 0.0;
                if p.crit_next {
                    p.counter_t = 0.0;
                }
                match mv {
                    Move::G1 => {
                        p.chain = 1;
                        p.chain_t = dur + 0.4;
                        p.vel.x = facing * 70.0;
                    }
                    Move::G2 => {
                        p.chain = 2;
                        p.chain_t = dur + 0.4;
                        p.vel.x = facing * 90.0;
                    }
                    Move::G3 => {
                        p.chain = 0;
                        p.chain_t = 0.0;
                        p.vel.x = facing * 150.0;
                    }
                    Move::Launch => p.chain = 0,
                    Move::Air => p.vel.y = p.vel.y.min(-30.0),
                    Move::Slam => p.vel = vec2(0.0, -60.0),
                    Move::None => {}
                }
                self.audio.play(if mv == Move::G3 || mv == Move::Slam { Sfx::Dash } else { Sfx::Swing });
                if (self.equip.weapon == Set::Viento || self.codices.wind_blades_any_weapon()) && mv != Move::Slam {
                    let big = mv == Move::G3;
                    let vy = if mv == Move::Launch { -230.0 } else { 0.0 };
                    let vx = if mv == Move::Launch { facing * 40.0 } else { facing * 240.0 };
                    self.projs.push(Proj::new(
                        PK::Wind,
                        vec2(center.x + facing * 10.0, pos.y + 10.0),
                        vec2(vx, vy),
                        if big { 9.0 } else { 5.0 },
                        if big { 4 } else { 2 } + st.dmg,
                        0.6,
                        true,
                        true,
                        false,
                    ));
                }
            }
        }

        // Serpiente de fuego
        if shoot_pressed() {
            if !self.power(Ability::SerpienteFuego) {
                if self.texts.iter().all(|t| t.text != "Requiere Serpiente de fuego") {
                    self.ftext(center - vec2(0.0, 16.0), "Requiere Serpiente de fuego", hex(0xaaaaaa));
                }
            } else if self.player.shoot_cd <= 0.0 && self.player.energy >= st.fire_cost {
                self.player.energy -= st.fire_cost;
                self.player.shoot_cd = 0.3;
                self.player.attack_t = 0.15;
                self.player.attack_dur = 0.15;
                self.player.mv = Move::G1;
                self.projs.push(Proj::new(PK::Fire, vec2(center.x + facing * 8.0, pos.y + 10.0), vec2(facing * 220.0, 0.0), 5.0, st.fire_dmg, 1.2, true, false, true));
                if self.build.double_serpent() {
                    let mut twin = Proj::new(PK::Fire, vec2(center.x + facing * 8.0, pos.y + 14.0), vec2(facing * 220.0, 0.0), 5.0, st.fire_dmg, 1.2, true, false, true);
                    twin.t = std::f32::consts::PI / 14.0;
                    self.projs.push(twin);
                }
                self.audio.play(Sfx::Shoot);
            }
        }
        // Torbellino
        if ult_pressed() && self.power(Ability::Torbellino) && self.player.tornado_t <= 0.0 && self.player.energy >= 50.0 {
            self.player.energy -= 50.0;
            self.player.tornado_t = 3.0;
            self.audio.play(Sfx::Dash);
        }
        // Fuego Nuevo
        if ult2_pressed() && self.power(Ability::NuevoFuego) && self.player.ult_cd <= 0.0 && self.player.energy >= 60.0 {
            self.player.energy -= 60.0;
            self.player.ult_cd = 1.0;
            for i in 0..16 {
                let x = center.x + facing * (12.0 + i as f32 * 13.0) + gen_range(-6.0, 6.0);
                let y = self.cam.y - 10.0 - gen_range(0.0, 90.0);
                self.projs.push(Proj::new(PK::Rain, vec2(x, y), vec2(facing * 20.0, 240.0), 4.0, 4 + st.dmg, 2.0, true, false, true));
            }
            self.shake = 3.0;
            self.audio.play(Sfx::Explode);
            self.notice("¡Fuego Nuevo!", hex(0xff8a1f));
        }
        if self.player.tornado_t > 0.0 {
            self.player.tornado_t -= dt;
        }

        // Frenesí
        if frenzy_pressed() && self.player.frenzy >= 100.0 && self.player.frenzy_t <= 0.0 {
            self.player.frenzy_t = self.build.frenzy_time();
            self.hitstop = 0.2;
            self.shake = 6.0;
            self.audio.play(Sfx::Roar);
            self.notice("¡FRENESÍ DE LA SERPIENTE EMPLUMADA!", hex(0xffd23f));
            self.burst(center, 50, hex(0xffd23f), 120.0, 0.9, -30.0);
            self.burst(center, 30, hex(0x3fd68a), 90.0, 0.8, -30.0);
        }
        if self.player.frenzy_t > 0.0 {
            let before = self.player.frenzy_t;
            self.player.frenzy_t -= dt;
            self.player.frenzy = (self.player.frenzy_t / self.build.frenzy_time() * 100.0).max(0.0);
            // Humo negro: el frenesí cura 1 vida cada 2 s
            if self.build.frenzy_heals() && (before / 2.0).floor() != (self.player.frenzy_t / 2.0).floor() {
                self.heal(1, st.max_hp);
            }
            if gen_range(0, 2) == 0 {
                let a = gen_range(0.0, std::f32::consts::TAU);
                let c = [hex(0xffd23f), hex(0x3fd68a), hex(0xd8343a)][gen_range(0, 3)];
                self.parts.push(Part { pos: center + vec2(a.cos() * 10.0, a.sin() * 12.0), vel: vec2(0.0, -30.0), life: 0.5, max: 0.5, color: c, size: 1.0, grav: 0.0 });
            }
        }
    }

    // ------------------------------------------------------------ enemigos

    pub(crate) fn update_enemies(&mut self, dt: f32) {
        let pc = self.player.center();
        let mut new_projs = Vec::new();
        let mut portals = Vec::new();
        // Sol de Jaguar: los enemigos atacan más seguido
        let aggr = if self.sun_mods().aggressive { 1.4 } else { 1.0 };
        let level = &self.level;
        for e in self.enemies.iter_mut() {
            if e.dead {
                e.dead_t += dt;
                continue;
            }
            if e.kind == EK::Boss {
                continue;
            }
            if e.spawn_t > 0.0 {
                e.spawn_t -= dt;
                portals.push(e.center());
                continue;
            }
            let d = pc - e.center();
            let (adx, ady) = (d.x.abs(), d.y.abs());
            if !e.awake {
                if adx < 300.0 && ady < 200.0 {
                    e.awake = true;
                } else {
                    continue;
                }
            }
            e.t += dt;
            e.flash -= dt;
            e.cd -= dt * aggr;
            e.stun -= dt;
            e.timer -= dt;
            e.wet -= dt;
            let face = if d.x >= 0.0 { 1.0 } else { -1.0 };

            // aturdido / en el aire por un golpe: sin IA, solo física
            if e.stun > 0.0 {
                e.atk_box = None;
                if is_flyer(e.kind) {
                    e.vel.y += 520.0 * dt;
                    e.vel.x *= 0.97;
                    let foot = e.pos + vec2(e.size.x / 2.0, e.size.y + e.vel.y.max(0.0) * dt);
                    if level.solid_at(foot.x, foot.y) && e.vel.y > 0.0 {
                        e.vel.y = 0.0;
                    }
                    e.pos += e.vel * dt;
                    if e.kind == EK::Tzitzimitl {
                        e.home = e.pos;
                    }
                } else {
                    e.vel.x *= 0.95;
                    e.vel.y = (e.vel.y + GRAV * dt).min(380.0);
                    let (_, g) = move_body(level, &mut e.pos, &mut e.vel, e.size, dt, true);
                    e.on_ground = g;
                }
                if e.pos.y > level.height_px() + 40.0 {
                    e.dead = true;
                }
                continue;
            }

            match e.kind {
                EK::Skeleton | EK::Shield => {
                    let shield = e.kind == EK::Shield;
                    let (walk, run, wind, lunge, rec, reach) =
                        if shield { (22.0, 40.0, 0.5, 140.0, 0.5, 24.0) } else { (24.0, 58.0, 0.42, 170.0, 0.35, 30.0) };
                    match e.state {
                        0 => {
                            let chase = adx < 140.0 && ady < 50.0;
                            if chase {
                                e.facing = face;
                            }
                            e.vel.x = e.facing * if chase { run } else { walk };
                            let fx = if e.facing > 0.0 { e.pos.x + e.size.x + 2.0 } else { e.pos.x - 2.0 };
                            let below = level.get((fx / TS).floor() as i32, ((e.pos.y + e.size.y + 2.0) / TS).floor() as i32);
                            if e.on_ground && below != SOLID && below != PLAT {
                                if !chase {
                                    e.facing = -e.facing;
                                }
                                e.vel.x = 0.0;
                            }
                            if chase && adx < reach && ady < 24.0 && e.cd <= 0.0 && e.on_ground {
                                e.state = 1;
                                e.timer = wind;
                                e.vel.x = 0.0;
                            }
                        }
                        1 => {
                            e.vel.x = 0.0;
                            e.facing = face;
                            if e.timer <= 0.0 {
                                e.state = 2;
                                e.timer = 0.16;
                                e.vel.x = e.facing * lunge;
                                e.atk_hit = false;
                            }
                        }
                        2 => {
                            e.atk_box = Some(if shield { front(e, 14.0, 16.0, 0.0) } else { front(e, 20.0, 10.0, 3.0) });
                            e.vel.x *= 0.9;
                            if e.timer <= 0.0 {
                                e.state = 3;
                                e.timer = rec;
                                e.atk_box = None;
                            }
                        }
                        _ => {
                            e.vel.x = approach(e.vel.x, 0.0, 400.0 * dt);
                            if e.timer <= 0.0 {
                                e.state = 0;
                                e.cd = 0.9 + gen_range(0.0, 0.6);
                            }
                        }
                    }
                    e.vel.y = (e.vel.y + GRAV * dt).min(330.0);
                    let (hx, g) = move_body(level, &mut e.pos, &mut e.vel, e.size, dt, true);
                    if hx && e.state == 0 && !(adx < 140.0 && ady < 50.0) {
                        e.facing = -e.facing;
                    }
                    e.on_ground = g;
                }
                EK::Jaguar => {
                    match e.state {
                        0 => {
                            e.facing = if adx < 220.0 && ady < 60.0 { face } else { e.facing };
                            let chase = adx < 220.0 && ady < 60.0;
                            e.vel.x = approach(e.vel.x, e.facing * if chase { 98.0 } else { 30.0 }, 600.0 * dt);
                            let fx = if e.facing > 0.0 { e.pos.x + e.size.x + 2.0 } else { e.pos.x - 2.0 };
                            let below = level.get((fx / TS).floor() as i32, ((e.pos.y + e.size.y + 2.0) / TS).floor() as i32);
                            if e.on_ground && below != SOLID && below != PLAT && !chase {
                                e.facing = -e.facing;
                            }
                            if chase && adx < 105.0 && e.cd <= 0.0 && e.on_ground {
                                e.state = 1;
                                e.timer = 0.32;
                                e.vel.x = 0.0;
                            }
                        }
                        1 => {
                            e.vel.x = 0.0;
                            e.facing = face;
                            if e.timer <= 0.0 {
                                e.state = 2;
                                e.timer = 0.12;
                                e.vel = vec2(e.facing * (adx * 2.1 + 50.0).min(240.0), -235.0);
                                e.on_ground = false;
                                e.atk_hit = false;
                            }
                        }
                        2 => {
                            let r = e.rect();
                            e.atk_box = Some(Rect::new(r.x - 3.0, r.y, r.w + 6.0, r.h));
                            if e.on_ground && e.timer <= 0.0 {
                                e.state = 3;
                                e.timer = 0.45;
                                e.atk_box = None;
                                e.vel.x = 0.0;
                            }
                        }
                        _ => {
                            e.vel.x = approach(e.vel.x, 0.0, 500.0 * dt);
                            if e.timer <= 0.0 {
                                e.state = 0;
                                e.cd = 1.0 + gen_range(0.0, 0.5);
                            }
                        }
                    }
                    e.vel.y = (e.vel.y + GRAV * dt).min(380.0);
                    let (_, g) = move_body(level, &mut e.pos, &mut e.vel, e.size, dt, true);
                    e.on_ground = g;
                }
                EK::Archer => {
                    match e.state {
                        0 => {
                            e.facing = face;
                            let mut vx = 0.0;
                            if adx < 70.0 {
                                vx = -face * 48.0;
                            } else if adx > 160.0 && adx < 260.0 {
                                vx = face * 35.0;
                            }
                            let fx = if vx > 0.0 { e.pos.x + e.size.x + 2.0 } else { e.pos.x - 2.0 };
                            let below = level.get((fx / TS).floor() as i32, ((e.pos.y + e.size.y + 2.0) / TS).floor() as i32);
                            if below != SOLID && below != PLAT {
                                vx = 0.0;
                            }
                            e.vel.x = vx;
                            if adx < 200.0 && ady < 90.0 && e.cd <= 0.0 {
                                e.state = 1;
                                e.timer = 0.75;
                                e.vel.x = 0.0;
                            }
                        }
                        1 => {
                            e.vel.x = 0.0;
                            e.facing = face;
                            if e.timer <= 0.0 {
                                let c = e.center() - vec2(0.0, 3.0);
                                let dist = (pc - c).length();
                                let mut v = (pc - c).normalize_or_zero() * 230.0;
                                v.y -= 80.0 * dist / 230.0;
                                new_projs.push(Proj::new(PK::Arrow, c, v, 2.5, 1, 2.5, false, false, false));
                                e.state = 3;
                                e.timer = 0.3;
                            }
                        }
                        _ => {
                            if e.timer <= 0.0 {
                                e.state = 0;
                                e.cd = 1.6 + gen_range(0.0, 0.5);
                            }
                        }
                    }
                    e.vel.y = (e.vel.y + GRAV * dt).min(330.0);
                    let (_, g) = move_body(level, &mut e.pos, &mut e.vel, e.size, dt, true);
                    e.on_ground = g;
                }
                EK::Bat => match e.state {
                    0 => {
                        e.pos.y = e.home.y + (e.t * 2.0).sin() * 2.0;
                        if d.length() < 130.0 {
                            e.state = 4;
                        }
                    }
                    1 => {
                        e.vel *= 0.85;
                        e.pos += e.vel * dt + vec2((e.t * 60.0).sin() * 0.4, 0.0);
                        if e.timer <= 0.0 {
                            e.state = 2;
                            e.timer = 0.45;
                            e.vel = d.normalize_or_zero() * 205.0;
                        }
                    }
                    2 => {
                        e.pos += e.vel * dt;
                        if e.timer <= 0.0 {
                            e.state = 3;
                            e.timer = 0.4;
                        }
                    }
                    3 => {
                        e.vel *= 0.92;
                        e.pos += e.vel * dt;
                        if e.timer <= 0.0 {
                            e.state = 4;
                            e.cd = 1.2 + gen_range(0.0, 0.6);
                        }
                    }
                    _ => {
                        let target = pc + vec2((e.t * 1.7).sin() * 34.0, -34.0);
                        let want = (target - e.center()).clamp_length_max(80.0);
                        e.vel = e.vel.lerp(want, (3.0 * dt).min(1.0));
                        e.pos += e.vel * dt;
                        e.facing = face;
                        if e.cd <= 0.0 && d.length() < 115.0 {
                            e.state = 1;
                            e.timer = 0.35;
                        }
                    }
                },
                EK::Eagle => match e.state {
                    1 => {
                        e.vel *= 0.85;
                        e.pos += e.vel * dt;
                        e.facing = face;
                        if e.timer <= 0.0 {
                            e.state = 2;
                            e.timer = 0.6;
                            e.vel = d.normalize_or_zero() * 240.0;
                            e.atk_hit = false;
                        }
                    }
                    2 => {
                        e.atk_box = Some(e.rect());
                        e.pos += e.vel * dt;
                        let foot = e.pos + vec2(e.size.x / 2.0, e.size.y);
                        if e.timer <= 0.0 || level.solid_at(foot.x, foot.y) {
                            e.state = 3;
                            e.timer = 0.5;
                            e.atk_box = None;
                            e.vel = vec2(e.vel.x * 0.3, -140.0);
                        }
                    }
                    3 => {
                        e.vel *= 0.97;
                        e.pos += e.vel * dt;
                        if e.timer <= 0.0 {
                            e.state = 0;
                            e.cd = 1.5 + gen_range(0.0, 0.6);
                        }
                    }
                    _ => {
                        let side = if ((e.t * 0.35) as i32) % 2 == 0 { 1.0 } else { -1.0 };
                        let target = pc + vec2(side * 60.0, -62.0);
                        let want = (target - e.center()).clamp_length_max(95.0);
                        e.vel = e.vel.lerp(want, (2.5 * dt).min(1.0));
                        e.pos += e.vel * dt;
                        e.facing = face;
                        if e.cd <= 0.0 && d.length() < 210.0 {
                            e.state = 1;
                            e.timer = 0.45;
                        }
                    }
                },
                EK::Tzitzimitl => {
                    // flota a una altura que se alcanza con un salto simple
                    let ty = (pc.y - 38.0).max(e.home.y - 16.0);
                    let target = vec2(e.home.x + (e.t * 0.7).sin() * 14.0 - e.size.x / 2.0, ty + (e.t * 1.6).sin() * 6.0 - e.size.y / 2.0);
                    e.pos = e.pos.lerp(target, (1.6 * dt).min(1.0));
                    e.facing = face;
                    match e.state {
                        1 => {
                            if e.timer <= 0.0 {
                                let c = e.center();
                                let base = d.normalize_or_zero();
                                let ang = base.y.atan2(base.x);
                                for k in -1..=1 {
                                    let a = ang + k as f32 * 0.28;
                                    new_projs.push(Proj::new(PK::Skull, c, vec2(a.cos(), a.sin()) * 95.0, 4.0, 1, 3.0, false, false, false));
                                }
                                e.state = 0;
                                e.cd = 2.0 + gen_range(0.0, 0.5);
                            }
                        }
                        _ => {
                            if d.length() < 190.0 && e.cd <= 0.0 {
                                e.state = 1;
                                e.timer = 0.55;
                            }
                        }
                    }
                }
                EK::Boss => {}
            }
            if e.pos.y > level.height_px() + 40.0 {
                e.dead = true;
            }
        }
        for c in portals {
            if gen_range(0, 2) == 0 {
                let a = gen_range(0.0, std::f32::consts::TAU);
                self.parts.push(Part { pos: c + vec2(a.cos() * 12.0, a.sin() * 12.0), vel: vec2(-a.cos() * 30.0, -a.sin() * 30.0), life: 0.4, max: 0.4, color: hex(0xb05ae0), size: 1.0, grav: 0.0 });
            }
        }
        if !new_projs.is_empty() {
            self.audio.play(Sfx::Shoot);
        }
        self.projs.extend(new_projs);
    }

    // ------------------------------------------------------------ proyectiles

    pub(crate) fn update_projs(&mut self, dt: f32) {
        let prect = self.player.rect();
        let dashing = self.player.dash_t > 0.0;
        let pinv = self.player.invuln > 0.0;
        let mut hits: Vec<(usize, Hit)> = Vec::new();
        let mut hurts = Vec::new();
        let mut trail = Vec::new();
        let mut dodged = false;
        let st = self.stats();
        for pr in self.projs.iter_mut() {
            pr.t += dt;
            pr.life -= dt;
            if pr.kind == PK::Fire {
                pr.pos.y += (pr.t * 14.0).cos() * 56.0 * dt;
            }
            if pr.kind == PK::Arrow {
                pr.vel.y += 160.0 * dt;
            }
            pr.pos += pr.vel * dt;
            let tc = match pr.kind {
                PK::Wind => hex(0xdff4ff),
                PK::Fire | PK::Rain => [hex(0xff6a10), hex(0xffd23f)][gen_range(0, 2)],
                PK::Skull => hex(0xb05ae0),
                PK::Shard | PK::Arrow => hex(0x5a5078),
                PK::Wave => hex(0x8a7a6a),
            };
            if gen_range(0, 2) == 0 {
                trail.push((pr.pos, tc));
            }
            if pr.life <= 0.0 {
                pr.dead = true;
                continue;
            }
            if self.level.solid_at(pr.pos.x, pr.pos.y) {
                pr.dead = true;
                trail.push((pr.pos, tc));
                continue;
            }
            if pr.friendly {
                for (i, e) in self.enemies.iter().enumerate() {
                    if e.dead || e.spawn_t > 0.0 || !e.awake && e.kind != EK::Boss || (e.kind == EK::Boss && !self.boss_active) || pr.hits.contains(&i) {
                        continue;
                    }
                    if circle_rect(pr.pos, pr.r, e.rect()) {
                        pr.hits.push(i);
                        let knock = match pr.kind {
                            PK::Wind | PK::Rain => Knock::Light,
                            PK::Wave => Knock::Juggle,
                            _ => Knock::None,
                        };
                        let dir = if pr.vel.x != 0.0 { pr.vel.x.signum() } else { (e.center().x - pr.pos.x).signum() };
                        hits.push((i, Hit { burn: pr.burn, ..Hit::new(pr.dmg, dir, knock) }));
                        if !pr.pierce {
                            pr.dead = true;
                            break;
                        }
                    }
                }
            } else if circle_rect(pr.pos, pr.r, prect) {
                if dashing {
                    dodged = true;
                } else if !pinv {
                    hurts.push((pr.dmg, pr.pos.x));
                    pr.dead = true;
                }
            }
        }
        self.projs.retain(|p| !p.dead);
        for (pos, c) in trail {
            self.parts.push(Part { pos, vel: vec2(gen_range(-8.0, 8.0), gen_range(-8.0, 8.0)), life: 0.3, max: 0.3, color: c, size: 1.0, grav: 0.0 });
        }
        self.dodge_event |= dodged;
        self.pending_hurt.extend(hurts);
        for (i, hit) in hits {
            self.damage_enemy(i, hit, &st);
        }
    }

    // ------------------------------------------------------------ choques

    fn active_enemy(&self, e: &Enemy) -> bool {
        !e.dead && e.spawn_t <= 0.0 && (e.awake || e.kind == EK::Boss) && (e.kind != EK::Boss || self.boss_active)
    }

    pub(crate) fn combat(&mut self, dt: f32, st: &Stats) {
        let p = &self.player;
        let prect = p.rect();
        let facing = p.facing;
        // golpe del jugador según el movimiento
        let prog = if p.attack_dur > 0.0 { 1.0 - p.attack_t / p.attack_dur } else { 1.0 };
        let active = match p.mv {
            Move::Slam => p.attack_t > 1.0,
            Move::None => false,
            _ => p.attack_t > 0.0 && (0.15..0.85).contains(&prog),
        };
        if active {
            let r = st.melee_range;
            let fx = |w: f32| if facing > 0.0 { p.pos.x + PW - 2.0 } else { p.pos.x - w + 2.0 };
            let base = Hit { burn: st.melee_burn, ..Hit::new(st.melee_dmg, facing, Knock::Light) };
            let (hb, mut hit) = match p.mv {
                Move::G1 | Move::G2 => (Rect::new(fx(r), p.pos.y + 2.0, r, 16.0), base),
                Move::G3 => {
                    // Códice de la Serpiente: el remate lanza en vez de empujar
                    let knock = if self.codices.finisher_launches() { Knock::Launch } else { Knock::Heavy };
                    (Rect::new(fx(r + 10.0), p.pos.y - 2.0, r + 10.0, 22.0), Hit { dmg: st.melee_dmg * 2, knock, breaker: true, ..base })
                }
                Move::Launch => (Rect::new(fx(r + 4.0), p.pos.y - 16.0, r + 4.0, 36.0), Hit { knock: Knock::Launch, breaker: true, ..base }),
                Move::Air => (Rect::new(fx(r + 2.0), p.pos.y - 2.0, r + 2.0, 22.0), Hit { knock: Knock::Juggle, ..base }),
                _ => (Rect::new(p.pos.x - 6.0, p.pos.y + 8.0, PW + 12.0, 16.0), Hit { knock: Knock::Spike, ..base }),
            };
            if p.crit_next {
                hit.dmg *= p.counter_mult;
                hit.crit = true;
            }
            let swing = p.swing;
            let mv = p.mv;
            self.hit_banners(hb, swing);
            let mut targets = Vec::new();
            for (i, e) in self.enemies.iter().enumerate() {
                if self.active_enemy(e) && e.last_swing != swing && hb.overlaps(&e.rect()) {
                    targets.push(i);
                }
            }
            let any = !targets.is_empty();
            let finisher = mv == Move::G3 || (mv == Move::Air && self.player.air_hits >= 3);
            let kind = if finisher { HitKind::Finisher } else { HitKind::Normal };
            let mut lifts = Vec::new();
            for i in targets {
                self.enemies[i].last_swing = swing;
                let c = self.enemies[i].center();
                let mut h = hit;
                if !h.crit && (gen_range(0.0, 1.0) < st.crit || self.codices.forced_crit(self.combo + 1)) {
                    h.dmg *= 2;
                    h.crit = true;
                }
                self.burst(c, if h.crit { 16 } else { 7 }, if h.crit { hex(0xffd23f) } else { hex(0xfff2b0) }, 60.0, 0.25, 0.0);
                self.damage_enemy(i, h, st);
                if gen_range(0.0, 1.0) < st.lifesteal && self.heal(1, st.max_hp) {
                    let pc = self.player.center();
                    self.ftext(pc - vec2(0.0, 14.0), "+1", hex(0x3ec9a0));
                }
                // bendiciones al golpear
                let oh = self.build.on_hit(kind, gen_range(0.0, 1.0));
                if oh.wet {
                    self.enemies[i].wet = 3.0;
                }
                if let Some(d) = oh.lightning {
                    self.lightning(i, d, oh.wet_bonus, oh.burning_bolts, st);
                }
                if let Some((d, n)) = oh.chain {
                    let mut near: Vec<(usize, f32)> = self
                        .enemies
                        .iter()
                        .enumerate()
                        .filter(|(j, e)| *j != i && self.active_enemy(e) && (e.center() - c).length() < 80.0)
                        .map(|(j, e)| (j, (e.center() - c).length()))
                        .collect();
                    near.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
                    for (j, _) in near.into_iter().take(n) {
                        let to = self.enemies[j].center();
                        self.bolt_line(c, to);
                        self.lightning(j, d, oh.wet_bonus, oh.burning_bolts, st);
                    }
                }
                if mv == Move::Launch {
                    let ol = self.build.on_launch();
                    if let Some(d) = ol.snakes {
                        self.burst(c, 10, hex(0x7ac05a), 50.0, 0.4, 0.0);
                        self.damage_enemy(i, Hit::new(d, facing, Knock::Juggle), st);
                    }
                    if let Some(a) = ol.area {
                        lifts.push((c, a));
                    }
                }
            }
            for (c, a) in lifts {
                let more: Vec<usize> = self
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| self.active_enemy(e) && e.last_swing != swing && (e.center() - c).length() < a)
                    .map(|(j, _)| j)
                    .collect();
                for j in more {
                    self.enemies[j].last_swing = swing;
                    let dir = (self.enemies[j].center().x - c.x).signum();
                    self.damage_enemy(j, Hit { breaker: true, ..Hit::new(1, dir, Knock::Launch) }, st);
                }
            }
            if any {
                let heavy = mv == Move::G3 || hit.crit || mv == Move::Launch;
                self.shake = self.shake.max(if heavy { 3.5 } else { 1.5 });
                self.hitstop = if heavy { 0.08 } else { 0.045 };
                if mv == Move::Air {
                    self.player.vel.y = self.player.vel.y.min(-70.0);
                }
                if hit.crit {
                    self.player.crit_next = false;
                }
            }
        }
        // Ráfaga cortante
        if self.player.dash_t > 0.0 && self.power(Ability::Rafaga) {
            let r = self.player.rect();
            let r = Rect::new(r.x - 4.0, r.y, r.w + 8.0, r.h);
            let id = self.player.dash_id;
            let mut targets = Vec::new();
            for (i, e) in self.enemies.iter().enumerate() {
                if self.active_enemy(e) && e.last_dash != id && r.overlaps(&e.rect()) {
                    targets.push(i);
                }
            }
            for i in targets {
                self.enemies[i].last_dash = id;
                let cut = self.build.on_dodge(false).cut.unwrap_or(2);
                self.damage_enemy(i, Hit::new(cut + st.dmg, facing, Knock::Light), st);
            }
        }
        // Torbellino: mantiene a los enemigos girando en el aire
        if self.player.tornado_t > 0.0 {
            let c = self.player.center();
            let mut hits = Vec::new();
            for (i, e) in self.enemies.iter_mut().enumerate() {
                if e.dead || e.spawn_t > 0.0 || (!e.awake && e.kind != EK::Boss) || (e.kind == EK::Boss && !self.boss_active) {
                    continue;
                }
                e.tornado_tick -= dt;
                if (e.center() - c).length() < 34.0 && e.tornado_tick <= 0.0 {
                    e.tornado_tick = 0.3;
                    hits.push((i, (e.center().x - c.x).signum()));
                }
            }
            for (i, dir) in hits {
                self.damage_enemy(i, Hit::new(2 + st.dmg, dir, Knock::Juggle), st);
            }
        }
        // quemaduras
        let mut burns = Vec::new();
        for (i, e) in self.enemies.iter_mut().enumerate() {
            if e.dead || e.burn <= 0.0 {
                continue;
            }
            e.burn -= dt;
            e.burn_tick -= dt;
            if e.burn_tick <= 0.0 {
                e.burn_tick = 0.5;
                burns.push(i);
            }
        }
        for i in burns {
            self.damage_enemy(i, Hit { player: false, ..Hit::new(st.burn_mult, 0.0, Knock::None) }, st);
        }
        for e in self.enemies.iter() {
            if !e.dead && e.burn > 0.0 && gen_range(0, 3) == 0 {
                let r = e.rect();
                self.parts.push(Part {
                    pos: vec2(gen_range(r.x, r.x + r.w), gen_range(r.y, r.y + r.h)),
                    vel: vec2(0.0, -30.0),
                    life: 0.4,
                    max: 0.4,
                    color: [hex(0xff6a10), hex(0xffd23f)][gen_range(0, 2)],
                    size: 1.0,
                    grav: -10.0,
                });
            }
        }
        // ataques enemigos (cajas de golpe) y contacto de cuerpos peligrosos
        let dashing = self.player.dash_t > 0.0;
        let pinv = self.player.invuln > 0.0;
        let mut hurt: Option<(i32, f32)> = None;
        let mut dodged = false;
        let boss_touch = self.boss_idx.map(|i| self.boss_contact(self.enemies[i].state)).unwrap_or(true);
        for e in self.enemies.iter_mut() {
            if e.dead || e.spawn_t > 0.0 || e.stun > 0.0 {
                continue;
            }
            if let Some(b) = e.atk_box {
                if !e.atk_hit && b.overlaps(&prect) {
                    if dashing {
                        dodged = true;
                    } else if !pinv {
                        e.atk_hit = true;
                        hurt = hurt.or(Some((1, e.center().x)));
                    }
                }
            }
            let contact = match e.kind {
                EK::Bat => e.awake && e.state != 0,
                EK::Boss => self.boss_active && boss_touch,
                _ => false,
            };
            if contact {
                let mut r = e.rect();
                if e.kind == EK::Boss {
                    r = Rect::new(r.x + 3.0, r.y + 4.0, r.w - 6.0, r.h - 4.0);
                }
                if r.overlaps(&prect) {
                    if dashing {
                        dodged = true;
                    } else if !pinv {
                        hurt = hurt.or(Some((if e.kind == EK::Boss { 2 } else { 1 }, e.center().x)));
                    }
                }
            }
        }
        if let Some(h) = hurt {
            self.pending_hurt.push(h);
        }
        self.dodge_event |= dodged;
        // esquiva perfecta: cámara lenta y contraataque
        if self.dodge_event {
            self.dodge_event = false;
            if self.player.dash_age < 0.16 && self.perfect_cd <= 0.0 {
                self.perfect_cd = 1.2;
                self.slowmo = 0.45;
                self.player.counter_t = 0.9;
                self.run.mirror = true;
                let od = self.build.on_dodge(true);
                self.player.counter_mult = od.counter_mult;
                self.player.energy = (self.player.energy + od.energy).min(100.0);
                let c = self.player.center();
                self.ftext(c - vec2(0.0, 18.0), "¡Esquiva perfecta!", hex(0x9ad8ff));
                self.burst(c, 20, hex(0xdff4ff), 70.0, 0.5, 0.0);
                self.audio.play(Sfx::Shield);
                self.player.frenzy = (self.player.frenzy + 8.0 * self.frenzy_gain()).min(100.0);
            }
        }
        self.perfect_cd -= dt;
    }

    pub(crate) fn damage_enemy(&mut self, i: usize, hit: Hit, st: &Stats) {
        let frenzy = self.player.frenzy_t > 0.0;
        let mut dmg = hit.dmg;
        if hit.player && frenzy {
            dmg = (dmg * 3 + 1) / 2;
        }
        // Mictlantecuhtli es inmune mientras los huesos sagrados estén esparcidos
        if self.enemies[i].kind == EK::Boss && self.boss_immune() {
            if self.enemies[i].flash <= -0.4 {
                let c = self.enemies[i].center();
                self.ftext(c - vec2(0.0, 30.0), "Inmune: recupera los huesos", hex(0xe8e2cc));
                self.enemies[i].flash = 0.05;
            }
            return;
        }
        // Pancuetlacalaya: un estandarte en pie protege a los enemigos cercanos
        if hit.player {
            dmg = crate::hazards::banner_damage(dmg, self.banner_protects(i));
        }
        // escudo frontal
        {
            let e = &mut self.enemies[i];
            if e.dead || e.spawn_t > 0.0 {
                return;
            }
            if e.kind == EK::Shield && e.shield_hp > 0 && hit.player {
                let frontal = hit.dir != 0.0 && hit.dir.signum() == -e.facing.signum();
                if hit.breaker {
                    e.shield_hp = 0;
                    let c = e.center();
                    self.burst(c, 30, hex(0xd8a030), 90.0, 0.6, 100.0);
                    self.ftext(c - vec2(0.0, 14.0), "¡Escudo roto!", hex(0xffd23f));
                    self.audio.play(Sfx::Explode);
                } else if frontal {
                    e.shield_hp -= 1;
                    e.flash = 0.05;
                    e.vel.x = hit.dir * 70.0;
                    let c = e.center() + vec2(-hit.dir * 6.0, 0.0);
                    let broke = e.shield_hp == 0;
                    self.burst(c, 8, hex(0xfff2b0), 60.0, 0.2, 0.0);
                    self.audio.play(Sfx::Shield);
                    if broke {
                        self.burst(c, 30, hex(0xd8a030), 90.0, 0.6, 100.0);
                        self.ftext(c - vec2(0.0, 14.0), "¡Escudo roto!", hex(0xffd23f));
                    } else if self.texts.iter().all(|t| t.text != "Bloqueado") {
                        self.ftext(c - vec2(0.0, 14.0), "Bloqueado", hex(0xaaaaaa));
                    }
                    return;
                }
            }
        }
        // Códice de la Luna: doble daño a enemigos aturdidos en el aire
        let juggled = {
            let e = &self.enemies[i];
            hit.player && e.kind != EK::Boss && e.stun > 0.0 && !e.on_ground
        };
        let dmg = dmg * self.codices.juggle_mult(juggled);
        let (center, top, dead_now, was_burning, kind, xp, amb) = {
            let e = &mut self.enemies[i];
            e.hp -= dmg;
            e.flash = 0.1;
            let was_burning = e.burn > 0.0;
            if hit.burn {
                e.burn = 2.0;
            }
            if e.kind != EK::Boss && hit.knock != Knock::None {
                let dir = hit.dir;
                match hit.knock {
                    Knock::Light => {
                        e.vel.x = dir * 110.0;
                        e.stun = e.stun.max(0.25);
                        if !e.on_ground || is_flyer(e.kind) {
                            e.vel.y = e.vel.y.min(-80.0);
                        }
                    }
                    Knock::Heavy => {
                        e.vel = vec2(dir * 240.0, -170.0);
                        e.stun = 0.6;
                    }
                    Knock::Launch => {
                        e.vel = vec2(dir * 25.0, -340.0);
                        e.stun = 1.0;
                    }
                    Knock::Juggle => {
                        e.vel = vec2(dir * 45.0, -130.0);
                        e.stun = e.stun.max(0.55);
                    }
                    Knock::Spike => {
                        e.vel = vec2(dir * 30.0, 280.0);
                        e.stun = 0.5;
                    }
                    Knock::None => {}
                }
                e.on_ground = false;
                if e.state == 1 || e.state == 2 {
                    e.state = 3;
                    e.timer = 0.2;
                    e.atk_box = None;
                }
            }
            let dead_now = e.hp <= 0;
            if dead_now {
                e.dead = true;
            }
            (e.center(), e.pos.y, dead_now, was_burning || hit.burn, e.kind, e.xp(), e.amb)
        };
        let _ = amb;
        // número de daño
        let (txt, col) = if hit.crit {
            (format!("¡{dmg}!"), hex(0xffd23f))
        } else if hit.burn && !hit.player {
            (format!("{dmg}"), hex(0xffb020))
        } else {
            (format!("{dmg}"), if frenzy && hit.player { hex(0xffe080) } else { WHITE })
        };
        self.ftext(vec2(center.x + gen_range(-3.0, 3.0), top - 2.0), txt, col);
        // combo
        if hit.player {
            let prev = self.combo;
            self.combo += 1;
            self.combo_t = COMBO_TIME * if self.day_mod() == Some(crate::calendar::DayMod::Enroscado) { 1.5 } else { 1.0 };
            self.combo_pop = 0.15;
            if self.player.frenzy_t <= 0.0 {
                let before = self.player.frenzy;
                self.player.frenzy = (self.player.frenzy + 3.0 * self.frenzy_gain()).min(100.0);
                if before < 100.0 && self.player.frenzy >= 100.0 && self.frenzy_ready_note <= 0.0 {
                    self.frenzy_ready_note = 6.0;
                    self.notice("¡Frenesí listo! Presiona F", hex(0xffd23f));
                }
            }
            for r in RANKS {
                if prev < r.0 && self.combo >= r.0 {
                    self.rank_pop = Some((r.1.to_string(), hex(r.2), 1.2));
                    self.audio.play(Sfx::Pickup);
                }
            }
            if self.combo.is_multiple_of(20) && self.heal(1, st.max_hp) {
                let pc = self.player.center();
                self.ftext(pc - vec2(0.0, 16.0), "+1 racha", hex(0xff7a8a));
            }
        }
        if !dead_now {
            if hit.knock != Knock::None {
                self.audio.play(Sfx::Hit);
            }
            return;
        }
        self.audio.play(Sfx::Hit);
        let dc = match kind {
            EK::Skeleton | EK::Shield | EK::Archer => hex(0xe8e2cc),
            EK::Bat => hex(0x8a3ab8),
            EK::Tzitzimitl => hex(0xfff08a),
            EK::Jaguar => hex(0xd8a030),
            EK::Eagle => hex(0xb08050),
            EK::Boss => hex(0xffd23f),
        };
        self.burst(center, 22, dc, 90.0, 0.6, 140.0);
        if kind != EK::Boss {
            self.kills += 1;
            self.hitstop = self.hitstop.max(0.05);
            // cada baja da huesos; el combo los multiplica
            let gained = (xp as f32 * xp_mult(self.combo) / 3.0).round().max(1.0) as u32;
            self.run.bones += gained * self.codices.bones_mult();
            if self.player.frenzy_t <= 0.0 {
                self.player.frenzy = (self.player.frenzy + 8.0 * self.frenzy_gain()).min(100.0);
            }
            if self.power(Ability::SangrePreciosa) {
                self.player.energy = (self.player.energy + 10.0).min(100.0);
                if gen_range(0.0, 1.0) < 0.35 && self.heal(1, st.max_hp) {
                    let pc = self.player.center();
                    self.ftext(pc - vec2(0.0, 14.0), "+1", hex(0xd8343a));
                }
            }
            let ok = self.build.on_kill(gen_range(0.0, 1.0));
            if self.heal(ok.heal, st.max_hp) {
                let pc = self.player.center();
                self.ftext(pc - vec2(0.0, 14.0), "+1", hex(0x4a9cff));
            }
            if frenzy && gen_range(0, 3) == 0 {
                self.heal(1, st.max_hp);
            }
            // Códice del Fuego Nuevo
            let ext = self.codices.frenzy_extend_on_kill();
            if ext > 0.0 && self.player.frenzy_t > 0.0 {
                self.player.frenzy_t = (self.player.frenzy_t + ext).min(self.build.frenzy_time());
            }
            // Códice de la Lluvia: rayo sobre el enemigo más cercano
            if self.codices.bolt_on_kill() {
                let near = self
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|(j, e)| *j != i && self.active_enemy(e) && (e.center() - center).length() < 140.0)
                    .min_by(|a, b| (a.1.center() - center).length().partial_cmp(&(b.1.center() - center).length()).unwrap())
                    .map(|(j, _)| j);
                if let Some(j) = near {
                    let to = self.enemies[j].center();
                    self.bolt_line(center, to);
                    self.lightning(j, 3 + st.dmg, 1.0, false, st);
                }
            }
            if was_burning && self.power(Ability::Combustion) {
                self.explosions.push((center, 4 + st.dmg));
            }
            if self.run.rng.chance(0.10) {
                self.pickups.push(Pickup { kind: PickK::Cacao, pos: center, base_y: center.y, vy: -120.0, t: 0.0, taken: false });
            }
        } else {
            self.boss_dead = true;
            self.victory_t = 2.5;
            self.shake = 10.0;
            self.slowmo = 1.2;
            self.audio.play(Sfx::Roar);
            for _ in 0..5 {
                let off = vec2(gen_range(-20.0, 20.0), gen_range(-25.0, 25.0));
                self.burst(center + off, 30, [hex(0xffd23f), hex(0x1a1622), hex(0xff6a10)][gen_range(0, 3)], 120.0, 1.2, 60.0);
            }
            for e in self.enemies.iter_mut().filter(|e| e.summoned) {
                e.dead = true;
            }
            self.projs.retain(|p| p.friendly);
            let t = self.boss_kind().defeated();
            self.notice(t, hex(0xffd23f));
        }
    }

    pub(crate) fn process_explosions(&mut self, st: &Stats) {
        let mut guard = 0;
        while let Some((c, dmg)) = self.explosions.pop() {
            guard += 1;
            if guard > 40 {
                self.explosions.clear();
                break;
            }
            self.burst(c, 26, hex(0xff8a1f), 90.0, 0.5, 0.0);
            self.burst(c, 10, hex(0xffd23f), 50.0, 0.4, 0.0);
            self.shake = self.shake.max(3.0);
            self.audio.play(Sfx::Explode);
            let targets: Vec<(usize, f32)> = self
                .enemies
                .iter()
                .enumerate()
                .filter(|(_, e)| self.active_enemy(e) && (e.center() - c).length() < 38.0)
                .map(|(i, e)| (i, (e.center().x - c.x).signum()))
                .collect();
            for (i, dir) in targets {
                self.damage_enemy(i, Hit { burn: true, ..Hit::new(dmg, dir, Knock::Juggle) }, st);
            }
        }
    }

    pub(crate) fn apply_hurt(&mut self, st: &Stats) {
        let hurts = std::mem::take(&mut self.pending_hurt);
        for (dmg, fx) in hurts {
            if self.state != State::Playing {
                break;
            }
            let oh = self.build.on_hurt(dmg, self.run.depth);
            let dmg = oh.dmg;
            let p = &mut self.player;
            if p.invuln > 0.0 || p.dash_t > 0.0 {
                continue;
            }
            let c = p.center();
            if st.shield && p.shield_t <= 0.0 {
                p.shield_t = st.shield_cd;
                p.invuln = 0.6;
                self.audio.play(Sfx::Shield);
                self.burst(c, 20, hex(0x3ec9a0), 60.0, 0.5, 0.0);
                self.ftext(c - vec2(0.0, 16.0), "Escudo", hex(0x3ec9a0));
                continue;
            }
            p.hp -= dmg;
            p.invuln = 1.0;
            p.vel = vec2(if c.x >= fx { 150.0 } else { -150.0 }, -200.0);
            p.hurt_flash = 0.12;
            p.attack_t = 0.0;
            p.mv = Move::None;
            let dead = p.hp <= 0;
            self.shake = self.shake.max(4.0);
            self.audio.play(Sfx::Hurt);
            self.ftext(c - vec2(0.0, 16.0), format!("-{dmg}"), hex(0xff5050));
            if self.combo >= 5 && !self.codices.keeps_combo_on_hurt() {
                self.ftext(c - vec2(0.0, 24.0), "Combo a la mitad", hex(0xff8a8a));
            }
            self.run.room_hurt = true;
            self.steal_heart(c, dmg);
            if self.codices.keeps_combo_on_hurt() {
                // Códice del Jaguar: el combo sobrevive
            } else if oh.lose_whole_combo {
                self.combo = 0;
            } else {
                self.combo /= 2;
            }
            if dead {
                if self.power(Ability::Renacer) && !self.player.revive_used {
                    self.player.revive_used = true;
                    self.player.hp = (st.max_hp / 2).max(1);
                    self.player.invuln = 2.0;
                    self.notice("¡Renaces de tus cenizas!", hex(0x3ec9a0));
                    self.burst(c, 40, hex(0x3ec9a0), 90.0, 1.0, -20.0);
                    self.audio.play(Sfx::Altar);
                } else if self.xolotl_revive(st.max_hp) {
                    // Xólotl, guía de los muertos, te devolvió
                } else {
                    self.die();
                    break;
                }
            }
        }
    }

    // ------------------------------------------------------------ combo

    pub(crate) fn update_combo(&mut self, dt: f32) {
        self.combo_pop -= dt;
        self.frenzy_ready_note -= dt;
        if let Some((_, _, t)) = &mut self.rank_pop {
            *t -= dt;
            if *t <= 0.0 {
                self.rank_pop = None;
            }
        }
        if self.combo > 0 {
            self.combo_t -= dt;
            if self.combo_t <= 0.0 {
                self.best_combo = self.best_combo.max(self.combo);
                if self.combo >= 5 {
                    let bonus = (self.combo / 3) as i32;
                    let n = self.combo;
                    self.notice(format!("Combo de {n} golpes: +{bonus} huesos"), hex(0xffd23f));
                    self.run.bones += bonus as u32;
                }
                self.combo = 0;
            }
        }
        self.best_combo = self.best_combo.max(self.combo);
    }

    // ------------------------------------------------------------ emboscadas

    pub(crate) fn update_ambush(&mut self, dt: f32) {
        if self.boss_active {
            return;
        }
        match self.amb_active {
            None => {
                let tx = (self.player.center().x / TS) as usize;
                let ty = (self.player.center().y / TS) as usize;
                let start = self
                    .level
                    .ambushes
                    .iter()
                    .enumerate()
                    .find(|(k, a)| !self.amb_done[*k] && tx > a.x0 + 1 && tx + 1 < a.x1 && ty >= a.y0)
                    .map(|(k, _)| k);
                if let (Some(k), true) = (start, self.player.on_ground) {
                    self.start_ambush(k);
                }
            }
            Some(k) => {
                // nadie sale de la arena: evita que una oleada se quede trabada
                let (l, r) = (self.level.ambushes[k].x0 as f32 * TS + TS + 2.0, self.level.ambushes[k].x1 as f32 * TS - 2.0);
                for &i in &self.amb_enemies {
                    let e = &mut self.enemies[i];
                    if !e.dead {
                        e.pos.x = e.pos.x.clamp(l, r - e.size.x);
                        e.pos.y = e.pos.y.max(8.0);
                        e.home.x = e.home.x.clamp(l, r - e.size.x);
                    }
                }
                let alive = self.amb_enemies.iter().filter(|i| !self.enemies[**i].dead).count();
                if alive == 0 {
                    self.amb_t -= dt;
                    if self.amb_t <= 0.0 {
                        let total = self.level.ambushes[k].waves.len();
                        if self.amb_wave < total {
                            self.spawn_wave(k, self.amb_wave);
                            self.amb_wave += 1;
                            self.amb_t = 1.0;
                        } else {
                            self.finish_ambush(k);
                        }
                    }
                }
            }
        }
    }

    fn start_ambush(&mut self, k: usize) {
        let (x0, x1, y0) = (self.level.ambushes[k].x0, self.level.ambushes[k].x1, self.level.ambushes[k].y0);
        self.amb_active = Some(k);
        self.amb_wave = 0;
        self.amb_t = 0.7;
        self.amb_enemies.clear();
        self.amb_backup.clear();
        for col in [x0, x1] {
            for y in 0..self.level.h {
                let t = self.level.get(col as i32, y as i32);
                if t != SOLID {
                    self.amb_backup.push((col, y, t));
                    self.level.set(col, y, SOLID);
                }
            }
        }
        // los enemigos que ya estaban dentro también cuentan
        for (i, e) in self.enemies.iter().enumerate() {
            let tx = (e.center().x / TS) as usize;
            let ty = (e.center().y / TS) as usize;
            if !e.dead && e.kind != EK::Boss && tx > x0 && tx < x1 && ty >= y0 {
                self.amb_enemies.push(i);
            }
        }
        self.audio.play(Sfx::Roar);
        self.shake = 5.0;
        self.notice("¡EMBOSCADA! Acaba con todas las oleadas", hex(0xff5a5a));
    }

    fn spawn_wave(&mut self, k: usize, w: usize) {
        let wave = self.level.ambushes[k].waves[w].clone();
        let total = self.level.ambushes[k].waves.len();
        for (n, s) in wave.iter().enumerate() {
            if let Some(mut e) = spawn_enemy(s.kind, s.x, s.y) {
                match self.day_mod() {
                    Some(crate::calendar::DayMod::Escamas) => {
                        e.max_hp = e.max_hp * 5 / 4;
                        e.hp = e.max_hp;
                    }
                    Some(crate::calendar::DayMod::Aguacero) => e.wet = 9999.0,
                    _ => {}
                }
                e.awake = true;
                e.amb = true;
                e.spawn_t = 0.55 + n as f32 * 0.15;
                e.cd = 0.6 + gen_range(0.0, 0.6);
                if e.kind == EK::Bat {
                    e.state = 4;
                }
                self.amb_enemies.push(self.enemies.len());
                self.enemies.push(e);
            }
        }
        self.notice(format!("Oleada {}/{}", w + 1, total), hex(0xff8a8a));
        self.audio.play(Sfx::Shoot);
    }

    fn finish_ambush(&mut self, k: usize) {
        for (x, y, t) in std::mem::take(&mut self.amb_backup) {
            self.level.set(x, y, t);
        }
        self.amb_done[k] = true;
        self.amb_active = None;
        self.amb_enemies.clear();
        self.slowmo = 0.6;
        if self.level.zone.is_some() {
            self.room_cleared();
        } else {
            self.notice("¡Emboscada superada!", hex(0xffd23f));
        }
        self.audio.play(Sfx::LevelUp);
        self.run.bones += 5;
        self.player.frenzy = (self.player.frenzy + 40.0 * self.frenzy_gain()).min(100.0);
        let c = self.player.center();
        for dx in [-10.0, 10.0] {
            self.pickups.push(Pickup { kind: PickK::Cacao, pos: c + vec2(dx, -10.0), base_y: c.y, vy: -150.0, t: 0.0, taken: false });
        }
        self.burst(c, 40, hex(0xffd23f), 100.0, 0.9, 0.0);
    }

    pub fn ambush_bounds(&self) -> Option<(f32, f32)> {
        self.amb_active.map(|k| {
            let a = &self.level.ambushes[k];
            (a.x0 as f32 * TS, (a.x1 + 1) as f32 * TS)
        })
    }

    /// Línea de rayo visual entre dos puntos.
    pub(crate) fn bolt_line(&mut self, a: Vec2, b: Vec2) {
        let n = ((b - a).length() / 4.0).max(2.0) as i32;
        for k in 0..=n {
            let p = a.lerp(b, k as f32 / n as f32) + vec2(gen_range(-2.0, 2.0), gen_range(-2.0, 2.0));
            self.parts.push(Part { pos: p, vel: Vec2::ZERO, life: 0.18, max: 0.18, color: if k % 2 == 0 { hex(0xeaf6ff) } else { hex(0x6ab0ff) }, size: 1.0, grav: 0.0 });
        }
    }

    /// Rayo de Tláloc sobre un enemigo (cae del cielo). Más daño si está mojado.
    pub(crate) fn lightning(&mut self, i: usize, dmg: i32, wet_bonus: f32, burn: bool, st: &Stats) {
        if self.enemies[i].dead {
            return;
        }
        let c = self.enemies[i].center();
        let d = if self.enemies[i].wet > 0.0 { (dmg as f32 * wet_bonus).round() as i32 } else { dmg };
        let mut prev = c - vec2(gen_range(-8.0, 8.0), 70.0);
        for k in 1..=7 {
            let q = vec2(c.x + gen_range(-5.0, 5.0), c.y - 70.0 + k as f32 * 10.0);
            self.bolt_line(prev, q);
            prev = q;
        }
        self.burst(c, 10, hex(0xbfe4ff), 70.0, 0.25, 0.0);
        self.shake = self.shake.max(2.0);
        self.damage_enemy(i, Hit { burn, ..Hit::new(d, 0.0, Knock::Light) }, st);
    }
}
