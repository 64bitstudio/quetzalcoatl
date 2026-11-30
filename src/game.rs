//! Estado del juego, física, combate, IA y render del mundo.

use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::boons::{Build, God, StatMods};
use crate::meta;
use crate::flow::{transition, Event, Scene};
use crate::run::{fresh_seed, RunState, RunSummary};
use crate::art::{RH, RW};
use crate::scenery::Scenery;
use crate::sprites::Bank;
use crate::audio::Audio;
use crate::items::*;
use crate::level::{self, Level, SpawnKind, PLAT, SOLID, TS};
use crate::boons::Ability;

pub const GRAV: f32 = 900.0;
pub const PW: f32 = 8.0;
pub const PH: f32 = 20.0;
pub(crate) const JUMP_V: f32 = 305.0;
pub(crate) const ZONE_NAMES: [&str; 4] = ["La Selva de Tamoanchan", "El Templo de la Serpiente", "Mictlán, el inframundo", "La Arena de Obsidiana"];

// ---------------------------------------------------------------- entrada

/// Teclas virtuales del piloto automático de depuración (QZ_AUTO=1).
pub mod auto {
    use std::cell::Cell;
    pub const LEFT: u32 = 1;
    pub const RIGHT: u32 = 2;
    pub const DOWN: u32 = 4;
    pub const JUMP: u32 = 8;
    pub const ATK: u32 = 16;
    pub const DASH: u32 = 32;
    pub const FRENZY: u32 = 64;
    pub const ENTER: u32 = 128;
    pub const XOLOTL: u32 = 256;
    thread_local! {
        pub static DOWN_MASK: Cell<u32> = const { Cell::new(0) };
        pub static PRESS_MASK: Cell<u32> = const { Cell::new(0) };
    }
    pub fn down(b: u32) -> bool {
        DOWN_MASK.with(|m| m.get() & b != 0)
    }
    pub fn pressed(b: u32) -> bool {
        PRESS_MASK.with(|m| m.get() & b != 0)
    }
    pub fn set(down: u32, pressed: u32) {
        DOWN_MASK.with(|m| m.set(down));
        PRESS_MASK.with(|m| m.set(pressed));
    }
}

pub fn key_left() -> bool {
    is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) || auto::down(auto::LEFT)
}
pub fn key_right() -> bool {
    is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) || auto::down(auto::RIGHT)
}
pub fn key_down() -> bool {
    is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) || auto::down(auto::DOWN)
}
pub fn jump_pressed() -> bool {
    is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) || auto::pressed(auto::JUMP)
}
pub fn jump_down() -> bool {
    is_key_down(KeyCode::Space) || is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) || auto::down(auto::JUMP)
}
pub(crate) fn attack_pressed() -> bool {
    is_key_pressed(KeyCode::Z) || is_key_pressed(KeyCode::J) || auto::pressed(auto::ATK)
}
pub(crate) fn shoot_pressed() -> bool {
    is_key_pressed(KeyCode::X) || is_key_pressed(KeyCode::K)
}
pub(crate) fn dash_pressed() -> bool {
    is_key_pressed(KeyCode::C) || is_key_pressed(KeyCode::L) || is_key_pressed(KeyCode::LeftShift) || auto::pressed(auto::DASH)
}
pub(crate) fn ult_pressed() -> bool {
    is_key_pressed(KeyCode::V) || is_key_pressed(KeyCode::U)
}
pub(crate) fn ult2_pressed() -> bool {
    is_key_pressed(KeyCode::B) || is_key_pressed(KeyCode::I)
}
pub fn confirm_pressed() -> bool {
    is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Z) || auto::pressed(auto::ATK)
}

pub(crate) fn approach(v: f32, target: f32, amount: f32) -> f32 {
    if v < target {
        (v + amount).min(target)
    } else {
        (v - amount).max(target)
    }
}

