//! Herramientas de depuración: piloto automático que pelea solo (QZ_AUTO=1).

use macroquad::prelude::*;

use crate::game::*;
use crate::level::{PLAT, SOLID, TS};

impl Game {
    /// Piloto automático de depuración: pelea solo para probar el combate sin teclado.
    pub(crate) fn autopilot(&mut self, frame: u32) {
        let p = &self.player;
        let pc = p.center();
        let mut down = 0;
        let mut press = 0;
        // salas de descenso: bajar por los huecos hasta la cámara del fondo
        let descending = self.level.h > 14
            && self.amb_active.is_none()
            && !self.run.cleared
            && self.level.ambushes.first().is_some_and(|a| pc.y / TS < a.y0 as f32);
        let target = self
            .enemies
            .iter()
            .filter(|e| {
                !e.dead
                    && e.spawn_t <= 0.0
                    && (e.awake || (e.kind == EK::Boss && self.boss_active))
                    && ((e.center() - pc).length() < 220.0 || self.amb_active.is_some() || self.boss_active)
            })
            .min_by(|a, b| (a.center() - pc).length().partial_cmp(&(b.center() - pc).length()).unwrap());
        // trampa de Mictlantecuhtli: primero recuperar los huesos sagrados
        let sacred = self
            .pickups
            .iter()
            .filter(|k| matches!(k.kind, PickK::Sacred) && !k.taken)
            .min_by(|a, b| (a.pos - pc).length().partial_cmp(&(b.pos - pc).length()).unwrap())
            .map(|k| k.pos);
        if let Some(sp) = sacred {
            let dx = sp.x - pc.x;
            if dx.abs() > 3.0 {
                down |= if dx > 0.0 { auto::RIGHT } else { auto::LEFT };
            }
            if sp.y < pc.y - 20.0 && p.on_ground && frame.is_multiple_of(15) {
                press |= auto::JUMP;
                down |= auto::JUMP;
            }
            // esquiva si viene un golpe
            if self.player.invuln <= 0.0 && frame.is_multiple_of(40) {
                press |= auto::DASH;
            }
        } else if descending {
            let row = ((p.pos.y + PH + 1.0) / TS).floor() as i32;
            let col = (pc.x / TS).floor() as i32;
            let hole = (1..self.level.w as i32 - 1).filter(|x| self.level.get(*x, row) != SOLID).min_by_key(|x| (x - col).abs());
            if let Some(hx) = hole {
                let dx = hx as f32 * TS + TS / 2.0 - pc.x;
                if dx.abs() > 3.0 {
                    down |= if dx > 0.0 { auto::RIGHT } else { auto::LEFT };
                } else if self.level.get(hx, row) == PLAT && p.on_ground {
                    down |= auto::DOWN;
                    press |= auto::JUMP;
                }
            }
        } else if let Some(e) = target {
            let d = e.center() - pc;
            let threat = self.enemies.iter().any(|o| !o.dead && o.state == 1 && o.timer < 0.12 && (o.center() - pc).length() < 50.0);
            if threat && frame.is_multiple_of(2) {
                press |= auto::DASH;
                down |= if d.x > 0.0 { auto::LEFT } else { auto::RIGHT };
            } else if d.y > 18.0 && p.on_ground && d.x.abs() < 40.0 {
                // el enemigo está en un piso de abajo: bajar por la plataforma o caminar hasta la orilla
                let row = ((p.pos.y + PH + 1.0) / TS).floor() as i32;
                let col = (pc.x / TS).floor() as i32;
                if self.level.get(col, row) == PLAT {
                    down |= auto::DOWN;
                    press |= auto::JUMP;
                } else {
                    let edge = (1..self.level.w as i32 - 1)
                        .filter(|x| self.level.get(*x, row) != SOLID)
                        .min_by_key(|x| (x - col).abs());
                    if let Some(ex) = edge {
                        down |= if ex as f32 * TS + TS / 2.0 > pc.x { auto::RIGHT } else { auto::LEFT };
                    }
                }
            } else if d.x.abs() > 18.0 {
                down |= if d.x > 0.0 { auto::RIGHT } else { auto::LEFT };
            } else if frame.is_multiple_of(6) {
                let cycle = (frame / 6) % 10;
                if cycle == 3 && p.on_ground {
                    down |= auto::DOWN;
                } else if cycle == 4 && p.on_ground {
                    press |= auto::JUMP;
                    down |= auto::JUMP;
                } else if cycle == 8 && !p.on_ground {
                    down |= auto::DOWN;
                }
                press |= auto::ATK;
                if d.x != 0.0 && (d.x > 0.0) != (p.facing > 0.0) {
                    down |= if d.x > 0.0 { auto::RIGHT } else { auto::LEFT };
                }
            }
            if d.y < -24.0 && p.on_ground && frame.is_multiple_of(20) {
                press |= auto::JUMP;
                down |= auto::JUMP;
            }
        } else if let Some(d) = self.doors.iter().filter(|d| d.open).min_by(|a, b| (a.pos.x - pc.x).abs().partial_cmp(&(b.pos.x - pc.x).abs()).unwrap()) {
            // sala despejada: recoger la recompensa (está en el camino) y cruzar la puerta más cercana
            let dx = d.pos.x - pc.x;
            if pc.y < d.pos.y - 30.0 && p.on_ground && dx.abs() < 40.0 {
                // está sobre una plataforma encima de la puerta: dejarse caer
                down |= auto::DOWN;
                press |= auto::JUMP;
            } else if dx.abs() > 4.0 {
                down |= if dx > 0.0 { auto::RIGHT } else { auto::LEFT };
            } else if frame.is_multiple_of(10) {
                press |= auto::ENTER;
            }
            if p.on_ground && p.vel.x.abs() < 5.0 && dx.abs() > 4.0 && frame.is_multiple_of(30) {
                press |= auto::JUMP;
            }
        } else if let Some(a) = self
            .level
            .ambushes
            .iter()
            .enumerate()
            .find(|(k, _)| self.amb_active.is_none() && !self.amb_done.get(*k).copied().unwrap_or(true))
            .map(|(_, a)| a)
        {
            // emboscada pendiente (arenas): ir al centro y quedarse en el suelo para activarla
            let cx = (a.x0 + a.x1) as f32 * TS / 2.0;
            let dx = cx - pc.x;
            if dx.abs() > 8.0 {
                down |= if dx > 0.0 { auto::RIGHT } else { auto::LEFT };
            }
        } else {
            down |= auto::RIGHT;
            if p.on_ground && (p.vel.x.abs() < 5.0 || frame.is_multiple_of(45)) {
                press |= auto::JUMP;
            }
            down |= auto::JUMP;
        }
        // navegación: saltar paredes y huecos que estén justo adelante
        let dir = if down & auto::RIGHT != 0 { 1 } else if down & auto::LEFT != 0 { -1 } else { 0 };
        if dir != 0 && p.on_ground && !descending {
            let tx = ((pc.x + dir as f32 * 10.0) / TS).floor() as i32;
            let feet = ((p.pos.y + PH - 1.0) / TS).floor() as i32;
            let wall = self.level.get(tx, feet) == SOLID || self.level.get(tx, feet - 1) == SOLID;
            let gap = (1..=2).all(|k| {
                let t = self.level.get(tx + dir * (k - 1), feet + 1);
                t != SOLID && t != PLAT
            });
            if wall || gap || p.vel.x.abs() < 3.0 {
                press |= auto::JUMP;
                down |= auto::JUMP;
            }
        }
        // mantener el salto mientras sube (salto completo, como un jugador)
        if !p.on_ground && p.vel.y < 0.0 {
            down |= auto::JUMP;
        }
        if p.frenzy >= 100.0 && p.frenzy_t <= 0.0 {
            press |= auto::FRENZY;
        }
        // orden a Xólotl de vez en cuando si hay enemigos despiertos
        if frame % 180 == 90 && self.enemies.iter().any(|e| !e.dead && e.awake) {
            press |= auto::XOLOTL;
        }
        auto::set(down, press);
    }
}
