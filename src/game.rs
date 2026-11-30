//! Estado del juego, física, combate, IA y render del mundo.

use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::art::{self, hex, px_rect, with_alpha, RH, RW, VH, VW};
use crate::scenery::{self, Scenery};
use crate::sprites::Bank;
use crate::audio::{Audio, Sfx};
use crate::font;
use crate::items::*;
use crate::level::{self, Level, SpawnKind, PLAT, SOLID, SPIKE, TS};
use crate::skills::{Skill, SkillTree};

pub const GRAV: f32 = 900.0;
pub const PW: f32 = 8.0;
pub const PH: f32 = 20.0;
const JUMP_V: f32 = 305.0;
const ZONE_NAMES: [&str; 4] = ["La Selva de Tamoanchan", "El Templo de la Serpiente", "Mictlán, el inframundo", "La Arena de Obsidiana"];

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
    is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Z)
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
pub enum State {
    Title,
    Playing,
    Menu,
    Dead,
    Victory,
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
    pub stun: f32,
    pub on_ground: bool,
    pub tornado_tick: f32,
    pub summoned: bool,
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
            stun: 0.0,
            on_ground: false,
            tornado_tick: 0.0,
            summoned: false,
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
    Item(Slot, Set),
    Feather,
    Cacao,
}

pub struct Pickup {
    pub kind: PickK,
    pub pos: Vec2,
    pub base_y: f32,
    pub vy: f32,
    pub t: f32,
    pub taken: bool,
}

pub struct Chest {
    pub pos: Vec2,
    pub opened: bool,
    pub slot: Slot,
    pub set: Set,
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
    pub regen_t: f32,
    pub drop_t: f32,
    pub revive_used: bool,
    pub xp: i32,
    pub lvl: i32,
    pub points: i32,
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
    pub frenzy: f32,
    pub frenzy_t: f32,
}