pub(crate) fn circle_rect(c: Vec2, r: f32, rect: Rect) -> bool {
    let px = c.x.clamp(rect.x, rect.x + rect.w);
    let py = c.y.clamp(rect.y, rect.y + rect.h);
    (c - vec2(px, py)).length_squared() <= r * r
}

/// Mueve un cuerpo AABB contra el mapa. Devuelve (choque_x, en_suelo).
pub fn move_body(level: &Level, pos: &mut Vec2, vel: &mut Vec2, size: Vec2, dt: f32, oneway: bool) -> (bool, bool) {
    let mut hit_x = false;
    pos.x += vel.x * dt;
    let y0 = (pos.y / TS).floor() as i32;
    let y1 = ((pos.y + size.y - 0.001) / TS).floor() as i32;
    if vel.x > 0.0 {
        let tx = ((pos.x + size.x - 0.001) / TS).floor() as i32;
        if (y0..=y1).any(|ty| level.get(tx, ty) == SOLID) {
            pos.x = tx as f32 * TS - size.x;
            vel.x = 0.0;
            hit_x = true;
        }
    } else if vel.x < 0.0 {
        let tx = (pos.x / TS).floor() as i32;
        if (y0..=y1).any(|ty| level.get(tx, ty) == SOLID) {
            pos.x = (tx + 1) as f32 * TS;
            vel.x = 0.0;
            hit_x = true;
        }
    }
    let prev_bottom = pos.y + size.y;
    pos.y += vel.y * dt;
    let mut ground = false;
    let x0 = (pos.x / TS).floor() as i32;
    let x1 = ((pos.x + size.x - 0.001) / TS).floor() as i32;
    if vel.y > 0.0 {
        let ty = ((pos.y + size.y - 0.001) / TS).floor() as i32;
        let top = ty as f32 * TS;
        if (x0..=x1).any(|tx| {
            let t = level.get(tx, ty);
            t == SOLID || (oneway && t == PLAT && prev_bottom <= top + 0.5)
        }) {
            pos.y = top - size.y;
            vel.y = 0.0;
            ground = true;
        }
    } else if vel.y < 0.0 {
        let ty = (pos.y / TS).floor() as i32;
        if (x0..=x1).any(|tx| level.get(tx, ty) == SOLID) {
            pos.y = (ty + 1) as f32 * TS;
            vel.y = 0.0;
        }
    }
    (hit_x, ground)
}

// ---------------------------------------------------------------- tipos

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// Sub-escena dentro de una partida (la escena general vive en `flow::Scene`).
pub enum State {
    Playing,
    Menu,
    Dead,
    /// Eligiendo una bendición o pacto (el juego se pausa).
    Choice,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EK {
    Skeleton,
    Bat,
    Tzitzimitl,
    Jaguar,
    Eagle,
    Shield,
    Archer,
    Boss,
}

/// Movimiento de ataque en curso del jugador.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Move {
    None,
    G1,
    G2,
    G3,
    Launch,
    Air,
    Slam,
}

pub struct Enemy {
    pub kind: EK,
    pub pos: Vec2,
    pub vel: Vec2,
    pub size: Vec2,
    pub hp: i32,
    pub max_hp: i32,
    pub facing: f32,
    pub t: f32,
    pub state: u8,
    pub timer: f32,
    pub flash: f32,
    pub burn: f32,
    pub burn_tick: f32,
    pub last_swing: u32,
    pub home: Vec2,
    pub awake: bool,
    pub cd: f32,
    pub dead: bool,
    /// Tiempo desde que murió (animación de muerte, ticket 023).
    pub dead_t: f32,
    pub stun: f32,
    pub on_ground: bool,
    pub tornado_tick: f32,
    pub summoned: bool,
    /// Mojado por Diluvio: los rayos le hacen más daño.
    pub wet: f32,
    pub atk_box: Option<Rect>,
    pub atk_hit: bool,
    pub shield_hp: i32,
    pub spawn_t: f32,
    pub amb: bool,
    pub last_dash: u32,
    pub volleys: u8,
}

