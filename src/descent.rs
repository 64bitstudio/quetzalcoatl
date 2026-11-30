//! El descenso por salas (ticket 003): cargar una sala del generador, despejarla, entregar la recompensa
//! elegida en la puerta anterior y cruzar a la siguiente sala o nivel.

use macroquad::prelude::*;

use crate::art::{hex, VH};
use crate::audio::Sfx;
use crate::game::*;
use crate::level::TS;
use crate::rooms::{self, Exit, Reward, RoomKind, LEVELS, LEVEL_NAMES};

/// Puerta de salida de una sala. Su recompensa se ve antes de cruzarla y se entrega al despejar la sala a la que lleva.
pub struct Door {
    pub pos: Vec2,
    pub reward: Option<Reward>,
    pub exit: Exit,
    pub open: bool,
}

impl Door {
    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x - 8.0, self.pos.y - 24.0, 16.0, 24.0)
    }
}

pub(crate) fn enter_pressed() -> bool {
    is_key_pressed(KeyCode::E)
        || is_key_pressed(KeyCode::Up)
        || is_key_pressed(KeyCode::W)
        || is_key_pressed(KeyCode::Enter)
        || auto::pressed(auto::ENTER)
}

impl Game {
    /// Carga la sala `idx` del nivel `depth`. El jugador conserva vida, energía, equipo y habilidades.
    pub(crate) fn load_room(&mut self, depth: u8, idx: usize, reward: Option<Reward>) {
        let idx = idx.min(rooms::level_rooms(self.run.seed, depth).len() - 1);
        let v = self.run_village();
        use crate::calendar::DayMod;
        let day = self.day_mod();
        let sun = self.sun_mods();
        let opts = rooms::RoomOpts {
            three_doors: v.has(crate::village::Unlock::TresPuertas),
            more_codices: v.has(crate::village::Unlock::MasCodices),
            wind: sun.wind || day == Some(DayMod::Rafagas),
            arrows: day == Some(DayMod::Flechas),
            blades: day == Some(DayMod::Pedernal),
            water: day == Some(DayMod::Crecida),
            floods: sun.floods,
            meteors: sun.meteors,
            extra_spawn: match day {
                Some(DayMod::Jaguares) => Some(crate::level::SpawnKind::Jaguar),
                Some(DayMod::Aguilas) => Some(crate::level::SpawnKind::Eagle),
                _ => None,
            },
        };
        let plan = rooms::build_room(self.run.seed, depth, idx, opts);
        let new_level = depth != self.run.depth;
        self.run.depth = depth;
        self.run.room = idx;
        self.run.rooms = rooms::level_rooms(self.run.seed, depth).len();
        self.run.reward = reward;
        self.run.cleared = false;
        self.run.room_time = 0.0;
        self.run.room_hurt = false;
        self.level = plan.level;
        self.enemies.clear();
        self.projs.clear();
        self.pickups.clear();
        self.altars.clear();
        self.signs.clear();
        self.texts.clear();
        self.pending_hurt.clear();
        self.explosions.clear();
        self.boss_idx = None;
        self.boss_marks.clear();
        self.sacred_left = 0;
        self.trap_started = false;
        self.trap_done = false;
        self.boss_p2 = false;
        self.boss_active = false;
        self.boss_dead = false;
        self.victory_t = 0.0;
        self.amb_done = vec![false; self.level.ambushes.len()];
        self.amb_active = None;
        self.amb_enemies.clear();
        self.amb_backup.clear();
        self.spawn_level_objects();
        self.load_hazards();
        self.doors = plan.doors.iter().map(|d| Door { pos: vec2(d.x, d.y), reward: d.reward, exit: d.exit, open: false }).collect();
        let start = self.level.start;
        let p = &mut self.player;
        p.pos = start;
        p.vel = Vec2::ZERO;
        p.safe = start;
        p.facing = 1.0;
        p.invuln = p.invuln.max(0.8);
        p.attack_t = 0.0;
        p.mv = Move::None;
        p.tornado_t = 0.0;
        p.dash_t = 0.0;
        self.checkpoint = start;
        self.cam = crate::run::clamp_cam(vec2(0.0, self.level.height_px() - VH), 0.0, self.level.width_px(), self.level.height_px());
        self.place_xolotl();
        if new_level {
            let bonus = self.run_village().xolotl_revives() + u32::from(self.day_mod() == Some(crate::calendar::DayMod::Guia));
            self.xolotl.reset_level(bonus);
            let biome = crate::biomes::BIOMES[(depth - 1) as usize].name;
            self.notice(format!("Nivel {depth}: {} · {biome}", LEVEL_NAMES[(depth - 1) as usize]), hex(0xf0dcb0));
        } else {
            let shape = match plan.shape {
                rooms::Shape::Descenso => " · Desciende",
                _ => "",
            };
            self.notice(format!("Sala {}/{}{shape}", idx + 1, self.run.rooms), hex(0xcccccc));
        }
        if plan.kind == RoomKind::Paso {
            self.room_cleared();
        }
    }