impl Player {
    fn new(pos: Vec2) -> Player {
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
            regen_t: 0.0,
            drop_t: 0.0,
            revive_used: false,
            xp: 0,
            lvl: 1,
            points: 0,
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

fn p_reset_extra(p: &mut Player) {
    p.mv = Move::None;
    p.attack_t = 0.0;
    p.frenzy_t = 0.0;
}

pub fn xp_needed(lvl: i32) -> i32 {
    8 + lvl * 6
}

/// Estadísticas derivadas de equipo + habilidades + bonos de set (la "build").
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub max_hp: i32,
    pub dmg: i32,
    pub speed: f32,
    pub regen: f32,
    pub armor: f32,
    pub glide: bool,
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
    pub dash_gust: bool,
    pub lifesteal: f32,
    pub hp_regen: bool,
}

pub fn compute_stats(eq: &Equip, sk: &SkillTree) -> Stats {
    let mut s = Stats {
        max_hp: 5,
        dmg: 0,
        speed: 1.0,
        regen: 14.0,
        armor: 0.0,
        glide: false,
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
        dash_gust: false,
        lifesteal: 0.0,
        hp_regen: false,
    };
    match eq.head {
        Set::Viento => s.speed += 0.15,
        Set::Fuego => s.dmg += 1,
        Set::Jade => s.max_hp += 2,
        Set::Quetzal => {}
    }
    match eq.cape {
        Set::Viento => s.glide = true,
        Set::Fuego => s.regen += 10.0,
        Set::Jade => s.armor = 0.25,
        Set::Quetzal => {}
    }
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
    if sk.has(Skill::DobleSalto) {
        s.air_jumps += 1;
    }
    if sk.has(Skill::PiesLigeros) {
        s.speed += 0.2;
        s.dash_cd = 0.25;
    }
    if sk.has(Skill::FiloArdiente) {
        s.melee_dmg += 1;
        s.melee_burn = true;
    }
    if sk.has(Skill::PielJade) {
        s.max_hp += 2;
    }
    if sk.has(Skill::Escudo) {
        s.shield = true;
    }
    if eq.count(Set::Viento) >= 2 {
        s.air_jumps += 1;
    }
    if eq.count(Set::Viento) >= 3 {
        s.dash_gust = true;
    }
    if eq.count(Set::Fuego) >= 2 {
        s.burn_mult = 2;
    }
    if eq.count(Set::Fuego) >= 3 {
        s.fire_cost = 10.0;
        s.fire_dmg += 1;
    }
    if eq.count(Set::Jade) >= 2 {
        s.hp_regen = true;
    }
    if eq.count(Set::Jade) >= 3 {
        s.shield = true;
        s.shield_cd = 4.0;
    }
    s.melee_dmg += s.dmg;
    s.fire_dmg += s.dmg;
    s
}

pub struct Game {
    pub state: State,
    pub state_t: f32,
    pub level: Level,
    pub scene: Scenery,
    pub bank: Bank,
    pub hitstop: f32,
    pub audio: Audio,
    pub rt: RenderTarget,
    pub player: Player,
    pub equip: Equip,
    pub inv: Inventory,
    pub skills: SkillTree,
    pub enemies: Vec<Enemy>,
    pub projs: Vec<Proj>,
    pub parts: Vec<Part>,
    pub pickups: Vec<Pickup>,
    pub chests: Vec<Chest>,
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
    pub menu_tab: usize,
    pub menu_b: usize,
    pub menu_t: usize,
    pub equip_sel: usize,
    pub kills: u32,
    pub deaths: u32,
    pub play_time: f32,
    pub feathers: u32,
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
        let mut g = Game {
            state: State::Title,
            state_t: 0.0,
            level,
            scene: Scenery::new(),
            bank: Bank::new(),
            hitstop: 0.0,
            audio: Audio::new().await,
            rt,
            player: Player::new(start),
            equip: Equip::default(),
            inv: Inventory::default(),
            skills: SkillTree::default(),
            enemies: Vec::new(),
            projs: Vec::new(),
            parts: Vec::new(),
            pickups: Vec::new(),
            chests: Vec::new(),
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
            menu_tab: 0,
            menu_b: 0,
            menu_t: 0,
            equip_sel: 0,
            kills: 0,
            deaths: 0,
            play_time: 0.0,
            feathers: 0,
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

    pub fn reset_world(&mut self) {
        self.level = level::build();
        let start = self.level.start;
        self.player = Player::new(start);
        self.equip = Equip::default();
        self.inv = Inventory::default();
        self.skills = SkillTree::default();
        self.enemies.clear();
        self.projs.clear();
        self.parts.clear();
        self.pickups.clear();
        self.chests.clear();
        self.altars.clear();
        self.texts.clear();
        self.notices.clear();
        self.pending_hurt.clear();
        self.explosions.clear();
        self.checkpoint = start;
        self.boss_idx = None;
        self.boss_active = false;
        self.boss_dead = false;
        self.victory_t = 0.0;
        self.last_zone = usize::MAX;
        self.kills = 0;
        self.deaths = 0;
        self.play_time = 0.0;
        self.feathers = 0;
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
        let spawns = self.level.spawns.clone();
        for s in spawns {
            match s.kind {
                SpawnKind::Boss => {
                    self.boss_idx = Some(self.enemies.len());
                    self.enemies.push(Enemy::new(EK::Boss, s.x, s.y));
                }
                SpawnKind::Skeleton | SpawnKind::Bat | SpawnKind::Tzitzimitl | SpawnKind::Jaguar | SpawnKind::Eagle | SpawnKind::Shield | SpawnKind::Archer => {
                    if let Some(e) = spawn_enemy(s.kind, s.x, s.y) {
                        self.enemies.push(e);
                    }
                }
                SpawnKind::Chest(slot, set) => self.chests.push(Chest { pos: vec2(s.x, s.y), opened: false, slot, set }),
                SpawnKind::Altar => self.altars.push(Altar { pos: vec2(s.x, s.y), lit: false }),
                SpawnKind::Feather => self.pickups.push(Pickup { kind: PickK::Feather, pos: vec2(s.x, s.y - 8.0), base_y: s.y - 8.0, vy: 0.0, t: 1.0, taken: false }),
                SpawnKind::Cacao => self.pickups.push(Pickup { kind: PickK::Cacao, pos: vec2(s.x, s.y - 6.0), base_y: s.y - 6.0, vy: 0.0, t: 1.0, taken: false }),
            }
        }
        if let Some(a) = self.altars.first_mut() {
            a.lit = true;
        }
        self.cam = vec2(0.0, self.level.height_px() - VH);
    }

    pub fn stats(&self) -> Stats {
        compute_stats(&self.equip, &self.skills)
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

    pub(crate) fn gain_xp(&mut self, n: i32) {
        self.player.xp += n;
        while self.player.xp >= xp_needed(self.player.lvl) {
            self.player.xp -= xp_needed(self.player.lvl);
            self.player.lvl += 1;
            self.player.points += 1;
            let lvl = self.player.lvl;
            self.notice(format!("¡Nivel {lvl}! +1 punto de habilidad (Tab)"), hex(0xffd23f));
            self.audio.play(Sfx::LevelUp);
            let c = self.player.center();
            self.burst(c, 24, hex(0xffd23f), 70.0, 0.8, -20.0);
        }
    }

    // ------------------------------------------------------------ update

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.state_t += dt;
        if is_key_pressed(KeyCode::M) {
            self.audio.toggle_mute();
        }
        match self.state {
            State::Title => {
                if confirm_pressed() {
                    self.state = State::Playing;
                    self.state_t = 0.0;
                    self.audio.start_music();
                } else if is_key_pressed(KeyCode::Escape) {
                    self.quit = true;
                }
            }
            State::Playing => {
                if is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::Escape) {
                    self.state = State::Menu;
                    self.state_t = 0.0;
                } else {
                    self.update_play(dt);
                }
            }
            State::Menu => self.update_menu(),
            State::Dead => {
                self.update_fx(dt);
                if self.state_t > 2.2 {
                    self.respawn();
                }
            }
            State::Victory => {
                self.update_fx(dt);
                if self.time % 0.25 < dt {
                    let x = gen_range(20.0, VW - 20.0) + self.cam.x;
                    let y = gen_range(20.0, 90.0) + self.cam.y;
                    let c = [hex(0xffd23f), hex(0x3fd68a), hex(0xff8a1f), hex(0x9ad8ff)][gen_range(0, 4)];
                    self.burst(vec2(x, y), 20, c, 60.0, 1.2, 30.0);
                }
                if self.state_t > 3.0 && confirm_pressed() {
                    self.reset_world();
                    self.state = State::Title;
                    self.state_t = 0.0;
                }
            }
        }
    }