impl Enemy {
    pub(crate) fn new(kind: EK, x: f32, y: f32) -> Enemy {
        let (size, hp) = match kind {
            EK::Skeleton => (vec2(8.0, 15.0), 6),
            EK::Bat => (vec2(10.0, 6.0), 3),
            EK::Tzitzimitl => (vec2(12.0, 16.0), 8),
            EK::Jaguar => (vec2(10.0, 18.0), 9),
            EK::Eagle => (vec2(10.0, 18.0), 6),
            EK::Shield => (vec2(9.0, 15.0), 9),
            EK::Archer => (vec2(8.0, 15.0), 5),
            EK::Boss => (vec2(28.0, 52.0), 200),
        };
        let pos = match kind {
            EK::Bat | EK::Eagle => vec2(x - size.x / 2.0, y - TS),
            _ => vec2(x - size.x / 2.0, y - size.y),
        };
        Enemy {
            kind,
            pos,
            vel: Vec2::ZERO,
            size,
            hp,
            max_hp: hp,
            facing: -1.0,
            t: gen_range(0.0, 6.0),
            state: 0,
            timer: 0.0,
            flash: 0.0,
            burn: 0.0,
            burn_tick: 0.0,
            last_swing: 0,
            home: pos,
            awake: false,
            cd: gen_range(0.5, 1.5),
            dead: false,
            dead_t: 0.0,
            stun: 0.0,
            on_ground: false,
            tornado_tick: 0.0,
            summoned: false,
            wet: 0.0,
            atk_box: None,
            atk_hit: false,
            shield_hp: if kind == EK::Shield { 5 } else { 0 },
            spawn_t: 0.0,
            amb: false,
            last_dash: 0,
            volleys: 0,
        }
    }
    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, self.size.x, self.size.y)
    }
    pub fn center(&self) -> Vec2 {
        self.pos + self.size * 0.5
    }
    pub(crate) fn xp(&self) -> i32 {
        match self.kind {
            EK::Skeleton => 4,
            EK::Bat => 2,
            EK::Tzitzimitl => 6,
            EK::Jaguar => 6,
            EK::Eagle => 5,
            EK::Shield => 7,
            EK::Archer => 5,
            EK::Boss => 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PK {
    Wind,
    Fire,
    Skull,
    Shard,
    Wave,
    Rain,
    Arrow,
}

pub struct Proj {
    pub kind: PK,
    pub pos: Vec2,
    pub vel: Vec2,
    pub r: f32,
    pub dmg: i32,
    pub life: f32,
    pub friendly: bool,
    pub pierce: bool,
    pub burn: bool,
    pub hits: Vec<usize>,
    pub t: f32,
    pub dead: bool,
}

impl Proj {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(kind: PK, pos: Vec2, vel: Vec2, r: f32, dmg: i32, life: f32, friendly: bool, pierce: bool, burn: bool) -> Proj {
        Proj { kind, pos, vel, r, dmg, life, friendly, pierce, burn, hits: Vec::new(), t: 0.0, dead: false }
    }
}

pub struct Part {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max: f32,
    pub color: Color,
    pub size: f32,
    pub grav: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PickK {
    /// Pluma de quetzal: mejora la rareza de una bendición.
    Feather,
    Cacao,
    Bones(u32),
    Boon(God),
    Pact,
    Codex(crate::codex::CodexId),
    /// Hueso sagrado de la humanidad (trampa de Mictlantecuhtli).
    Sacred,
}

pub struct Pickup {
    pub kind: PickK,
    pub pos: Vec2,
    pub base_y: f32,
    pub vy: f32,
    pub t: f32,
    pub taken: bool,
}

pub struct Altar {
    pub pos: Vec2,
    pub lit: bool,
}

pub struct FText {
    pub pos: Vec2,
    pub text: String,
    pub color: Color,
    pub t: f32,
}

pub struct Notice {
    pub text: String,
    pub color: Color,
    pub t: f32,
}

pub struct Player {
    pub pos: Vec2,
    pub vel: Vec2,
    pub facing: f32,
    pub on_ground: bool,
    pub coyote: f32,
    pub jump_buf: f32,
    pub air_jumps: i32,
    pub hp: i32,
    pub energy: f32,
    pub invuln: f32,
    pub attack_t: f32,
    pub attack_cd: f32,
    pub swing: u32,
    pub dash_t: f32,
    pub dash_cd: f32,
    pub anim: f32,
    pub shield_t: f32,
    pub tornado_t: f32,
    pub drop_t: f32,
    pub revive_used: bool,
    pub safe: Vec2,
    pub shoot_cd: f32,
    pub ult_cd: f32,
    pub hurt_flash: f32,
    pub gliding: bool,
    pub mv: Move,
    pub attack_dur: f32,
    pub chain: u8,
    pub chain_t: f32,
    pub air_hits: u8,
    pub atk_buf: f32,
    pub dash_age: f32,
    pub air_dash: bool,
    pub dash_id: u32,
    pub counter_t: f32,
    pub crit_next: bool,
    /// Multiplicador del contraataque tras una esquiva perfecta (2, o 3 con Esquiva divina).
    pub counter_mult: i32,
    pub frenzy: f32,
    pub frenzy_t: f32,
}

impl Player {
    pub(crate) fn new(pos: Vec2) -> Player {
        Player {
            pos,
            vel: Vec2::ZERO,
            facing: 1.0,
            on_ground: false,
            coyote: 0.0,
            jump_buf: 0.0,
            air_jumps: 0,
            hp: 5,
            energy: 100.0,
            invuln: 0.0,
            attack_t: 0.0,
            attack_cd: 0.0,
            swing: 0,
            dash_t: 0.0,
            dash_cd: 0.0,
            anim: 0.0,
            shield_t: 0.0,
            tornado_t: 0.0,
            drop_t: 0.0,
            revive_used: false,
            safe: pos,
            shoot_cd: 0.0,
            ult_cd: 0.0,
            hurt_flash: 0.0,
            gliding: false,
            mv: Move::None,
            attack_dur: 0.2,
            chain: 0,
            chain_t: 0.0,
            air_hits: 0,
            atk_buf: 0.0,
            dash_age: 1.0,
            air_dash: true,
            dash_id: 0,
            counter_t: 0.0,
            crit_next: false,
            counter_mult: 2,
            frenzy: 0.0,
            frenzy_t: 0.0,
        }
    }
    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, PW, PH)
    }
    pub fn center(&self) -> Vec2 {
        self.pos + vec2(PW / 2.0, PH / 2.0)
    }
}

/// Estadísticas derivadas de equipo + habilidades + bonos de set (la "build").
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub max_hp: i32,
    pub dmg: i32,
    pub speed: f32,
    pub regen: f32,
    pub air_jumps: i32,
    pub burn_mult: i32,
    pub melee_dmg: i32,
    pub melee_range: f32,
    pub melee_burn: bool,
    pub shield: bool,
    pub shield_cd: f32,
    pub fire_cost: f32,
    pub fire_dmg: i32,
    pub dash_cd: f32,
    pub lifesteal: f32,
    pub crit: f32,
}

