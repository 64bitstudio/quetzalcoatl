//! La partida en curso: reinicio del mundo, orden del bucle de juego, objetos, cámara, muerte y fin de partida.

use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::art::{hex, VH, VW};
use crate::audio::Sfx;
use crate::flow::Event;
use crate::game::*;
use crate::rng::{mix_seed, Rng};
use crate::items::*;
use crate::level::{self, SpawnKind, PLAT, TS};
use crate::boons::{Build, God};
use crate::rooms::{self, Reward};

/// Estado propio de una partida: su semilla y el RNG reproducible (mapa, recompensas, botín).
pub struct RunState {
    pub seed: u64,
    pub rng: Rng,
    /// Nivel del Mictlán (1–9); 0 = fuera del descenso (nivel lineal de depuración).
    pub depth: u8,
    pub room: usize,
    pub rooms: usize,
    /// Recompensa que se entregará al despejar la sala actual.
    pub reward: Option<Reward>,
    pub cleared: bool,
    pub bones: u32,
    /// Segundos en la sala actual (Códice del Sol).
    pub room_time: f32,
    /// Si el jugador recibió daño en la sala actual (Códice del Maíz).
    pub room_hurt: bool,
    /// Vida máxima extra ganada con el Códice del Maíz.
    pub maize: i32,
    /// Esquiva perfecta pendiente de duplicar la próxima bendición (Códice del Espejo).
    pub mirror: bool,
    /// La partida es el prólogo (tutorial).
    pub prologue: bool,
    /// Sol de dificultad (1–5).
    pub sun: u8,
    /// Partida del Tonalli del día: día juliano y si es el intento oficial.
    pub daily: Option<(i64, bool)>,
}

impl RunState {
    pub fn new(seed: u64) -> RunState {
        RunState {
            seed,
            rng: Rng::new(seed),
            depth: 0,
            room: 0,
            rooms: 0,
            reward: None,
            cleared: false,
            bones: 0,
            room_time: 0.0,
            room_hurt: false,
            maize: 0,
            mirror: false,
            prologue: false,
            sun: 1,
            daily: None,
        }
    }
}

/// Semilla nueva para una partida normal (el Tonalli del día usará una semilla por fecha).
/// `QZ_SEED=<número>` la fija (depuración: reproducir una partida exacta).
pub fn fresh_seed() -> u64 {
    if let Some(s) = std::env::var("QZ_SEED").ok().and_then(|v| v.parse().ok()) {
        return s;
    }
    mix_seed(macroquad::miniquad::date::now().to_bits())
}

/// Lo que se muestra al terminar una partida.
#[derive(Clone, Debug)]
pub struct RunSummary {
    pub victory: bool,
    /// Nivel del Mictlán alcanzado (0 si fue el nivel lineal de depuración).
    pub depth: u8,
    pub place: String,
    pub bones: u32,
    pub time: f32,
    pub kills: u32,
    pub best_combo: u32,
    pub boons: usize,
    pub codices: usize,
    /// Huesos que se conservan para la aldea.
    pub kept: u32,
    pub seed: u64,
    pub sun: u8,
    /// Línea para compartir (solo en el Tonalli del día).
    pub daily_line: Option<String>,
}

