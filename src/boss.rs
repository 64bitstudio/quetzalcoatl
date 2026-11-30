//! IA de Tezcatlipoca: estados de salto, fragmentos de obsidiana, invocación y embestida.

use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::art::hex;
use crate::audio::Sfx;
use crate::game::*;

impl Game {
    pub(crate) fn update_boss(&mut self, dt: f32) {
        let Some(bi) = self.boss_idx else { return };
        if !self.boss_active || self.enemies[bi].dead {
            return;
        }
        let pc = self.player.center();
        let mut new_projs = Vec::new();
        let mut summon = false;
        let mut shake = 0.0f32;
        let mut roar = false;
        {
            let e = &mut self.enemies[bi];
            e.t += dt;
            e.flash -= dt;
            e.timer -= dt;
            let phase2 = e.hp * 2 < e.max_hp;
            let idle = if phase2 { 0.7 } else { 1.2 };
            let d = pc - e.center();
            match e.state {
                0 => {
                    e.vel.x = approach(e.vel.x, 0.0, 600.0 * dt);
                    e.facing = if d.x >= 0.0 { 1.0 } else { -1.0 };
                    if e.timer <= 0.0 {
                        let r = gen_range(0, 4);
                        match r {
                            0 => {
                                e.state = 1;
                                e.timer = 0.35;
                            }
                            1 => {
                                e.state = 2;
                                e.timer = 0.6;
                                e.volleys = 0;
                            }
                            2 => {
                                e.state = 3;
                                e.timer = 0.5;
                            }
                            _ => {
                                e.state = 4;
                                e.timer = 0.55;
                            }
                        }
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
                        shake = 5.0;
                        let fy = e.pos.y + e.size.y - 6.0;
                        let c = e.center();
                        for dir in [-1.0, 1.0] {
                            new_projs.push(Proj::new(PK::Wave, vec2(c.x + dir * 14.0, fy), vec2(dir * 150.0, 0.0), 6.0, 1, 1.8, false, false, false));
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
                            new_projs.push(Proj::new(PK::Shard, c, vec2(a.cos(), a.sin()) * 140.0, 3.0, 1, 3.0, false, false, false));
                        }
                        e.volleys += 1;
                        if phase2 && e.volleys < 2 {
                            e.timer = 0.35;
                        } else {
                            e.state = 0;
                            e.timer = idle;
                        }
                    }
                }
                3 => {
                    if e.timer <= 0.0 {
                        summon = true;
                        roar = true;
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
                    e.vel.x = e.facing * if phase2 { 280.0 } else { 230.0 };
                    if e.timer <= 0.0 {
                        e.state = 0;
                        e.timer = idle;
                    }
                }
                _ => e.state = 0,
            }
            e.vel.y = (e.vel.y + GRAV * dt).min(400.0);
            let (hx, g) = move_body(&self.level, &mut e.pos, &mut e.vel, e.size, dt, false);
            e.on_ground = g;
            if hx && e.state == 41 {
                shake = 6.0;
                e.state = 0;
                e.timer = idle;
                e.facing = -e.facing;
            }
        }
        if summon {
            let alive = self.enemies.iter().filter(|e| e.summoned && !e.dead).count();
            let c = self.enemies[bi].center();
            for k in 0..(3usize.saturating_sub(alive)).min(2) {
                let mut b = Enemy::new(EK::Bat, c.x + if k == 0 { -24.0 } else { 24.0 }, c.y);
                b.awake = true;
                b.state = 4;
                b.summoned = true;
                self.enemies.push(b);
                self.burst(vec2(c.x + if k == 0 { -24.0 } else { 24.0 }, c.y - 16.0), 10, hex(0x8a3ab8), 40.0, 0.5, 0.0);
            }
        }
        if roar {
            self.audio.play(Sfx::Roar);
        }
        if !new_projs.is_empty() {
            self.audio.play(Sfx::Shoot);
        }
        self.projs.extend(new_projs);
        self.shake = self.shake.max(shake);
        // humo del espejo
        if gen_range(0, 3) == 0 {
            let e = &self.enemies[bi];
            let mx = if e.facing > 0.0 { e.pos.x - 6.0 + 13.0 * 2.0 } else { e.pos.x - 6.0 + (19 - 15) as f32 * 2.0 };
            self.parts.push(Part { pos: vec2(mx + gen_range(0.0, 6.0), e.pos.y + 48.0), vel: vec2(gen_range(-5.0, 5.0), -20.0), life: 1.2, max: 1.2, color: hex(0x8a8aa8), size: 2.0, grav: -8.0 });
        }
    }
}