/// Estadísticas de la build: el arma sagrada elegida + bendiciones de la partida.
/// Cabeza y capa son solo cosméticas (decisión P1 de la definición).
pub fn compute_stats(eq: &Equip, m: &StatMods) -> Stats {
    let mut s = Stats {
        max_hp: 5,
        dmg: 0,
        speed: 1.0,
        regen: 14.0,
        air_jumps: 0,
        burn_mult: 1,
        melee_dmg: 3,
        melee_range: 20.0,
        melee_burn: false,
        shield: false,
        shield_cd: 8.0,
        fire_cost: 20.0,
        fire_dmg: 3,
        dash_cd: 0.45,
        lifesteal: 0.0,
        crit: 0.0,
    };
    match eq.weapon {
        Set::Quetzal => {
            s.melee_dmg = 3;
            s.melee_range = 20.0;
        }
        Set::Viento => {
            s.melee_dmg = 1;
            s.melee_range = 16.0;
        }
        Set::Fuego => {
            s.melee_dmg = 2;
            s.melee_range = 22.0;
            s.melee_burn = true;
        }
        Set::Jade => {
            s.melee_dmg = 3;
            s.melee_range = 32.0;
            s.lifesteal = 0.15;
        }
    }
    // bendiciones de la partida
    s.max_hp = (s.max_hp + m.max_hp_add).max(1);
    s.speed += m.speed_add;
    s.dash_cd *= m.dash_cd_mult;
    s.air_jumps += m.air_jumps;
    s.burn_mult += m.burn_mult_add;
    s.crit = m.crit;
    s.melee_burn |= m.melee_burn;
    s.shield |= m.shield;
    s.melee_dmg += s.dmg + m.melee_flat;
    s.fire_dmg += s.dmg + m.fire_flat;
    s.melee_dmg = (s.melee_dmg as f32 * m.dmg_mult).round() as i32;
    s.fire_dmg = (s.fire_dmg as f32 * m.dmg_mult).round() as i32;
    s
}