impl Game {
    /// Arranca una partida nueva con semilla fresca.
    pub(crate) fn new_run(&mut self) {
        self.reset_world();
        let daily = std::mem::take(&mut self.pending_daily);
        if daily {
            // Tonalli del día: misma semilla y modificador para todos; Sol 1; el primer intento es el oficial
            let jdn = crate::calendar::today_jdn(macroquad::miniquad::date::now());
            let seed = std::env::var("QZ_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or_else(|| crate::calendar::daily_seed(jdn));
            let key = crate::calendar::date_key(jdn);
            let official = crate::meta::RecordDiario::next_is_official(self.save.diario.get(&key));
            if official {
                self.save.diario.entry(key).or_default().start_official();
                self.persist();
            }
            // la partida diaria siempre es Sol 1 (RunState::new): comparable entre jugadores
            self.run = RunState::new(seed);
            self.run.daily = Some((jdn, official));
            // sin mejoras de la aldea: arma y atavíos de Quetzal
            self.equip = self.saved_equip();
        } else {
            self.run = RunState::new(fresh_seed());
            self.run.sun = self.save.sol.clamp(1, crate::calendar::max_sun(self.save.soles_vencidos));
        }
        self.xolotl = crate::xolotl::Xolotl::default();
        self.state = State::Playing;
        self.runs += 1;
        let first = rooms::first_reward(self.run.seed);
        self.load_room(1, 0, Some(first));
    }

    pub(crate) fn make_summary(&self, victory: bool) -> RunSummary {
        RunSummary {
            victory,
            depth: self.run.depth,
            place: if self.run.depth > 0 {
                format!("Nivel {}: {}", self.run.depth, rooms::LEVEL_NAMES[(self.run.depth - 1) as usize])
            } else {
                ZONE_NAMES[self.level.zone_at_tile((self.player.center().x / TS) as i32)].to_string()
            },
            bones: crate::calendar::bones_with_day(self.run.bones, self.day_mod()),
            time: self.play_time,
            kills: self.kills,
            best_combo: self.best_combo.max(self.combo),
            boons: self.build.owned.len(),
            codices: self.codices.owned.len(),
            kept: 0,
            seed: self.run.seed,
            sun: self.run.sun,
            daily_line: self.run.daily.map(|(jdn, official)| {
                let t = crate::calendar::Tonalli::of(jdn);
                crate::calendar::result_line(t, &crate::calendar::date_key(jdn), victory, self.run.depth, self.play_time, self.best_combo.max(self.combo), official)
            }),
        }
    }

    pub(crate) fn reset_world(&mut self) {
        self.reset_world_with(level::build());
    }

    /// Juega el prólogo (tutorial) una vez antes del primer descenso.
    pub(crate) fn start_prologue(&mut self) {
        self.reset_world_with(level::build_prologue());
        self.run = RunState::new(fresh_seed());
        self.run.prologue = true;
        self.run.cleared = true;
        self.state = State::Playing;
        let x = level::PROLOGUE_EXIT_X as f32 * TS + TS / 2.0;
        self.doors = vec![crate::descent::Door { pos: vec2(x, 9.0 * TS), reward: None, exit: crate::rooms::Exit::Refugio, open: true }];
        self.notice("Prólogo: P para saltarlo", hex(0xaaaaaa));
    }

    /// El prólogo ya no se vuelve a pedir.
    pub(crate) fn finish_prologue(&mut self) {
        self.run.prologue = false;
        if self.save.desbloqueos.insert("prologo".to_string()) {
            self.persist();
        }
    }

    /// Arma y atavíos guardados en Tamoanchan.
    pub(crate) fn saved_equip(&self) -> Equip {
        let set = |i: u8| SETS[(i as usize).min(3)];
        let v = self.run_village();
        let w = set(self.save.equipo[0]);
        let h = set(self.save.equipo[1]);
        let c = set(self.save.equipo[2]);
        // lo que la aldea aún no abre vuelve al set de Quetzal
        Equip {
            weapon: if v.weapon_ok(w) { w } else { Set::Quetzal },
            head: if v.outfit_ok(h) { h } else { Set::Quetzal },
            cape: if v.outfit_ok(c) { c } else { Set::Quetzal },
        }
    }

    pub(crate) fn reset_world_with(&mut self, level: crate::level::Level) {
        self.level = level;
        let start = self.level.start;
        self.player = Player::new(start);
        self.equip = self.saved_equip();
        self.build = Build::default();
        self.codices = crate::codex::Codices::default();
        self.choice = None;
        self.enemies.clear();
        self.hazards.clear();
        self.projs.clear();
        self.parts.clear();
        self.pickups.clear();
        self.altars.clear();
        self.texts.clear();
        self.notices.clear();
        self.pending_hurt.clear();
        self.explosions.clear();
        self.checkpoint = start;
        self.boss_idx = None;
        self.boss_marks.clear();
        self.sacred_left = 0;
        self.trap_started = false;
        self.trap_done = false;
        self.boss_p2 = false;
        self.boss_active = false;
        self.boss_dead = false;
        self.victory_t = 0.0;
        self.last_zone = usize::MAX;
        self.kills = 0;
        self.deaths = 0;
        self.play_time = 0.0;
        self.hint_t = 14.0;
        self.combo = 0;
        self.combo_t = 0.0;
        self.best_combo = 0;
        self.rank_pop = None;
        self.slowmo = 0.0;
        self.amb_done = vec![false; self.level.ambushes.len()];
        self.amb_active = None;
        self.amb_enemies.clear();
        self.amb_backup.clear();
        self.doors.clear();
        self.signs.clear();
        self.spawn_level_objects();
        if let Some(a) = self.altars.first_mut() {
            a.lit = true;
        }
        self.cam = clamp_cam(vec2(0.0, self.level.height_px() - VH), 0.0, self.level.width_px(), self.level.height_px());
    }

    /// Crea enemigos, jefe, cofres, altares y objetos a partir de los puntos de aparición del mapa.
    pub(crate) fn spawn_level_objects(&mut self) {
        let spawns = self.level.spawns.clone();
        for s in spawns {
            match s.kind {
                SpawnKind::Boss => {
                    self.boss_idx = Some(self.enemies.len());
                    let mut b = Enemy::new(EK::Boss, s.x, s.y);
                    b.hp = self.boss_kind().hp();
                    b.max_hp = b.hp;
                    self.enemies.push(b);
                }
                SpawnKind::Skeleton | SpawnKind::Bat | SpawnKind::Tzitzimitl | SpawnKind::Jaguar | SpawnKind::Eagle | SpawnKind::Shield | SpawnKind::Archer => {
                    if let Some(e) = spawn_enemy(s.kind, s.x, s.y) {
                        self.enemies.push(e);
                    }
                }
                SpawnKind::Altar => self.altars.push(Altar { pos: vec2(s.x, s.y), lit: false }),
                SpawnKind::Feather => self.pickups.push(Pickup { kind: PickK::Feather, pos: vec2(s.x, s.y - 8.0), base_y: s.y - 8.0, vy: 0.0, t: 1.0, taken: false }),
                SpawnKind::Sign(i) => self.signs.push((vec2(s.x, s.y), i)),
                SpawnKind::Cacao => self.pickups.push(Pickup { kind: PickK::Cacao, pos: vec2(s.x, s.y - 6.0), base_y: s.y - 6.0, vy: 0.0, t: 1.0, taken: false }),
            }
        }
    }

    pub(crate) fn update_play(&mut self, dt: f32) {
        let st = self.stats();
        self.play_time += dt;
        self.hint_t -= dt;
        // hit-stop: congela la acción unos milisegundos al conectar un golpe
        if self.hitstop > 0.0 {
            self.hitstop -= dt;
            self.update_fx(dt * 0.3);
            return;
        }
        // cámara lenta (esquiva perfecta, fin de emboscada)
        let dt = if self.slowmo > 0.0 {
            self.slowmo -= dt;
            dt * 0.35
        } else {
            dt
        };
        self.run.room_time += dt;
        self.update_player(dt, &st);
        self.update_enemies(dt);
        self.update_xolotl(dt, &st);
        self.update_hazards(dt);
        self.update_boss(dt);
        self.update_boss_marks(dt);
        self.update_projs(dt);
        self.combat(dt, &st);
        self.process_explosions(&st);
        self.update_objects(dt, &st);
        self.apply_hurt(&st);
        self.update_combo(dt);
        self.update_ambush(dt);
        self.update_doors();
        self.update_fx(dt);
        self.update_camera(dt);
        self.check_zone();
        if self.victory_t > 0.0 {
            self.victory_t -= dt;
            if self.victory_t <= 0.0 && !self.boss_room_done() {
                self.go(Event::Vencio);
            }
        }
    }

    pub(crate) fn update_objects(&mut self, dt: f32, st: &Stats) {
        let prect = self.player.rect();
        // objetos sueltos
        let mut taken = Vec::new();
        let level = &self.level;
        for pk in self.pickups.iter_mut() {
            if pk.taken {
                continue;
            }
            pk.t += dt;
            if pk.vy != 0.0 {
                pk.vy += GRAV * 0.6 * dt;
                pk.pos.y += pk.vy * dt;
                if pk.vy > 0.0 && (level.solid_at(pk.pos.x, pk.pos.y + 5.0) || level.tile_at(pk.pos.x, pk.pos.y + 5.0) == PLAT) {
                    pk.vy = 0.0;
                    pk.base_y = pk.pos.y;
                }
                if pk.pos.y > level.height_px() {
                    pk.taken = true;
                }
            } else {
                pk.pos.y = pk.base_y + (pk.t * 3.0).sin() * 1.5;
            }
            let r = Rect::new(pk.pos.x - 6.0, pk.pos.y - 6.0, 12.0, 12.0);
            if pk.t > 0.35 && r.overlaps(&prect) {
                pk.taken = true;
                taken.push((pk.kind, pk.pos));
            }
        }
        self.pickups.retain(|p| !p.taken);
        for (kind, pos) in taken {
            match kind {
                PickK::Feather => {
                    if let Some(o) = self.build.upgrade_random(&mut self.run.rng) {
                        let d = crate::boons::def(o.id);
                        self.notice(format!("Pluma de quetzal: {} ahora es {}", d.name, o.rarity.name()), hex(o.rarity.color()));
                    } else {
                        self.run.bones += 10;
                        self.notice("Pluma de quetzal: +10 huesos (aún no tienes bendiciones)", hex(0x3fd68a));
                    }
                    self.audio.play(Sfx::LevelUp);
                    self.burst(pos, 20, hex(0x3fd68a), 60.0, 0.7, 0.0);
                }
                PickK::Codex(c) => {
                    self.codices.add(c);
                    self.notice(c.name(), hex(0xf0dcb0));
                    self.notice(c.rule(), hex(0xcccccc));
                    self.audio.play(Sfx::LevelUp);
                    self.burst(pos, 30, hex(0xf0dcb0), 70.0, 0.8, 0.0);
                }
                PickK::Bones(n) => {
                    let n = n * self.codices.bones_mult();
                    self.run.bones += n;
                    self.ftext(pos - vec2(0.0, 8.0), format!("+{n} huesos"), hex(0xe8e2cc));
                    self.audio.play(Sfx::Pickup);
                    self.burst(pos, 16, hex(0xe8e2cc), 50.0, 0.6, 0.0);
                }
                PickK::Boon(g) => self.open_choice(g),
                PickK::Sacred => self.recover_sacred_bone(pos),
                PickK::Pact => self.open_choice(God::Tezcatlipoca),
                PickK::Cacao if self.codices.cacao_becomes_bones() => {
                    let n = (6 + self.run.depth as u32 * 2) * self.codices.bones_mult();
                    self.run.bones += n;
                    self.ftext(pos - vec2(0.0, 8.0), format!("+{n} huesos"), hex(0xe8e2cc));
                    self.audio.play(Sfx::Pickup);
                }
                PickK::Cacao => {
                    self.heal(2, st.max_hp);
                    self.player.energy = (self.player.energy + 25.0).min(100.0);
                    self.ftext(pos - vec2(0.0, 8.0), "+2", hex(0xd8343a));
                    self.audio.play(Sfx::Pickup);
                }
            }
        }
        // altares
        let mut lit = None;
        for (i, a) in self.altars.iter().enumerate() {
            let r = Rect::new(a.pos.x - 10.0, a.pos.y - 20.0, 20.0, 20.0);
            if r.overlaps(&prect) && self.checkpoint != vec2(a.pos.x - PW / 2.0, a.pos.y - PH) {
                lit = Some(i);
            }
        }
        if let Some(i) = lit {
            let a = &mut self.altars[i];
            a.lit = true;
            let pos = a.pos;
            self.checkpoint = vec2(pos.x - PW / 2.0, pos.y - PH);
            self.heal(st.max_hp, st.max_hp);
            self.player.energy = 100.0;
            self.player.revive_used = false;
            self.notice("Altar encendido: vida restaurada y punto de regreso", hex(0xffb020));
            self.audio.play(Sfx::Altar);
            self.burst(pos - vec2(0.0, 12.0), 24, hex(0xffb020), 50.0, 0.8, -30.0);
        }
        // fuego de altares encendidos
        for a in self.altars.iter() {
            if a.lit && gen_range(0, 2) == 0 {
                self.parts.push(Part {
                    pos: a.pos - vec2(gen_range(-3.0, 3.0), 9.0),
                    vel: vec2(gen_range(-4.0, 4.0), -26.0),
                    life: 0.5,
                    max: 0.5,
                    color: [hex(0xff6a10), hex(0xffd23f), hex(0xff3a10)][gen_range(0, 3)],
                    size: if gen_range(0, 2) == 0 { 2.0 } else { 1.0 },
                    grav: -10.0,
                });
            }
        }
    }

    pub(crate) fn die(&mut self) {
        self.state = State::Dead;
        self.state_t = 0.0;
        self.deaths += 1;
        let c = self.player.center();
        self.burst(c, 40, hex(0x3fd68a), 90.0, 1.0, 80.0);
        self.burst(c, 20, hex(0xd8343a), 70.0, 0.8, 80.0);
    }

    pub(crate) fn update_fx(&mut self, dt: f32) {
        for p in self.parts.iter_mut() {
            p.life -= dt;
            p.vel.y += p.grav * dt;
            p.pos += p.vel * dt;
        }
        self.parts.retain(|p| p.life > 0.0);
        if self.parts.len() > 1500 {
            let n = self.parts.len() - 1500;
            self.parts.drain(0..n);
        }
        for t in self.texts.iter_mut() {
            t.t -= dt;
            t.pos.y -= 18.0 * dt;
        }
        self.texts.retain(|t| t.t > 0.0);
        for n in self.notices.iter_mut() {
            n.t -= dt;
        }
        self.notices.retain(|n| n.t > 0.0);
        self.shake = (self.shake - dt * 20.0).max(0.0);
    }

    pub(crate) fn update_camera(&mut self, dt: f32) {
        let p = &self.player;
        let tx = p.pos.x + PW / 2.0 - VW / 2.0 + p.facing * 28.0;
        let ty = p.pos.y + PH / 2.0 - VH * 0.55;
        let k = 1.0 - (-6.0 * dt).exp();
        self.cam.x += (tx - self.cam.x) * k;
        self.cam.y += (ty - self.cam.y) * k;
        let min_x = if self.boss_active { (self.level.gate_x + 1) as f32 * TS } else { 0.0 };
        if let Some((l, r)) = self.ambush_bounds() {
            let w = r - l;
            let want = if w <= VW { l + w / 2.0 - VW / 2.0 } else { self.cam.x.clamp(l, r - VW) };
            self.cam.x += (want - self.cam.x) * k;
        }
        self.cam = clamp_cam(self.cam, min_x, self.level.width_px(), self.level.height_px());

        // entrada a la arena del jefe
        if !self.boss_active && !self.boss_dead && p.pos.x > self.level.arena_x as f32 * TS + 8.0 {
            self.boss_active = true;
            self.level.set_gate(true);
            if let Some(bi) = self.boss_idx {
                let e = &mut self.enemies[bi];
                e.awake = true;
                e.state = 0;
                e.timer = 2.0;
            }
            self.audio.play(Sfx::Roar);
            self.shake = 6.0;
            let title = self.boss_kind().title();
            self.notice(title, hex(0xffd23f));
        }
    }

    pub(crate) fn check_zone(&mut self) {
        if self.level.zone.is_some() {
            return; // en las salas del descenso el aviso es por nivel (load_room)
        }
        let z = self.level.zone_at_tile((self.player.center().x / TS) as i32);
        if z != self.last_zone {
            self.last_zone = z;
            self.notice(ZONE_NAMES[z], hex(0xf0dcb0));
        }
    }
}

/// Limita la cámara al mapa. Si la sala es más angosta que la vista se centra; si es más baja,
/// se alinea al piso y lo que sobra queda arriba (fondo), nunca bajo el suelo (ticket 015).
pub fn clamp_cam(cam: Vec2, min_x: f32, level_w: f32, level_h: f32) -> Vec2 {
    let x = if level_w - min_x <= VW { min_x + (level_w - min_x - VW) / 2.0 } else { cam.x.clamp(min_x, level_w - VW) };
    let y = if level_h <= VH { level_h - VH } else { cam.y.clamp(0.0, level_h - VH) };
    vec2(x, y)
}

#[cfg(test)]
mod cam_tests {
    use super::*;

    #[test]
    fn camera_never_shows_below_the_floor_or_past_the_walls() {
        // sala grande: se respeta el rango normal
        let c = clamp_cam(vec2(-50.0, 999.0), 0.0, 1000.0, 400.0);
        assert_eq!(c, vec2(0.0, 400.0 - VH));
        let c = clamp_cam(vec2(5000.0, -9.0), 0.0, 1000.0, 400.0);
        assert_eq!(c, vec2(1000.0 - VW, 0.0));
        // sala más baja que la vista (12 tiles = 192 px): se alinea al piso
        let c = clamp_cam(vec2(30.0, -40.0), 0.0, 1000.0, 192.0);
        assert_eq!(c.y + VH, 192.0, "el borde inferior de la vista coincide con el fondo de la sala");
        // sala más angosta que la vista: se centra
        let c = clamp_cam(vec2(70.0, 0.0), 0.0, 300.0, 400.0);
        assert!((c.x + VW / 2.0 - 150.0).abs() < 1e-3);
        // arena del jefe con min_x: nunca a la izquierda de la puerta
        let c = clamp_cam(vec2(0.0, 0.0), 200.0, 2000.0, 400.0);
        assert_eq!(c.x, 200.0);
    }
}
