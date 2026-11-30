//! Movimiento y física del jugador (salto, coyote time, planeo, caídas, pinchos) y efectos de su build.

use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::art::hex;
use crate::audio::Sfx;
use crate::game::*;
use crate::items::*;
use crate::level::{PLAT, SOLID, SPIKE, TS};

impl Game {
    pub(crate) fn update_player(&mut self, dt: f32, st: &Stats) {
        let can_heal = self.build.can_heal(self.run.depth);
        let p = &mut self.player;
        p.invuln -= dt;
        p.attack_t -= dt;
        p.attack_cd -= dt;
        p.dash_cd -= dt;
        p.shoot_cd -= dt;
        p.drop_t -= dt;
        p.ult_cd -= dt;
        p.hurt_flash -= dt;
        if p.shield_t > 0.0 {
            p.shield_t -= dt;
        }
        p.energy = (p.energy + st.regen * dt).min(100.0);
        if st.hp_regen && can_heal && p.hp < st.max_hp {
            p.regen_t += dt;
            if p.regen_t >= 8.0 {
                p.regen_t = 0.0;
                p.hp += 1;
                let c = p.center();
                self.ftext(c - vec2(0.0, 14.0), "+1", hex(0x3ec9a0));
            }
        }
        let p = &mut self.player;
        p.hp = p.hp.min(st.max_hp);

        let mut ix = 0.0;
        if key_left() {
            ix -= 1.0;
        }
        if key_right() {
            ix += 1.0;
        }
        let speed = 100.0 * st.speed * if p.frenzy_t > 0.0 { 1.25 } else { 1.0 };
        p.gliding = false;
        if p.dash_t > 0.0 {
            p.dash_t -= dt;
            p.vel.x = p.facing * 300.0;
            p.vel.y = 0.0;
        } else if p.mv == Move::Slam {
            p.vel.y = (p.vel.y + 2400.0 * dt).min(460.0);
            p.vel.x = 0.0;
        } else {
            let accel = if p.on_ground { 1500.0 } else { 1000.0 };
            // durante un golpe en el suelo casi no hay control: se respeta la estocada
            let ctrl = if p.attack_t > 0.0 && p.on_ground { 0.15 } else { 1.0 };
            let target = if ctrl < 1.0 { p.vel.x * 0.85 } else { ix * speed };
            p.vel.x = approach(p.vel.x, target, accel * dt);
            if ix != 0.0 && p.attack_t <= 0.0 {
                p.facing = ix;
            }
            p.vel.y += GRAV * dt;
            if st.glide && jump_down() && p.vel.y > 45.0 {
                p.vel.y = 45.0;
                p.gliding = true;
            }
            p.vel.y = p.vel.y.min(330.0);
        }

        // salto (con coyote time, buffer y saltos aéreos)
        if jump_pressed() {
            p.jump_buf = 0.13;
        } else {
            p.jump_buf -= dt;
        }
        if p.on_ground {
            p.coyote = 0.09;
            p.air_jumps = st.air_jumps;
        } else {
            p.coyote -= dt;
        }
        let mut jumped = 0;
        if p.jump_buf > 0.0 && p.dash_t <= 0.0 {
            let ty = ((p.pos.y + PH + 1.0) / TS).floor() as i32;
            let t1 = self.level.get((p.pos.x / TS).floor() as i32, ty);
            let t2 = self.level.get(((p.pos.x + PW - 0.01) / TS).floor() as i32, ty);
            let on_plat = p.on_ground && t1 != SOLID && t2 != SOLID && (t1 == PLAT || t2 == PLAT);
            if key_down() && on_plat {
                p.drop_t = 0.25;
                p.jump_buf = 0.0;
                p.on_ground = false;
                p.pos.y += 1.0;
            } else if p.coyote > 0.0 {
                p.vel.y = -JUMP_V;
                p.coyote = 0.0;
                p.jump_buf = 0.0;
                jumped = 1;
            } else if p.air_jumps > 0 {
                p.air_jumps -= 1;
                p.vel.y = -JUMP_V * 0.92;
                p.jump_buf = 0.0;
                jumped = 2;
            }
        }
        if !jump_down() && p.vel.y < -120.0 && p.dash_t <= 0.0 && p.invuln < 0.8 {
            p.vel.y = -120.0;
        }

        let (_, ground) = move_body(&self.level, &mut p.pos, &mut p.vel, vec2(PW, PH), dt, p.drop_t <= 0.0);
        let landed = ground && !p.on_ground;
        p.on_ground = ground;
        let moving = p.vel.x.abs() > 10.0;
        p.anim += dt * if moving { p.vel.x.abs() / 90.0 } else { 0.0 };

        // posición segura (para volver si caes al vacío)
        if ground {
            let ty = ((p.pos.y + PH + 1.0) / TS).floor() as i32;
            let l = self.level.get((p.pos.x / TS).floor() as i32, ty);
            let r = self.level.get(((p.pos.x + PW) / TS).floor() as i32, ty);
            if l == SOLID && r == SOLID {
                p.safe = p.pos;
            }
        }
        let center = p.center();
        let facing = p.facing;
        let pos = p.pos;

        if jumped == 2 && self.codices.air_jump_gust() {
            // Códice del Colibrí: ráfaga hacia abajo en cada salto aéreo
            self.projs.push(Proj::new(PK::Wind, vec2(center.x, pos.y + PH), vec2(0.0, 260.0), 6.0, 2 + st.dmg, 0.45, true, true, false));
        }
        if jumped > 0 {
            self.audio.play(Sfx::Jump);
            let hp = self.equip.head.color();
            let col = if jumped == 2 { hp } else { hex(0xc8b08a) };
            self.burst(vec2(center.x, pos.y + PH), if jumped == 2 { 12 } else { 5 }, col, 40.0, 0.4, 60.0);
        }
        if landed {
            self.burst(vec2(center.x, pos.y + PH), 4, hex(0xc8b08a), 30.0, 0.3, 40.0);
        }

        // caída al vacío
        if pos.y > self.level.height_px() + 30.0 {
            let safe = self.player.safe;
            self.player.pos = safe;
            self.player.vel = Vec2::ZERO;
            self.player.invuln = 0.0;
            self.pending_hurt.push((1, safe.x));
            self.notice("Caíste al vacío", hex(0xff8a8a));
        }

        // pinchos de obsidiana
        {
            let r = self.player.rect();
            let x0 = (r.x / TS).floor() as i32;
            let x1 = ((r.x + r.w - 0.01) / TS).floor() as i32;
            let y0 = (r.y / TS).floor() as i32;
            let y1 = ((r.y + r.h - 0.01) / TS).floor() as i32;
            'outer: for tx in x0..=x1 {
                for ty in y0..=y1 {
                    if self.level.get(tx, ty) == SPIKE && r.y + r.h > ty as f32 * TS + 7.0 {
                        if self.player.invuln <= 0.0 {
                            self.pending_hurt.push((1, tx as f32 * TS + TS / 2.0));
                        }
                        self.player.vel.y = -230.0;
                        break 'outer;
                    }
                }
            }
        }