    /// La sala quedó libre: se entrega la recompensa y se abren las puertas.
    pub(crate) fn room_cleared(&mut self) {
        if self.run.cleared {
            return;
        }
        self.run.cleared = true;
        for d in self.doors.iter_mut() {
            d.open = true;
        }
        match self.day_mod() {
            Some(crate::calendar::DayMod::Remedio) => {
                let max = self.stats().max_hp;
                self.heal(1, max);
            }
            Some(crate::calendar::DayMod::Travesura) => {
                let c = self.player.center();
                self.pickups.push(Pickup { kind: PickK::Cacao, pos: c - vec2(0.0, 12.0), base_y: c.y, vy: -160.0, t: 0.0, taken: false });
            }
            _ => {}
        }
        if let Some(rw) = self.run.reward.take() {
            // la recompensa aparece al centro de la sala, sobre el piso
            let x = (self.level.w as f32 / 2.0).floor() * TS + TS / 2.0;
            // sobre el piso de las puertas (en los descensos está al fondo)
            let floor = self.doors.first().map(|d| d.pos.y).unwrap_or(9.0 * TS);
            let pos = vec2(x, floor - TS);
            self.grant_reward(rw, pos);
            if self.codices.doubles_reward(self.run.room_time) && !self.doors.is_empty() {
                self.grant_reward(rw, pos + vec2(24.0, 0.0));
                self.notice("Códice del Sol: ¡recompensa doble!", hex(0xffd23f));
            }
        }
        // Códice del Maíz
        let before = self.run.maize;
        self.run.maize = self.codices.maize_bonus(before, self.run.room_hurt);
        if self.run.maize > before {
            self.player.hp += 1;
            self.notice("Códice del Maíz: +1 vida máxima", hex(0xf2c14e));
        }
        if !self.doors.is_empty() {
            self.notice("¡Sala despejada! Elige una puerta (Arriba o E)", hex(0xffd23f));
        }
    }

    fn grant_reward(&mut self, rw: Reward, pos: Vec2) {
        let pop = |kind: PickK, dx: f32| Pickup { kind, pos: pos + vec2(dx, 0.0), base_y: pos.y, vy: -150.0, t: 0.0, taken: false };
        match rw {
            Reward::Pluma => self.pickups.push(pop(PickK::Feather, 0.0)),
            Reward::Curacion => {
                self.pickups.push(pop(PickK::Cacao, -8.0));
                self.pickups.push(pop(PickK::Cacao, 8.0));
            }
            Reward::Huesos => {
                let n = 8 + self.run.depth as u32 * 4;
                self.pickups.push(pop(PickK::Bones(n), 0.0));
            }
            Reward::Bendicion(g) => self.pickups.push(pop(PickK::Boon(g), 0.0)),
            Reward::Pacto => self.pickups.push(pop(PickK::Pact, 0.0)),
            Reward::Codice => {
                let missing = self.codices.missing();
                if missing.is_empty() {
                    self.pickups.push(pop(PickK::Feather, 0.0));
                } else {
                    let c = missing[(self.run.rng.next_u32() as usize) % missing.len()];
                    self.pickups.push(pop(PickK::Codex(c), 0.0));
                }
            }
        }
        self.burst(pos, 24, hex(0xffd23f), 70.0, 0.7, 0.0);
    }

    /// Cruzar una puerta abierta.
    pub(crate) fn update_doors(&mut self) {
        if !self.run.cleared || (self.level.zone.is_none() && !self.run.prologue) {
            return;
        }
        let pr = self.player.rect();
        let Some(i) = self.doors.iter().position(|d| d.open && d.rect().overlaps(&pr)) else { return };
        if !enter_pressed() {
            return;
        }
        let (exit, reward) = (self.doors[i].exit, self.doors[i].reward);
        self.audio.play(Sfx::Altar);
        match exit {
            Exit::Sala => {
                let next = self.run.room + 1;
                self.load_room(self.run.depth, next, reward);
            }
            Exit::Refugio => self.go(crate::flow::Event::FinPrologo),
            Exit::Nivel => {
                let depth = (self.run.depth + 1).min(LEVELS);
                let reward = reward.or(Some(rooms::first_reward(self.run.seed.wrapping_add(depth as u64))));
                self.load_room(depth, 0, reward);
            }
        }
    }

    /// El jefe cayó: en el nivel 9 se gana la partida; antes, se abre el paso al siguiente nivel.
    pub(crate) fn boss_room_done(&mut self) -> bool {
        if self.level.zone.is_some() && self.run.depth < LEVELS {
            self.room_cleared();
            true
        } else {
            false
        }
    }
}