pub struct Game {
    /// El próximo descenso es el Tonalli del día.
    pub pending_daily: bool,
    pub boss_marks: Vec<crate::boss::Mark>,
    /// Trampa de Mictlantecuhtli: huesos sagrados por recuperar, si ya saltó y si ya se recuperaron.
    pub sacred_left: u32,
    pub trap_started: bool,
    pub trap_done: bool,
    /// Tezcatlipoca ya se volvió Itztlacoliuhqui.
    pub boss_p2: bool,
    pub hazards: Vec<crate::hazards::Hazard>,
    pub xolotl: crate::xolotl::Xolotl,
    pub refuge: crate::refuge::RefugeUi,
    /// Fila elegida en el selector de atavíos de Tamoanchan.
    pub outfit_sel: usize,
    /// Letreros del prólogo: posición e índice de texto.
    pub signs: Vec<(Vec2, u8)>,
    pub codices: crate::codex::Codices,
    pub build: Build,
    pub choice: Option<crate::choice::Choice>,
    pub doors: Vec<crate::descent::Door>,
    pub save: meta::SaveData,
    pub save_path: std::path::PathBuf,
    pub save_msg: Option<String>,
    pub scene: Scene,
    pub run: RunState,
    pub summary: Option<RunSummary>,
    pub runs: u32,
    pub state: State,
    pub state_t: f32,
    pub level: Level,
    pub scenery: Scenery,
    pub bank: Bank,
    pub hitstop: f32,
    pub audio: Audio,
    pub rt: RenderTarget,
    /// Mapa de luz con color (ticket 017).
    pub light: crate::light::LightMap,
    /// Terreno horneado de la sala actual (ticket 018).
    pub terrain: Option<crate::terrain::Terrain>,
    pub player: Player,
    pub equip: Equip,
    pub enemies: Vec<Enemy>,
    pub projs: Vec<Proj>,
    pub parts: Vec<Part>,
    pub pickups: Vec<Pickup>,
    pub altars: Vec<Altar>,
    pub texts: Vec<FText>,
    pub notices: Vec<Notice>,
    pub pending_hurt: Vec<(i32, f32)>,
    pub explosions: Vec<(Vec2, i32)>,
    pub cam: Vec2,
    pub shake: f32,
    pub time: f32,
    pub checkpoint: Vec2,
    pub boss_idx: Option<usize>,
    pub boss_active: bool,
    pub boss_dead: bool,
    pub victory_t: f32,
    pub last_zone: usize,
    pub kills: u32,
    pub deaths: u32,
    pub play_time: f32,
    pub hint_t: f32,
    pub quit: bool,
    pub combo: u32,
    pub combo_t: f32,
    pub best_combo: u32,
    pub combo_pop: f32,
    pub rank_pop: Option<(String, Color, f32)>,
    pub frenzy_ready_note: f32,
    pub slowmo: f32,
    pub dodge_event: bool,
    pub perfect_cd: f32,
    pub amb_done: Vec<bool>,
    pub amb_active: Option<usize>,
    pub amb_wave: usize,
    pub amb_t: f32,
    pub amb_enemies: Vec<usize>,
    pub amb_backup: Vec<(usize, usize, u8)>,
}

