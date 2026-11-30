//! Xólotl, el gemelo xoloitzcuintle de Quetzalcóatl y guía de los muertos (ticket 008, HU-8 de
//! `docs/definiciones/roguelite-mictlan.md`). Te sigue, trae cacao y huesos, muerde a los enemigos
//! aturdidos (mantiene el malabar), obedece una orden (Q) y te revive una vez por nivel.

use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::art::hex;
use crate::audio::Sfx;
use crate::combat::{Hit, Knock};
use crate::game::*;
use crate::level::{PLAT, SOLID, TS};

const SIZE: Vec2 = Vec2::new(10.0, 9.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Task {
    Seguir,
    /// Ir por un objeto (índice en `pickups`).
    Traer(usize),
    /// Atacar al enemigo marcado (índice en `enemies`) durante un tiempo.
    Atacar(usize),
}

pub struct Xolotl {
    pub pos: Vec2,
    pub vel: Vec2,
    pub facing: f32,
    pub on_ground: bool,
    pub task: Task,
    pub task_t: f32,
    pub bite_cd: f32,
    pub bite_t: f32,
    pub t: f32,
    /// Reviviciones que quedan en este nivel.
    pub revives_left: u32,
    /// Veces que revivió al jugador en la partida (para depurar y el resumen).
    pub revived: u32,
}

impl Default for Xolotl {
    fn default() -> Self {
        Xolotl {
            pos: Vec2::ZERO,
            vel: Vec2::ZERO,
            facing: 1.0,
            on_ground: false,
            task: Task::Seguir,
            task_t: 0.0,
            bite_cd: 0.0,
            bite_t: 0.0,
            t: 0.0,
            revives_left: 1,
            revived: 0,
        }
    }
}

impl Xolotl {
    /// Al empezar un nivel: 1 revivir base + los que dé la aldea.
    pub fn reset_level(&mut self, bonus: u32) {
        self.revives_left = 1 + bonus;
    }

    /// Consume un revivir si queda.
    pub fn try_revive(&mut self) -> bool {
        if self.revives_left > 0 {
            self.revives_left -= 1;
            true
        } else {
            false
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, SIZE.x, SIZE.y)
    }

    pub fn center(&self) -> Vec2 {
        self.pos + SIZE * 0.5
    }
}

/// Objetivo de la orden: el enemigo vivo más cercano hacia donde mira el jugador (o muy cerca detrás).
pub fn pick_target(player: Vec2, facing: f32, enemies: &[(Vec2, bool)], range: f32) -> Option<usize> {
    enemies
        .iter()
        .enumerate()
        .filter(|(_, (p, alive))| {
            let d = *p - player;
            *alive && d.length() < range && (d.x * facing > -16.0)
        })
        .min_by(|a, b| (a.1 .0 - player).length().partial_cmp(&(b.1 .0 - player).length()).unwrap())
        .map(|(i, _)| i)
}

/// Xólotl solo trae cacao y huesos: nunca recompensas que abren elecciones (bendición, pacto, códice, pluma).
pub fn fetchable(k: PickK) -> bool {
    matches!(k, PickK::Cacao | PickK::Bones(_) | PickK::Sacred)
}

fn command_pressed() -> bool {
    is_key_pressed(KeyCode::Q) || auto::pressed(auto::XOLOTL)
}

impl Game {
    /// Xólotl acompaña solo en el descenso (no en el prólogo).
    pub fn xolotl_active(&self) -> bool {
        self.run.depth > 0
    }

    pub(crate) fn place_xolotl(&mut self) {
        let p = self.player.pos;
        self.xolotl.pos = vec2(p.x - 14.0, p.y + 11.0);
        self.xolotl.vel = Vec2::ZERO;
        self.xolotl.task = Task::Seguir;
    }

    pub(crate) fn update_xolotl(&mut self, dt: f32, st: &Stats) {
        if !self.xolotl_active() {
            return;
        }
        let pc = self.player.center();
        let facing = self.player.facing;
        // orden del jugador
        if command_pressed() {
            let list: Vec<(Vec2, bool)> = self.enemies.iter().map(|e| (e.center(), !e.dead && e.spawn_t <= 0.0 && (e.awake || e.kind == EK::Boss))).collect();
            if let Some(i) = pick_target(pc, facing, &list, 170.0) {
                self.xolotl.task = Task::Atacar(i);
                self.xolotl.task_t = 3.0;
                self.ftext(pc - vec2(0.0, 18.0), "¡Xólotl, ataca!", hex(0xc8a070));
            } else if let Some(i) = self.nearest_pickup(self.xolotl.center(), 220.0) {
                self.xolotl.task = Task::Traer(i);
                self.xolotl.task_t = 4.0;
                self.ftext(pc - vec2(0.0, 18.0), "¡Xólotl, trae!", hex(0xc8a070));
            }
            self.audio.play(Sfx::Pickup);
        }
        let x = &mut self.xolotl;
        x.t += dt;
        x.bite_cd -= dt;
        x.bite_t -= dt;
        x.task_t -= dt;
        // si se queda muy atrás o cae, aparece junto al jugador
        if (x.center() - pc).length() > 230.0 || x.pos.y > self.level.height_px() + 20.0 {
            x.pos = vec2(self.player.pos.x - 14.0, self.player.pos.y + 11.0);
            x.vel = Vec2::ZERO;
            self.burst(pc - vec2(14.0, -6.0), 10, hex(0xc8a070), 40.0, 0.4, 0.0);
        }
        // tareas automáticas: traer cacao y huesos cercanos, morder aturdidos
        if self.xolotl.task == Task::Seguir {
            if let Some(i) = self.nearest_pickup(self.xolotl.center(), 110.0) {
                self.xolotl.task = Task::Traer(i);
                self.xolotl.task_t = 3.0;
            } else if let Some(i) = self.enemies.iter().position(|e| !e.dead && e.stun > 0.0 && e.kind != EK::Boss && (e.center() - self.xolotl.center()).length() < 60.0) {
                self.xolotl.task = Task::Atacar(i);
                self.xolotl.task_t = 1.2;
            }
        }
        // destino según la tarea
        let target = match self.xolotl.task {
            Task::Atacar(i) if self.xolotl.task_t > 0.0 && i < self.enemies.len() && !self.enemies[i].dead => self.enemies[i].center(),
            // `pickups` se compacta cada cuadro: si el índice ya apunta a otra cosa, se olvida la tarea
            Task::Traer(i) if self.xolotl.task_t > 0.0 && i < self.pickups.len() && !self.pickups[i].taken && fetchable(self.pickups[i].kind) => self.pickups[i].pos,
            _ => {
                self.xolotl.task = Task::Seguir;
                // a un lado del jugador; si ese lado es pared, al otro
                let behind = pc + vec2(-facing * 18.0, 0.0);
                if self.level.get((behind.x / TS).floor() as i32, (behind.y / TS).floor() as i32) == SOLID {
                    pc + vec2(facing * 18.0, 0.0)
                } else {
                    behind
                }
            }
        };
        let speed: f32 = if self.xolotl.task == Task::Seguir { 110.0 } else { 150.0 };
        let x = &mut self.xolotl;
        let dx = target.x - x.center().x;
        x.vel.x = if dx.abs() > 4.0 { dx.signum() * speed.min(dx.abs() * 6.0) } else { x.vel.x * 0.7 };
        if dx.abs() > 2.0 {
            x.facing = dx.signum();
        }
        // saltar paredes, huecos o al jugador que está más arriba
        if x.on_ground {
            let ahead = ((x.center().x + x.facing * 9.0) / TS).floor() as i32;
            let feet = ((x.pos.y + SIZE.y - 1.0) / TS).floor() as i32;
            let wall = self.level.get(ahead, feet) == SOLID && dx.abs() > 10.0;
            let below = self.level.get(ahead, feet + 1);
            let gap = below != SOLID && below != PLAT && dx.abs() > 20.0;
            let higher = target.y < x.pos.y - 26.0 && dx.abs() < 60.0;
            if wall || gap || higher {
                x.vel.y = -300.0;
            }
        }
        x.vel.y = (x.vel.y + GRAV * dt).min(380.0);
        let mut pos = x.pos;
        let mut vel = x.vel;
        let (_, g) = move_body(&self.level, &mut pos, &mut vel, SIZE, dt, true);
        let x = &mut self.xolotl;
        x.pos = pos;
        x.vel = vel;
        x.on_ground = g;
        let xc = x.center();
        // recoger: el objeto vuela hacia el jugador
        if let Task::Traer(i) = x.task {
            if i < self.pickups.len() && fetchable(self.pickups[i].kind) && (self.pickups[i].pos - xc).length() < 10.0 {
                let p = &mut self.pickups[i];
                p.pos = pc;
                p.base_y = pc.y;
                p.vy = 0.0;
                p.t = 1.0;
                self.xolotl.task = Task::Seguir;
                self.burst(pc, 8, hex(0xc8a070), 30.0, 0.3, 0.0);
            }
        }
        // morder: mantiene a los enemigos en el aire (malabar)
        if let Task::Atacar(i) = self.xolotl.task {
            if i < self.enemies.len() && !self.enemies[i].dead && self.xolotl.bite_cd <= 0.0 && self.enemies[i].rect().overlaps(&self.xolotl.rect().offset(vec2(-3.0, -6.0))) {
                self.xolotl.bite_cd = 0.5;
                self.xolotl.bite_t = 0.15;
                let dir = self.xolotl.facing;
                let knock = if self.enemies[i].stun > 0.0 { Knock::Juggle } else { Knock::Light };
                self.burst(self.enemies[i].center(), 6, hex(0xffffff), 40.0, 0.2, 0.0);
                self.damage_enemy(i, Hit::new(1 + st.dmg / 2, dir, knock), st);
            }
        }
        if gen_range(0, 40) == 0 && self.xolotl.on_ground && self.xolotl.vel.x.abs() > 20.0 {
            let c = self.xolotl.center();
            self.parts.push(Part { pos: c + vec2(0.0, 4.0), vel: vec2(0.0, -8.0), life: 0.3, max: 0.3, color: hex(0x8a7a6a), size: 1.0, grav: 0.0 });
        }
    }

    fn nearest_pickup(&self, from: Vec2, range: f32) -> Option<usize> {
        self.pickups
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.taken && p.vy == 0.0 && fetchable(p.kind) && (p.pos - from).length() < range)
            .min_by(|a, b| (a.1.pos - from).length().partial_cmp(&(b.1.pos - from).length()).unwrap())
            .map(|(i, _)| i)
    }

    /// Xólotl, guía de los muertos, te devuelve a la vida una vez por nivel.
    pub(crate) fn xolotl_revive(&mut self, max_hp: i32) -> bool {
        if !self.xolotl_active() || !self.xolotl.try_revive() {
            return false;
        }
        self.player.hp = (max_hp / 2).max(1);
        self.player.invuln = 2.0;
        let c = self.player.center();
        self.notice("Xólotl te guía de vuelta desde la muerte", hex(0xc8a070));
        self.xolotl.revived += 1;
        self.burst(c, 40, hex(0xc8a070), 90.0, 1.0, -20.0);
        self.burst(c, 20, hex(0x3ec9a0), 60.0, 0.8, -20.0);
        self.audio.play(Sfx::Altar);
        true
    }

    pub(crate) fn draw_xolotl(&self) {
        if !self.xolotl_active() {
            return;
        }
        let x = &self.xolotl;
        let foot = vec2(x.pos.x + SIZE.x / 2.0, x.pos.y + SIZE.y);
        let frame = if x.bite_t > 0.0 {
            &self.bank.xolotl[5]
        } else if !x.on_ground {
            &self.bank.xolotl[4]
        } else if x.vel.x.abs() > 10.0 {
            &self.bank.xolotl[((x.t * 12.0) as usize) % 4]
        } else {
            &self.bank.xolotl[6]
        };
        frame.draw(foot.x, foot.y + 0.5, x.facing < 0.0, 0.5, Color::new(1.0, 1.0, 1.0, 0.95), false);
        if let Task::Atacar(i) = x.task {
            if i < self.enemies.len() && !self.enemies[i].dead {
                let c = self.enemies[i].center();
                let r = 9.0 + (self.time * 8.0).sin();
                draw_circle_lines(c.x, c.y, r, 0.5, Color::new(0.85, 0.65, 0.4, 0.7));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revives_once_per_level_plus_village_bonus() {
        let mut x = Xolotl::default();
        x.reset_level(0);
        assert!(x.try_revive());
        assert!(!x.try_revive(), "solo una vez por nivel");
        x.reset_level(0);
        assert!(x.try_revive(), "se renueva al bajar de nivel");
        x.reset_level(1);
        assert!(x.try_revive() && x.try_revive(), "el criador de xolos da uno más");
        assert!(!x.try_revive());
    }

    #[test]
    fn only_fetches_cacao_and_bones() {
        assert!(fetchable(PickK::Cacao) && fetchable(PickK::Bones(3)) && fetchable(PickK::Sacred));
        assert!(!fetchable(PickK::Pact) && !fetchable(PickK::Feather));
        assert!(!fetchable(PickK::Boon(crate::boons::God::Ehecatl)));
    }

    #[test]
    fn command_targets_nearest_enemy_in_front() {
        let p = vec2(100.0, 100.0);
        let enemies = [(vec2(40.0, 100.0), true), (vec2(150.0, 100.0), true), (vec2(120.0, 100.0), false), (vec2(400.0, 100.0), true)];
        // mirando a la derecha: el de 150 (el de 120 está muerto, el de 40 queda detrás, el de 400 lejos)
        assert_eq!(pick_target(p, 1.0, &enemies, 170.0), Some(1));
        // mirando a la izquierda: el de 40
        assert_eq!(pick_target(p, -1.0, &enemies, 170.0), Some(0));
        assert_eq!(pick_target(p, 1.0, &[], 170.0), None);
    }
}