        self.player_actions(dt, st);

        // efectos visuales de la build
        let p = &self.player;
        let c = p.center();
        if p.dash_t > 0.0 {
            self.parts.push(Part { pos: c + vec2(gen_range(-4.0, 4.0), gen_range(-8.0, 8.0)), vel: Vec2::ZERO, life: 0.25, max: 0.25, color: hex(0xdff4ff), size: 2.0, grav: 0.0 });
        }
        if p.gliding && gen_range(0, 4) == 0 {
            self.parts.push(Part { pos: c + vec2(-facing * 6.0, 4.0), vel: vec2(-facing * 10.0, 20.0), life: 0.7, max: 0.7, color: hex(0xdff4ff), size: 1.0, grav: 0.0 });
        }
        if self.equip.cape == Set::Fuego && moving && gen_range(0, 3) == 0 {
            self.parts.push(Part { pos: c + vec2(-facing * 6.0, gen_range(-2.0, 8.0)), vel: vec2(0.0, -25.0), life: 0.5, max: 0.5, color: [hex(0xff6a10), hex(0xffd23f)][gen_range(0, 2)], size: 1.0, grav: -10.0 });
        }
        if self.equip.weapon == Set::Fuego && gen_range(0, 6) == 0 {
            let wx = if facing > 0.0 { p.pos.x + 9.0 } else { p.pos.x - 1.0 };
            self.parts.push(Part { pos: vec2(wx, p.pos.y + gen_range(4.0, 12.0)), vel: vec2(0.0, -20.0), life: 0.4, max: 0.4, color: hex(0xff8a1f), size: 1.0, grav: -10.0 });
        }
        for set in [Set::Viento, Set::Fuego, Set::Jade] {
            if self.equip.count(set) == 3 && gen_range(0, 3) == 0 {
                let a = gen_range(0.0, std::f32::consts::TAU);
                self.parts.push(Part { pos: c + vec2(a.cos() * 11.0, a.sin() * 13.0), vel: vec2(0.0, -18.0), life: 0.6, max: 0.6, color: set.color(), size: 1.0, grav: 0.0 });
            }
        }
        if p.tornado_t > 0.0 {
            for k in 0..3 {
                let a = self.time * 12.0 + k as f32 * 2.1;
                let rr = 14.0 + (self.time * 5.0 + k as f32).sin() * 8.0;
                self.parts.push(Part { pos: c + vec2(a.cos() * rr, a.sin() * rr * 0.6 - 2.0), vel: vec2(0.0, -30.0), life: 0.3, max: 0.3, color: hex(0xdff4ff), size: 2.0, grav: 0.0 });
            }
        }
    }
}