/// Crea el enemigo correspondiente a un punto de aparición (None si no es enemigo).
pub fn spawn_enemy(kind: SpawnKind, x: f32, y: f32) -> Option<Enemy> {
    let k = match kind {
        SpawnKind::Skeleton => EK::Skeleton,
        SpawnKind::Bat => EK::Bat,
        SpawnKind::Tzitzimitl => EK::Tzitzimitl,
        SpawnKind::Jaguar => EK::Jaguar,
        SpawnKind::Eagle => EK::Eagle,
        SpawnKind::Shield => EK::Shield,
        SpawnKind::Archer => EK::Archer,
        SpawnKind::Boss => EK::Boss,
        _ => return None,
    };
    Some(Enemy::new(k, x, y))
}

impl Game {
    pub async fn new() -> Game {
        let rt = render_target(RW, RH);
        rt.texture.set_filter(FilterMode::Nearest);
        let level = level::build();
        let start = level.start;
        let save_path = meta::default_path();
        let (save, status) = meta::load(&save_path);
        let save_msg = match status {
            meta::LoadStatus::Recovered { backup, reason } => {
                eprintln!("[guardado] {reason}; respaldo en {}", backup.display());
                Some(format!(
                    "No se pudo leer tu progreso guardado. Se respaldó como {} y empezaste uno nuevo.",
                    backup.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default()
                ))
            }
            _ => None,
        };
        let mut audio = Audio::new().await;
        audio.muted = save.opciones.silencio;
        let mut g = Game {
            save,
            save_path,
            save_msg,
            doors: Vec::new(),
            signs: Vec::new(),
            outfit_sel: 0,
            refuge: crate::refuge::RefugeUi::default(),
            xolotl: crate::xolotl::Xolotl::default(),
            hazards: Vec::new(),
            pending_daily: false,
            boss_marks: Vec::new(),
            sacred_left: 0,
            trap_started: false,
            trap_done: false,
            boss_p2: false,
            build: Build::default(),
            codices: crate::codex::Codices::default(),
            choice: None,
            state: State::Playing,
            scene: Scene::Titulo,
            run: RunState::new(fresh_seed()),
            summary: None,
            runs: 0,
            state_t: 0.0,
            level,
            scenery: Scenery::new(),
            bank: Bank::new(),
            hitstop: 0.0,
            audio,
            rt,
            light: crate::light::LightMap::new(),
            terrain: None,
            player: Player::new(start),
            equip: Equip::default(),
            enemies: Vec::new(),
            projs: Vec::new(),
            parts: Vec::new(),
            pickups: Vec::new(),
            altars: Vec::new(),
            texts: Vec::new(),
            notices: Vec::new(),
            pending_hurt: Vec::new(),
            explosions: Vec::new(),
            cam: Vec2::ZERO,
            shake: 0.0,
            time: 0.0,
            checkpoint: start,
            boss_idx: None,
            boss_active: false,
            boss_dead: false,
            victory_t: 0.0,
            last_zone: usize::MAX,
            kills: 0,
            deaths: 0,
            play_time: 0.0,
            hint_t: 14.0,
            quit: false,
            combo: 0,
            combo_t: 0.0,
            best_combo: 0,
            combo_pop: 0.0,
            rank_pop: None,
            frenzy_ready_note: 0.0,
            slowmo: 0.0,
            dodge_event: false,
            perfect_cd: 0.0,
            amb_done: Vec::new(),
            amb_active: None,
            amb_wave: 0,
            amb_t: 0.0,
            amb_enemies: Vec::new(),
            amb_backup: Vec::new(),
        };
        g.reset_world();
        g
    }

