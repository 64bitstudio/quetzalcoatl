//! Herramientas de depuración: piloto automático que pelea solo (QZ_AUTO=1).

use macroquad::prelude::*;

use crate::game::*;

impl Game {
    /// Piloto automático de depuración: pelea solo para probar el combate sin teclado.
    pub(crate) fn autopilot(&mut self, frame: u32) {
        let p = &self.player;
        let pc = p.center();
        let mut down = 0;
        let mut press = 0;
        let target = self
            .enemies
            .iter()
            .filter(|e| !e.dead && e.spawn_t <= 0.0 && (e.awake || (e.kind == EK::Boss && self.boss_active)) && (e.center() - pc).length() < 220.0)
            .min_by(|a, b| (a.center() - pc).length().partial_cmp(&(b.center() - pc).length()).unwrap());
        if let Some(e) = target {
            let d = e.center() - pc;
            let threat = self.enemies.iter().any(|o| !o.dead && o.state == 1 && o.timer < 0.12 && (o.center() - pc).length() < 50.0);
            if threat && frame.is_multiple_of(2) {
                press |= auto::DASH;
                down |= if d.x > 0.0 { auto::LEFT } else { auto::RIGHT };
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
        } else {
            down |= auto::RIGHT;
            if p.on_ground && (p.vel.x.abs() < 5.0 || frame.is_multiple_of(45)) {
                press |= auto::JUMP;
            }
            down |= auto::JUMP;
        }
        if p.frenzy >= 100.0 && p.frenzy_t <= 0.0 {
            press |= auto::FRENZY;
        }
        auto::set(down, press);
    }
}