    fn update_play(&mut self, dt: f32) {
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
        self.update_player(dt, &st);
        self.update_enemies(dt);
        self.update_boss(dt);
        self.update_projs(dt);
        self.combat(dt, &st);
        self.process_explosions(&st);
        self.update_objects(dt, &st);
        self.apply_hurt(&st);
        self.update_combo(dt);
        self.update_ambush(dt);
        self.update_fx(dt);
        self.update_camera(dt);
        self.check_zone();
        if self.victory_t > 0.0 {
            self.victory_t -= dt;
            if self.victory_t <= 0.0 {
                self.state = State::Victory;
                self.state_t = 0.0;
            }
        }
    }

    fn update_player(&mut self, dt: f32, st: &Stats) {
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
        if st.hp_regen && p.hp < st.max_hp {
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


    fn update_boss(&mut self, dt: f32) {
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





    fn update_objects(&mut self, dt: f32, st: &Stats) {
        let prect = self.player.rect();
        // cofres
        let mut opened = Vec::new();
        for ch in self.chests.iter_mut() {
            let r = Rect::new(ch.pos.x - 7.0, ch.pos.y - 8.0, 14.0, 8.0);
            if !ch.opened && r.overlaps(&prect) {
                ch.opened = true;
                opened.push((ch.pos, ch.slot, ch.set));
            }
        }
        for (pos, slot, set) in opened {
            self.pickups.push(Pickup { kind: PickK::Item(slot, set), pos: pos - vec2(0.0, 10.0), base_y: pos.y - 18.0, vy: -140.0, t: 0.0, taken: false });
            self.burst(pos - vec2(0.0, 6.0), 18, hex(0xf2c14e), 60.0, 0.6, 60.0);
            self.audio.play(Sfx::Pickup);
        }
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
                PickK::Item(slot, set) => {
                    self.inv.add(slot, set);
                    self.equip.put(slot, set);
                    self.notice(format!("¡Obtuviste: {}!", item_name(slot, set)), set.color());
                    self.notice("Se equipó. Tab: cambiar equipo", hex(0xcccccc));
                    self.audio.play(Sfx::LevelUp);
                    self.burst(pos, 30, set.color(), 80.0, 0.8, 0.0);
                    let ns = self.stats();
                    self.player.hp = self.player.hp.min(ns.max_hp);
                }
                PickK::Feather => {
                    self.player.points += 1;
                    self.feathers += 1;
                    self.notice("Pluma de quetzal: +1 punto de habilidad", hex(0x3fd68a));
                    self.audio.play(Sfx::LevelUp);
                    self.burst(pos, 20, hex(0x3fd68a), 60.0, 0.7, 0.0);
                }
                PickK::Cacao => {
                    self.player.hp = (self.player.hp + 2).min(st.max_hp);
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
            self.player.hp = st.max_hp;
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

    fn respawn(&mut self) {
        let st = self.stats();
        let p = &mut self.player;
        p.pos = self.checkpoint;
        p.vel = Vec2::ZERO;
        p.hp = st.max_hp;
        p.energy = 100.0;
        p.invuln = 1.5;
        p.revive_used = false;
        p.tornado_t = 0.0;
        p.dash_t = 0.0;
        p.safe = self.checkpoint;
        self.projs.clear();
        self.reset_ambush();
        self.combo = 0;
        p_reset_extra(&mut self.player);
        if self.boss_active {
            self.boss_active = false;
            self.level.set_gate(false);
            if let Some(bi) = self.boss_idx {
                let e = &mut self.enemies[bi];
                e.hp = e.max_hp;
                e.pos = e.home;
                e.vel = Vec2::ZERO;
                e.state = 0;
                e.burn = 0.0;
                e.dead = false;
            }
            for e in self.enemies.iter_mut().filter(|e| e.summoned) {
                e.dead = true;
            }
        }
        self.state = State::Playing;
        self.state_t = 0.0;
    }

    pub fn update_fx(&mut self, dt: f32) {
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

    fn update_camera(&mut self, dt: f32) {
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
        self.cam.x = self.cam.x.clamp(min_x, self.level.width_px() - VW);
        self.cam.y = self.cam.y.clamp(0.0, self.level.height_px() - VH);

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
            self.notice("Tezcatlipoca, el Espejo Humeante", hex(0xffd23f));
        }
    }

    fn check_zone(&mut self) {
        let z = self.level.zone_at_tile((self.player.center().x / TS) as i32);
        if z != self.last_zone {
            self.last_zone = z;
            self.notice(ZONE_NAMES[z], hex(0xf0dcb0));
        }
    }

    /// Piloto automático de depuración: pelea solo para probar el combate sin teclado.
    pub fn autopilot(&mut self, frame: u32) {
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

    // ------------------------------------------------------------ render

    pub fn draw(&mut self) {
        self.bank.player.ensure(&self.equip);
        let mut screen_cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        screen_cam.render_target = Some(self.rt.clone());
        set_camera(&screen_cam);
        clear_background(BLACK);
        if self.state == State::Title {
            self.draw_title();
        } else {
            self.draw_bg();
            let sx = if self.shake > 0.0 { gen_range(-self.shake, self.shake) } else { 0.0 };
            let sy = if self.shake > 0.0 { gen_range(-self.shake, self.shake) } else { 0.0 };
            let cx = ((self.cam.x + sx) * 2.0).round() / 2.0;
            let cy = ((self.cam.y + sy) * 2.0).round() / 2.0;
            let mut wc = Camera2D::from_display_rect(Rect::new(cx, cy, VW, VH));
            wc.render_target = Some(self.rt.clone());
            set_camera(&wc);
            self.draw_world(cx, cy);
            set_camera(&screen_cam);
            self.draw_hud();
            match self.state {
                State::Menu => self.draw_menu(),
                State::Dead => self.draw_dead(),
                State::Victory => self.draw_victory(),
                _ => {}
            }
        }
        set_default_camera();
        clear_background(BLACK);
        let fit = (screen_width() / RW as f32).min(screen_height() / RH as f32);
        let s = if fit >= 1.0 { fit.floor() } else { fit };
        let (w, h) = (RW as f32 * s, RH as f32 * s);
        let ox = ((screen_width() - w) / 2.0).floor();
        let oy = ((screen_height() - h) / 2.0).floor();
        draw_texture_ex(&self.rt.texture, ox, oy, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), flip_y: true, ..Default::default() });
    }

    /// Elementos animados del cielo (se dibujan entre el cielo y las demás capas).
    pub fn draw_sky_fx(&self, zone: usize, alpha: f32) {
        match zone {
            2 => {
                for i in 0..18 {
                    let fx = ((art::hash(i, 7) % 400) as f32 - self.cam.x * 0.3 + self.time * 4.0).rem_euclid(360.0) - 20.0;
                    let fy = 30.0 + (art::hash(i, 8) % 110) as f32 + (self.time * 1.3 + i as f32).sin() * 6.0;
                    draw_circle(fx, fy, 2.5, with_alpha(hex(0x5affc8), alpha * 0.18));
                    px_rect(fx - 0.5, fy - 0.5, 1.0, 1.0, with_alpha(hex(0xc8fff0), alpha * 0.9));
                }
            }
            3 => {
                let c = vec2(160.0, 52.0);
                draw_circle(c.x, c.y, 30.0, with_alpha(hex(0xff8a30), alpha * 0.15));
                draw_circle(c.x, c.y, 26.0, with_alpha(hex(0xffd080), alpha));
                draw_circle(c.x, c.y, 24.0, with_alpha(hex(0x050204), alpha));
                for k in 0..14 {
                    let ang = self.time * 0.25 + k as f32 * 0.449;
                    let r = 27.5 + (self.time * 2.0 + k as f32).sin() * 1.5;
                    px_rect(c.x + ang.cos() * r, c.y + ang.sin() * r, 1.0, 1.0, with_alpha(hex(0xfff0c0), alpha * 0.8));
                }
            }
            _ => {}
        }
    }

    fn draw_bg(&self) {
        let center = self.cam.x + VW / 2.0;
        let z = self.level.zone_at_tile((center / TS) as i32);
        self.draw_zone_bg(z, 1.0);
        if z + 1 < 4 {
            let b = self.level.zone_starts[z + 1] as f32 * TS;
            let fade = 200.0;
            if center > b - fade {
                let a = ((center - (b - fade)) / fade).clamp(0.0, 1.0);
                self.draw_zone_bg(z + 1, a);
            }
        }
    }

    pub fn draw_zone_bg(&self, z: usize, alpha: f32) {
        let layers = &self.scene.bg[z];
        let tint = Color::new(1.0, 1.0, 1.0, alpha);
        for (i, l) in layers.iter().enumerate() {
            let off = self.cam.x * l.factor + self.time * l.drift;
            if l.factor == 0.0 && l.drift == 0.0 {
                draw_texture_ex(&l.tex, 0.0, l.y, tint, DrawTextureParams { dest_size: Some(vec2(l.w, l.h)), ..Default::default() });
            } else {
                let mut x = (-(off.rem_euclid(l.w)) * 2.0).round() / 2.0;
                while x < VW {
                    draw_texture_ex(&l.tex, x, l.y, tint, DrawTextureParams { dest_size: Some(vec2(l.w, l.h)), ..Default::default() });
                    x += l.w;
                }
            }
            if i == 0 {
                self.draw_sky_fx(z, alpha);
            }
        }
    }

    fn draw_world(&self, cx: f32, cy: f32) {
        let tx0 = (cx / TS).floor() as i32 - 1;
        let tx1 = tx0 + (VW / TS) as i32 + 3;
        let ty0 = (cy / TS).floor() as i32 - 1;
        let ty1 = ty0 + (VH / TS) as i32 + 3;
        let mut decos = Vec::new();
        for ty in ty0..ty1 {
            for tx in tx0..tx1 {
                if tx < 0 || tx >= self.level.w as i32 || ty < 0 || ty >= self.level.h as i32 {
                    continue;
                }
                let zone = self.level.zone_at_tile(tx);
                let t = self.level.get(tx, ty);
                let (x, y) = (tx as f32 * TS, ty as f32 * TS);
                match t {
                    SOLID => {
                        let top = self.level.get(tx, ty - 1) != SOLID;
                        let set = if top { &self.scene.top[zone] } else { &self.scene.fill[zone] };
                        // la variante 2 de relleno es un bloque especial (glifo, cráneo): que sea rara
                        let v = if top { scenery::variant(tx, ty, 3) } else if scenery::variant(tx, ty, 9) == 0 { 2 } else { scenery::variant(tx, ty, 2) };
                        set[v].draw(x, y, false, 0.5, WHITE, false);
                        // sombra en los costados expuestos para dar volumen
                        if self.level.get(tx - 1, ty) != SOLID {
                            px_rect(x, y, 1.0, TS, Color::new(0.0, 0.0, 0.05, 0.35));
                        }
                        if self.level.get(tx + 1, ty) != SOLID {
                            px_rect(x + TS - 1.5, y, 1.5, TS, Color::new(0.0, 0.0, 0.05, 0.45));
                        }
                        if top && self.level.get(tx, ty - 1) != PLAT {
                            let h = art::hash(tx as i64, ty as i64 * 7 + 3);
                            let chance = [45, 22, 38, 18][zone];
                            if (h % 100) < chance {
                                let d = &self.scene.deco[zone];
                                decos.push((zone, (h / 100) as usize % d.len(), x + TS / 2.0, y, (h / 7).is_multiple_of(2)));
                            }
                        }
                    }
                    PLAT => self.scene.plat[zone].draw(x, y, false, 0.5, WHITE, false),
                    SPIKE => self.scene.spike.draw(x, y, false, 0.5, WHITE, false),
                    _ => {}
                }
            }
        }
        if let Some((l, r)) = self.ambush_bounds() {
            for wx in [l, r - TS] {
                for k in 0..12 {
                    let y = k as f32 * TS + ((self.time * 6.0 + k as f32).sin()) * 2.0;
                    draw_rectangle(wx, y, TS, TS, with_alpha(hex(0x8a2ab8), 0.25));
                    px_rect(wx + 7.5 + (self.time * 9.0 + k as f32).sin() * 4.0, y, 1.0, TS, with_alpha(hex(0xd08aff), 0.6));
                }
            }
        }
        for (zone, i, x, y, flip) in decos {
            self.scene.deco[zone][i].draw(x, y, flip, 0.5, WHITE, false);
            if zone == 1 && i == 1 {
                self.draw_flame(vec2(x, y - 9.0), 1.0);
            }
            if zone == 2 && i == 2 {
                for dx in [-5.5, -3.0, -0.5, 1.5] {
                    let fl = if (self.time * 9.0 + dx).sin() > 0.0 { 0.5 } else { 0.0 };
                    px_rect(x + dx + fl, y - 8.0 + dx.abs() * 0.2, 0.5, 1.5, hex(0xffb020));
                }
            }
        }
        // altares
        for a in &self.altars {
            if a.lit {
                draw_circle(a.pos.x, a.pos.y - 12.0, 14.0 + (self.time * 6.0).sin(), with_alpha(hex(0xff9a30), 0.12));
            }
            self.bank.altar.draw(a.pos.x, a.pos.y, false, 0.5, WHITE, false);
        }
        // cofres
        for ch in &self.chests {
            let s = if ch.opened { &self.bank.chest_open } else { &self.bank.chest };
            s.draw(ch.pos.x, ch.pos.y, false, 0.5, WHITE, false);
            if !ch.opened && (self.time * 3.0).sin() > 0.7 {
                px_rect(ch.pos.x - 3.0, ch.pos.y - 9.0, 1.0, 1.0, WHITE);
                px_rect(ch.pos.x - 3.5, ch.pos.y - 8.5, 2.0, 0.5, WHITE);
            }
        }
        // objetos
        for pk in &self.pickups {
            let (x, y) = (pk.pos.x, pk.pos.y);
            match pk.kind {
                PickK::Item(slot, set) => {
                    draw_circle(x, y, 9.0 + (self.time * 4.0).sin(), with_alpha(set.color(), 0.2));
                    draw_circle(x, y, 6.0, with_alpha(set.color(), 0.2));
                    self.bank.icon(slot, set).draw(x, y, false, 0.5, WHITE, false);
                }
                PickK::Feather => {
                    draw_circle(x, y, 7.0 + (self.time * 4.0).sin(), with_alpha(hex(0x3fd68a), 0.2));
                    self.bank.feather.draw(x, y, false, 0.5, WHITE, false);
                }
                PickK::Cacao => self.bank.cacao.draw(x, y, false, 0.5, WHITE, false),
            }
        }
        for e in &self.enemies {
            if e.dead || e.pos.x + 60.0 < cx || e.pos.x - 60.0 > cx + VW {
                continue;
            }
            self.draw_enemy(e);
        }
        if self.state != State::Dead {
            self.draw_player_world();
        }
        for pr in &self.projs {
            let (x, y) = (pr.pos.x, pr.pos.y);
            let flip = pr.vel.x < 0.0;
            match pr.kind {
                PK::Wind => {
                    let sc = 0.5 * (pr.r / 5.0).max(1.0);
                    self.bank.wind.draw(x, y, flip, sc, with_alpha(WHITE, 0.95), false);
                }
                PK::Fire => {
                    draw_circle(x, y, 6.0, with_alpha(hex(0xff6a10), 0.25));
                    self.bank.fire_head.draw(x, y, flip, 0.5, WHITE, false);
                }
                PK::Rain => {
                    draw_circle(x, y, 7.0, with_alpha(hex(0xff6a10), 0.3));
                    self.bank.meteor.draw(x, y, false, 0.5, WHITE, false);
                }
                PK::Skull => {
                    draw_circle(x, y, 6.5, with_alpha(hex(0x8a3ab8), 0.35));
                    self.bank.skull.draw(x, y, flip, 0.5, WHITE, false);
                }
                PK::Shard => self.bank.shard.draw_rot(x, y, pr.vel.y.atan2(pr.vel.x), 0.5, WHITE),
                PK::Arrow => self.bank.arrow.draw_rot(x, y, pr.vel.y.atan2(pr.vel.x), 0.5, WHITE),
                PK::Wave => {
                    for k in 0..4 {
                        let h = 4.0 + ((pr.t * 20.0 + k as f32).sin().abs()) * 7.0;
                        let c = if pr.friendly { if k % 2 == 1 { hex(0xe0c890) } else { hex(0x8a6a48) } } else if k % 2 == 1 { hex(0x5a5078) } else { hex(0x1a1626) };
                        px_rect(x - 3.0 + k as f32 * 1.5, y + 6.0 - h, 1.5, h, c);
                    }
                }
            }
        }
        for p in &self.parts {
            let a = (p.life / p.max).clamp(0.0, 1.0);
            px_rect(p.pos.x, p.pos.y, p.size * 0.75, p.size * 0.75, with_alpha(p.color, a.sqrt()));
        }
        for t in &self.texts {
            font::draw_centered(&t.text, t.pos.x, t.pos.y, 1.0, with_alpha(t.color, (t.t / 0.4).min(1.0)));
        }
    }

    fn draw_flame(&self, p: Vec2, s: f32) {
        draw_circle(p.x, p.y, 7.0 * s, with_alpha(hex(0xff8a30), 0.15));
        for k in 0..5 {
            let f = k as f32;
            let h = (3.0 + ((self.time * 11.0 + f * 1.7).sin() + 1.0) * 1.8) * s;
            let x = p.x - 2.0 * s + f * s;
            let c = [hex(0xff3a10), hex(0xff6a10), hex(0xffb020), hex(0xff6a10), hex(0xff3a10)][k];
            px_rect(x, p.y - h, s.max(0.5), h, c);
            px_rect(x, p.y - h * 0.5, s.max(0.5), h * 0.5, hex(0xfff0a0));
        }
    }

    fn draw_enemy(&self, e: &Enemy) {
        let foot = vec2(e.pos.x + e.size.x / 2.0, e.pos.y + e.size.y);
        let c = e.center();
        if e.spawn_t > 0.0 {
            // portal de aparición
            let r = 4.0 + (0.6 - e.spawn_t.min(0.6)) * 18.0;
            draw_circle(c.x, c.y, r, with_alpha(hex(0x5a1a7a), 0.5));
            draw_circle_lines(c.x, c.y, r, 0.5, hex(0xd08aff));
            return;
        }
        let tele = e.state == 1 && e.kind != EK::Boss;
        let blink = ((self.time * 18.0) as i32) % 2 == 0;
        let flash = e.flash > 0.0 || (tele && blink && e.timer < 0.25);
        let tint = if e.burn > 0.0 { Color::new(1.0, 0.72, 0.55, 1.0) } else if tele { Color::new(1.0, 0.8, 0.75, 1.0) } else { WHITE };
        let flip = e.facing < 0.0;
        let walk = ((e.t * 8.0) as usize) % 4;
        let b = &self.bank;
        match e.kind {
            EK::Skeleton => {
                let s = match e.state {
                    1 => &b.skel_windup,
                    2 => &b.skel_strike,
                    _ => &b.skeleton[if e.vel.x.abs() > 5.0 { walk } else { 0 }],
                };
                s.draw(foot.x, foot.y + 1.0, flip, 0.5, tint, flash);
            }
            EK::Shield => {
                let s = if e.shield_hp > 0 {
                    match e.state {
                        1 => &b.shield_windup,
                        2 => &b.shield_bash,
                        _ => &b.shield[if e.vel.x.abs() > 5.0 { walk } else { 0 }],
                    }
                } else {
                    match e.state {
                        1 => &b.skel_windup,
                        2 => &b.skel_strike,
                        _ => &b.skeleton[if e.vel.x.abs() > 5.0 { walk } else { 0 }],
                    }
                };
                s.draw(foot.x, foot.y + 1.0, flip, 0.5, tint, flash);
            }
            EK::Archer => {
                if e.state == 1 {
                    // línea de mira punteada
                    let a = c - vec2(0.0, 3.0);
                    let d = (self.player.center() - a).normalize_or_zero();
                    for k in 0..12 {
                        if (k + (self.time * 20.0) as i32) % 3 != 0 {
                            let q = a + d * (8.0 + k as f32 * 7.0);
                            px_rect(q.x, q.y, 1.0, 1.0, with_alpha(hex(0xff4040), 0.6));
                        }
                    }
                }
                let s = if e.state == 1 { &b.archer_draw } else { &b.archer[if e.vel.x.abs() > 5.0 { walk } else { 0 }] };
                s.draw(foot.x, foot.y + 1.0, flip, 0.5, tint, flash);
            }
            EK::Jaguar | EK::Eagle => {
                let set = if e.kind == EK::Jaguar { &b.jaguar } else { &b.eagle };
                let s = if e.stun > 0.0 {
                    &set.hurt
                } else {
                    match e.state {
                        1 => &set.windup,
                        2 => &set.strike,
                        _ => {
                            if e.kind == EK::Eagle {
                                &set.run[((e.t * 6.0) as usize) % 4]
                            } else if e.vel.x.abs() > 5.0 {
                                &set.run[((e.t * 10.0) as usize) % 4]
                            } else {
                                &set.run[0]
                            }
                        }
                    }
                };
                s.draw(foot.x, foot.y + 0.5, flip, 0.5, tint, flash);
            }
            EK::Bat => {
                let f = if e.state == 0 { 1 } else { ((e.t * if e.state == 1 { 24.0 } else { 12.0 }) as usize) % 4 };
                b.bat[f].draw(c.x, c.y, flip, 0.5, tint, flash);
            }
            EK::Tzitzimitl => {
                let glow = if tele { 0.3 } else { 0.12 };
                draw_circle(c.x, c.y, 14.0, with_alpha(hex(0x8a3ab8), glow + (e.t * 3.0).sin() * 0.04));
                b.tzitzi[((e.t * 5.0) as usize) % 4].draw(foot.x, foot.y + 4.0, flip, 0.5, tint, flash);
            }
            EK::Boss => {
                let bt = matches!(e.state, 1..=4) && ((e.t * 16.0) as i32) % 2 == 0;
                let s = match e.state {
                    1 | 11 => &b.boss.leap,
                    2 | 4 => &b.boss.windup,
                    3 => &b.boss.summon,
                    41 => &b.boss.charge[((e.t * 10.0) as usize) % 2],
                    _ => &b.boss.idle[((e.t * 2.0) as usize) % 2],
                };
                s.draw(foot.x, foot.y + 1.0, flip, 0.5, if bt { Color::new(1.0, 0.85, 0.85, 1.0) } else { tint }, e.flash > 0.0 || (bt && ((e.t * 32.0) as i32) % 4 == 0));
            }
        }
        // aviso de ataque
        if tele {
            let y = e.pos.y - 12.0 - if e.kind == EK::Jaguar || e.kind == EK::Eagle { 8.0 } else { 0.0 };
            let col = if blink { hex(0xffe040) } else { hex(0xff4040) };
            font::draw_centered("!", c.x, y, 2.0, col);
        }
        // aturdido en el aire: estrellitas
        if e.stun > 0.3 && !e.on_ground && e.kind != EK::Boss {
            for k in 0..3 {
                let a = self.time * 8.0 + k as f32 * 2.1;
                px_rect(c.x + a.cos() * 6.0, e.pos.y - 4.0 + a.sin() * 2.0, 1.0, 1.0, hex(0xfff08a));
            }
        }
        if e.kind != EK::Boss && e.hp < e.max_hp {
            let w = e.size.x.max(10.0);
            px_rect(e.pos.x - 0.5, e.pos.y - 5.5, w + 1.0, 2.5, hex(0x140810));
            px_rect(e.pos.x, e.pos.y - 5.0, w * e.hp.max(0) as f32 / e.max_hp as f32, 1.5, hex(0xd8343a));
        }
        if e.kind == EK::Shield && e.shield_hp > 0 {
            for k in 0..e.shield_hp {
                px_rect(e.pos.x + k as f32 * 2.0, e.pos.y - 8.0, 1.5, 1.5, hex(0xd8a030));
            }
        }
    }

    fn draw_player_world(&self) {
        let p = &self.player;
        let st = self.stats();
        if p.invuln > 0.0 && p.dash_t <= 0.0 && ((self.time * 20.0) as i32) % 2 == 0 && p.hurt_flash <= 0.0 {
            return;
        }
        let Some(set) = self.bank.player.get(&self.equip) else { return };
        let prog = if p.attack_dur > 0.0 { (1.0 - p.attack_t / p.attack_dur).clamp(0.0, 0.999) } else { 1.0 };
        let f3 = (prog * 3.0) as usize;
        let f2 = if prog < 0.35 { 0 } else { 1 };
        let spr = if p.dash_t > 0.0 {
            &set.dodge
        } else if p.hurt_flash > 0.0 || (p.invuln > 0.75 && p.dash_t <= 0.0) {
            &set.hurt
        } else if p.mv == Move::Slam {
            &set.slam
        } else if p.attack_t > 0.0 {
            match p.mv {
                Move::G2 => &set.combo2[f3],
                Move::G3 => &set.combo3[f3],
                Move::Launch => &set.launch[f2],
                Move::Air => &set.air[f2],
                _ => &set.attack[f3],
            }
        } else if p.gliding {
            &set.glide
        } else if !p.on_ground {
            if p.vel.y < 0.0 {
                &set.jump
            } else {
                &set.fall
            }
        } else if p.vel.x.abs() > 10.0 {
            &set.run[((p.anim * 9.0) as usize) % 6]
        } else {
            &set.idle[((self.time * 3.0) as usize) % 4]
        };
        let foot = vec2(p.pos.x + PW / 2.0, p.pos.y + PH);
        let flip = p.facing < 0.0;
        let c = p.center();
        if p.dash_t > 0.0 {
            for k in 1..4 {
                spr.draw(foot.x - p.facing * k as f32 * 7.0, foot.y, flip, 0.5, with_alpha(hex(0xbfe4ff), 0.35 - k as f32 * 0.08), true);
            }
        }
        if p.frenzy_t > 0.0 {
            draw_circle(c.x, c.y, 16.0 + (self.time * 10.0).sin(), with_alpha(hex(0xffd23f), 0.12));
            for k in 1..3 {
                spr.draw(foot.x - p.vel.x * 0.02 * k as f32, foot.y - p.vel.y * 0.015 * k as f32, flip, 0.5, with_alpha(hex(0xffd23f), 0.3 - k as f32 * 0.1), true);
            }
        }
        if p.mv == Move::Slam {
            for k in 1..4 {
                spr.draw(foot.x, foot.y - k as f32 * 6.0, flip, 0.5, with_alpha(hex(0xfff2c0), 0.3 - k as f32 * 0.07), true);
            }
        }
        spr.draw(foot.x, foot.y, flip, 0.5, WHITE, p.hurt_flash > 0.0);
        if st.shield && p.shield_t <= 0.0 {
            let r = 15.0 + (self.time * 4.0).sin() * 0.5;
            draw_circle(c.x, c.y, r, with_alpha(hex(0x3ec9a0), 0.08));
            draw_circle_lines(c.x, c.y, r, 0.5, with_alpha(hex(0x8fe0c4), 0.6 + (self.time * 4.0).sin() * 0.2));
        }
        let swinging = matches!(p.mv, Move::G1 | Move::G2 | Move::G3 | Move::Air | Move::Launch) && p.attack_t > 0.0 && (0.3..0.85).contains(&prog);
        if swinging {
            let col = if p.crit_next || p.frenzy_t > 0.0 {
                hex(0xffd23f)
            } else {
                match self.equip.weapon {
                    Set::Fuego => hex(0xffa040),
                    Set::Viento => hex(0xdff4ff),
                    Set::Jade => hex(0x8fe0c4),
                    Set::Quetzal => hex(0xfff2c0),
                }
            };
            let reach = st.melee_range / 20.0;
            match p.mv {
                Move::G3 => self.bank.slash.draw(c.x + p.facing * 2.0, c.y, flip, 0.5 * (reach + 0.5), with_alpha(col, 0.9), false),
                Move::Launch => {
                    let rot = -std::f32::consts::FRAC_PI_2;
                    self.bank.slash.draw_rot(c.x + p.facing * 8.0, c.y + 4.0, rot, 0.5 * reach.max(0.8), with_alpha(col, 0.8));
                }
                _ => self.bank.slash.draw(c.x + p.facing * 2.0, c.y - 1.0, flip, 0.5 * reach.max(0.8), with_alpha(col, 0.75), false),
            }
        }
    }
}