    pub fn stats(&self) -> Stats {
        let mut s = compute_stats(&self.equip, &self.build.stat_mods(self.run.depth));
        s.max_hp += self.run.maize; // Códice del Maíz
        s.max_hp += self.run_village().vida_extra(); // Ticitl, la curandera (tope +1)
        use crate::calendar::DayMod;
        match self.day_mod() {
            Some(DayMod::Hogar) => s.max_hp += 1,
            Some(DayMod::Muerte) => s.max_hp = (s.max_hp - 1).max(1),
            Some(DayMod::Veloz) => s.speed *= 1.15,
            Some(DayMod::Brinco) => s.air_jumps += 1,
            Some(DayMod::Escurridizo) => s.dash_cd *= 0.7,
            _ => {}
        }
        s
    }

    /// Modificador del signo del día (solo en el Tonalli del día).
    pub fn day_mod(&self) -> Option<crate::calendar::DayMod> {
        self.run.daily.map(|(jdn, _)| crate::calendar::Tonalli::of(jdn).day_mod())
    }

    /// Modificadores acumulados del Sol de la partida.
    pub fn sun_mods(&self) -> crate::calendar::SunMods {
        crate::calendar::sun_mods(self.run.sun)
    }

    /// Cuánto llena el frenesí (bendiciones × Ollin).
    pub fn frenzy_gain(&self) -> f32 {
        let day = if self.day_mod() == Some(crate::calendar::DayMod::Movimiento) { 2.0 } else { 1.0 };
        self.build.frenzy_gain() * day
    }

    /// Habilidad concedida por una bendición de la partida.
    pub fn power(&self, a: Ability) -> bool {
        self.build.grants(a)
    }

    /// Cura respetando las maldiciones (Noche sin luna). Devuelve si curó.
    pub fn heal(&mut self, n: i32, max_hp: i32) -> bool {
        let n = self.codices.heal_amount(n, gen_range(0.0, 1.0)); // Códice del Jaguar
        if n <= 0 || self.player.hp >= max_hp || !self.build.can_heal(self.run.depth) {
            return false;
        }
        self.player.hp = (self.player.hp + n).min(max_hp);
        true
    }

    pub fn notice(&mut self, text: impl Into<String>, color: Color) {
        self.notices.push(Notice { text: text.into(), color, t: 3.5 });
        if self.notices.len() > 4 {
            self.notices.remove(0);
        }
    }

    pub(crate) fn ftext(&mut self, pos: Vec2, text: impl Into<String>, color: Color) {
        self.texts.push(FText { pos, text: text.into(), color, t: 0.9 });
    }

    pub fn burst(&mut self, pos: Vec2, n: usize, color: Color, speed: f32, life: f32, grav: f32) {
        for _ in 0..n {
            let a = gen_range(0.0, std::f32::consts::TAU);
            let s = gen_range(speed * 0.3, speed);
            self.parts.push(Part {
                pos,
                vel: vec2(a.cos() * s, a.sin() * s),
                life: gen_range(life * 0.5, life),
                max: life,
                color,
                size: if gen_range(0, 3) == 0 { 2.0 } else { 1.0 },
                grav,
            });
        }
    }


    // ------------------------------------------------------------ update

    /// Aplica un evento de la máquina de estados de alto nivel y sus efectos.
    pub fn go(&mut self, e: Event) {
        let Some(next) = transition(self.scene, e) else { return };
        match next {
            Scene::Partida if e == Event::Prologo => self.start_prologue(),
            Scene::Partida => {
                self.save_msg = None;
                self.new_run();
            }
            Scene::Tamoanchan if e == Event::FinPrologo => self.finish_prologue(),
            Scene::Resumen => {
                if self.run.prologue {
                    self.finish_prologue();
                }
                let mut s = self.make_summary(e == Event::Vencio);
                s.kept = crate::village::bones_kept(s.bones, s.victory);
                self.record_run(&s);
                self.summary = Some(s);
            }
            Scene::Tamoanchan => self.refuge = crate::refuge::RefugeUi::default(),
            _ => {}
        }
        // volver al refugio guarda el progreso
        if next == Scene::Tamoanchan && self.scene == Scene::Resumen {
            self.persist();
        }
        self.scene = next;
        self.state_t = 0.0;
    }

    /// Escribe el progreso a disco. Si falla, se le avisa al jugador (no se ignora en silencio).
    pub fn persist(&mut self) {
        self.save.opciones.silencio = self.audio.muted;
        if let Err(e) = meta::save(&self.save_path, &self.save) {
            eprintln!("[guardado] no se pudo guardar en {}: {e}", self.save_path.display());
            self.save_msg = Some(format!("No se pudo guardar tu progreso ({e})."));
        }
    }

    /// Suma la partida terminada a las estadísticas permanentes.
    pub(crate) fn record_run(&mut self, s: &RunSummary) {
        if std::env::var_os("QZ_RUNLOG").is_some() {
            // depuración (ticket 013): una línea por partida para medir duración y hasta dónde llega el piloto
            eprintln!(
                "[partida] victoria={} nivel={} tiempo={:.0}s bajas={} combo={} huesos={} sol={} xolotl_revivio={}",
                s.victory, s.depth, s.time, s.kills, s.best_combo, s.kept, s.sun, self.xolotl.revived
            );
        }
        let st = &mut self.save.estadisticas;
        st.partidas += 1;
        if s.victory {
            st.victorias += 1;
        } else {
            st.muertes += 1;
        }
        st.mejor_combo = st.mejor_combo.max(s.best_combo);
        st.bajas_totales += s.kills;
        st.zona_max = st.zona_max.max(s.depth);
        st.codices += s.codices as u32;
        if s.victory {
            self.save.soles_vencidos = self.save.soles_vencidos.max(s.sun);
        }
        // Tonalli del día: el primer intento es el oficial; los demás cuentan como práctica
        if let Some((jdn, official)) = self.run.daily {
            let reached = if s.victory { 10 } else { s.depth };
            self.save.diario.entry(crate::calendar::date_key(jdn)).or_default().apply(official, reached, s.time as u32, s.best_combo);
        }
        // huesos que sobreviven a la partida (la mitad al caer)
        self.save.huesos += s.kept;
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.state_t += dt;
        if is_key_pressed(KeyCode::M) {
            self.audio.toggle_mute();
        }
        match self.scene {
            Scene::Titulo => {
                if confirm_pressed() {
                    self.audio.start_music();
                    let ev = if self.save.desbloqueos.contains("prologo") { Event::Comenzar } else { Event::Prologo };
                    self.go(ev);
                } else if is_key_pressed(KeyCode::Escape) {
                    self.quit = true;
                }
            }
            Scene::Tamoanchan => {
                self.update_fx(dt);
                self.update_refuge();
            }
            Scene::Resumen => {
                if is_key_pressed(KeyCode::C) {
                    if let Some(line) = self.summary.as_ref().and_then(|s| s.daily_line.clone()) {
                        macroquad::miniquad::window::clipboard_set(&line);
                        println!("{line}");
                        self.notice("Resultado copiado", crate::art::hex(0xffd23f));
                    }
                }
                if self.state_t > 1.0 && confirm_pressed() {
                    self.go(Event::Continuar);
                }
            }
            Scene::Partida => {
                if self.run.prologue && is_key_pressed(KeyCode::P) {
                    self.go(Event::FinPrologo);
                } else {
                    self.update_run(dt);
                }
            }
        }
    }

    fn update_run(&mut self, dt: f32) {
        match self.state {
            State::Playing => {
                if is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::Escape) {
                    self.state = State::Menu;
                    self.state_t = 0.0;
                } else {
                    self.update_play(dt);
                }
            }
            State::Menu => self.update_menu(),
            State::Choice => self.update_choice(dt),
            State::Dead => {
                self.update_fx(dt);
                if self.state_t > 2.2 {
                    self.go(Event::Murio);
                }
            }
        }
    }







    // ------------------------------------------------------------ render

}
