//! Generador de salas del descenso (ticket 003, HU-1 y decisión técnica 2 de
//! `docs/definiciones/roguelite-mictlan.md`).
//!
//! - Cada nivel del Mictlán (1–9) tiene 5–7 salas y termina en una sala de paso, o de jefe en 3, 6 y 9.
//! - Desde el ticket 009 cada sala de combate tiene una **forma** según el tema del nivel: pasillo de cueva
//!   (con techo, agua o viento), arena cerrada o descenso vertical. `reachable` verifica con un modelo
//!   conservador del salto que el inicio llegue a las puertas y a los enemigos.
//! - Todo sale de `room_seed(semilla, nivel, sala)`: la misma semilla da las mismas salas y recompensas,
//!   sin importar qué puertas elija el jugador.
//!
//! Este módulo es puro (sin gráficos) para poder probarlo a fondo.

use macroquad::prelude::vec2;

use crate::boons::{God, GODS};
use crate::level::{AmbushDef, HazardDef, HazardKind, Level, Spawn, SpawnKind, EMPTY, PLAT, SOLID, SPIKE, TS, WATER};
use crate::rng::{mix_seed, Rng};

pub const LEVELS: u8 = 9;
pub const H: usize = 12;

/// Nombres de los 9 niveles (propuesta de trabajo de la definición; sujeta a revisión cultural).
pub const LEVEL_NAMES: [&str; 9] = [
    "Itzcuintlan",
    "Tepeme Monamictlan",
    "Itztépetl",
    "Itzehecayan",
    "Pancuetlacalaya",
    "Temiminaloyan",
    "Teyollocualoyan",
    "Apanohualoyan",
    "Chiconahualoyan",
];

/// Zona de arte de cada nivel: las 0–3 son del prólogo; los 9 biomas del Mictlán son 4..=12 (ticket 009).
pub fn zone_for_level(depth: u8) -> usize {
    3 + depth.clamp(1, LEVELS) as usize
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoomKind {
    Combate,
    Paso,
    Jefe,
}

/// Recompensa visible en una puerta. Bendiciones, Códices, tianguis y pactos llegan en los tickets 004–005.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reward {
    /// Pluma de quetzal: mejora la rareza de una bendición.
    Pluma,
    Curacion,
    Huesos,
    /// Elegir entre 3 bendiciones del dios.
    Bendicion(God),
    /// Pacto de Tezcatlipoca (desde el nivel 2).
    Pacto,
    /// Un Códice que cambia una regla.
    Codice,
}

impl Reward {
    pub fn label(self) -> &'static str {
        match self {
            Reward::Pluma => "Pluma",
            Reward::Curacion => "Cacao",
            Reward::Huesos => "Huesos",
            Reward::Bendicion(g) => g.name(),
            Reward::Pacto => "Pacto",
            Reward::Codice => "Códice",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Exit {
    /// A la siguiente sala del mismo nivel.
    Sala,
    /// Baja al siguiente nivel.
    Nivel,
    /// Fin del prólogo: a Tamoanchan.
    Refugio,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DoorPlan {
    /// Centro horizontal y borde inferior (píxeles).
    pub x: f32,
    pub y: f32,
    pub reward: Option<Reward>,
    pub exit: Exit,
}

/// Opciones que abre la aldea (horizontales): más puertas, más Códices.
#[derive(Clone, Copy, Debug, Default)]
pub struct RoomOpts {
    pub three_doors: bool,
    pub more_codices: bool,
    /// Ráfagas de viento en todas las salas (Sol de Viento, día Ehécatl).
    pub wind: bool,
    /// Lluvia de flechas en todas las salas (día Ácatl).
    pub arrows: bool,
    /// Navajas en el suelo (día Técpatl).
    pub blades: bool,
    /// Agua en fosos y arenas (día Atl).
    pub water: bool,
    /// Inundaciones (Sol de Agua): agua y más estanques.
    pub floods: bool,
    /// Meteoros (Sol de Lluvia de fuego).
    pub meteors: bool,
    /// Más enemigos de un tipo (días Océlotl y Cuauhtli).
    pub extra_spawn: Option<SpawnKind>,
}

pub struct RoomPlan {
    pub kind: RoomKind,
    pub shape: Shape,
    pub level: Level,
    pub doors: Vec<DoorPlan>,
}

impl RoomPlan {
    #[cfg(test)]
    /// Oleadas de la sala de combate (viven en la emboscada que abarca toda la sala).
    pub fn waves(&self) -> &[Vec<Spawn>] {
        self.level.ambushes.first().map(|a| a.waves.as_slice()).unwrap_or(&[])
    }
}

pub fn room_seed(seed: u64, depth: u8, idx: usize) -> u64 {
    mix_seed(seed ^ ((depth as u64) << 40) ^ (idx as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15))
}

fn range(r: &mut Rng, lo: u32, hi_incl: u32) -> u32 {
    lo + r.next_u32() % (hi_incl - lo + 1)
}

/// Salas de un nivel: 5–7 en total; la última es de jefe en 3, 6 y 9, si no de paso.
pub fn level_rooms(seed: u64, depth: u8) -> Vec<RoomKind> {
    let mut r = Rng::new(room_seed(seed, depth, 999));
    let n = range(&mut r, 5, 7) as usize;
    let mut v = vec![RoomKind::Combate; n - 1];
    v.push(if depth.is_multiple_of(3) { RoomKind::Jefe } else { RoomKind::Paso });
    v
}

fn weights(depth: u8, opts: RoomOpts) -> Vec<(Reward, u32)> {
    let mut w = vec![(Reward::Pluma, 10), (Reward::Curacion, 14), (Reward::Huesos, 16)];
    for g in GODS {
        w.push((Reward::Bendicion(g), 12));
    }
    if depth >= 2 {
        w.push((Reward::Pacto, 6));
    }
    w.push((Reward::Codice, if opts.more_codices { 16 } else { 8 }));
    w
}

fn pick_reward(r: &mut Rng, avoid: &[Reward], depth: u8, opts: RoomOpts) -> Reward {
    let pool: Vec<(Reward, u32)> = weights(depth, opts).into_iter().filter(|(w, _)| !avoid.contains(w)).collect();
    let total: u32 = pool.iter().map(|p| p.1).sum();
    let mut t = r.next_u32() % total;
    for (w, p) in &pool {
        if t < *p {
            return *w;
        }
        t -= p;
    }
    pool[0].0
}

/// Recompensa de la primera sala de un nivel: siempre una bendición (como en Hades, se arranca con poder).
pub fn first_reward(seed: u64) -> Reward {
    let mut r = Rng::new(room_seed(seed, 0, 0));
    Reward::Bendicion(GODS[(r.next_u32() % 4) as usize])
}

// ---------------------------------------------------------------- bloques
// '#' sólido, '=' plataforma, '^' pinchos, '.' vacío. Columna 0 y 11: piso en la fila 9.

const MIDDLE: [[&str; H]; 8] = [
    [
        "............", "............", "............", "............", "............", "............",
        "....====....", "............", "............", "############", "############", "############",
    ],
    [
        "............", "............", "............", "............", "............", "............",
        ".....==.....", "............", "............", "#####...####", "#####...####", "#####...####",
    ],
    [
        "............", "............", "............", "............", "............", "............",
        "............", "....####....", "...######...", "############", "############", "############",
    ],
    [
        "............", "............", "............", "............", "............", "....====....",
        "............", "............", "....^^^.....", "############", "############", "############",
    ],
    [
        "............", "............", "............", "............", "...===......", "............",
        "............", ".......####.", ".......####.", "############", "############", "############",
    ],
    [
        "............", "............", "............", "............", "............", "............",
        "............", "............", "............", "###..##..###", "###..##..###", "###..##..###",
    ],
    [
        "............", "............", "............", "........===.", "............", "....===.....",
        "............", ".===........", "............", "############", "############", "############",
    ],
    [
        "............", "............", "............", "............", "............", "............",
        "............", "..========..", "............", "##^^^^^^^^##", "############", "############",
    ],
];

const BOSS_ARENA: [&str; H] = [
    "......................", "......................", "......................", "......................",
    "......................", "...........===........", "....===...........===.", "......................",
    "......................", "######################", "######################", "######################",
];

fn flat(w: usize) -> Vec<String> {
    (0..H).map(|y| if y >= 9 { "#".repeat(w) } else { ".".repeat(w) }).collect()
}

fn assemble(parts: &[Vec<String>]) -> (usize, Vec<u8>) {
    let w: usize = parts.iter().map(|p| p[0].len()).sum();
    let mut tiles = vec![EMPTY; w * H];
    let mut x0 = 0;
    for p in parts {
        for (y, row) in p.iter().enumerate() {
            for (dx, ch) in row.bytes().enumerate() {
                tiles[y * w + x0 + dx] = match ch {
                    b'#' => SOLID,
                    b'=' => PLAT,
                    b'^' => SPIKE,
                    _ => EMPTY,
                };
            }
        }
        x0 += p[0].len();
    }
    (w, tiles)
}

fn to_vec(rows: &[&str; H]) -> Vec<String> {
    rows.iter().map(|s| s.to_string()).collect()
}

// ---------------------------------------------------------------- formas de sala (ticket 009)

/// Forma de una sala de combate. El pasillo horizontal clásico ya no existe tal cual: hasta el
/// pasillo tiene techo, agua o viento según el nivel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    /// Pasillo con techo de cueva (río, viento, aguas oscuras).
    Pasillo,
    /// Arena cerrada de 1–2 pantallas con plataformas en pisos; las oleadas llegan por portales.
    Arena,
    /// Descenso vertical por cornisas hasta una cámara de combate al fondo.
    Descenso,
}

/// Formas que usa cada nivel según su tema (decisión del PO: mezcla por nivel).
pub fn level_shapes(depth: u8) -> &'static [Shape] {
    use Shape::*;
    match depth {
        1 => &[Pasillo, Arena],
        2 => &[Arena, Descenso],
        3 => &[Descenso, Arena],
        4 => &[Pasillo, Arena],
        5 => &[Arena],
        6 => &[Arena, Descenso],
        7 => &[Arena, Descenso],
        8 => &[Descenso, Pasillo],
        _ => &[Arena, Descenso],
    }
}

/// ¿El nivel tiene ríos (agua en los fosos)?
pub fn has_water(depth: u8) -> bool {
    depth == 1 || depth == 8
}

struct G {
    w: usize,
    h: usize,
    t: Vec<u8>,
}

impl G {
    fn new(w: usize, h: usize) -> G {
        G { w, h, t: vec![EMPTY; w * h] }
    }
    fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || x >= self.w as i32 {
            SOLID
        } else if y < 0 || y >= self.h as i32 {
            EMPTY
        } else {
            self.t[y as usize * self.w + x as usize]
        }
    }
    fn set(&mut self, x: usize, y: usize, v: u8) {
        if x < self.w && y < self.h {
            self.t[y * self.w + x] = v;
        }
    }
    fn fill(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, v: u8) {
        for y in y0..y1.min(self.h) {
            for x in x0..x1.min(self.w) {
                self.set(x, y, v);
            }
        }
    }
}

fn passable(t: u8) -> bool {
    t != SOLID && t != SPIKE
}

fn support(t: u8) -> bool {
    t == SOLID || t == PLAT
}

/// Celdas donde el jugador puede pararse (la celda de sus pies) alcanzables desde `start`, con un modelo
/// conservador del moveset base: caminar, dejarse caer, bajar de plataformas y saltar hasta 2 tiles de alto
/// y 3 de largo (el salto real llega a ~3.2 de alto). Se usa al generar y en las pruebas.
pub fn reachable(w: usize, h: usize, tiles: &[u8], start: (usize, usize)) -> Vec<bool> {
    let get = |x: i32, y: i32| -> u8 {
        if x < 0 || x >= w as i32 {
            SOLID
        } else if y < 0 || y >= h as i32 {
            EMPTY
        } else {
            tiles[y as usize * w + x as usize]
        }
    };
    let standable = |x: i32, y: i32| passable(get(x, y)) && passable(get(x, y - 1)) && support(get(x, y + 1));
    // cae desde (x, y) hasta apoyarse; None si cae al vacío o sobre pinchos
    let settle = |x: i32, mut y: i32| -> Option<(i32, i32)> {
        loop {
            if !passable(get(x, y)) || y > h as i32 + 1 {
                return None;
            }
            if support(get(x, y + 1)) {
                return if standable(x, y) { Some((x, y)) } else { None };
            }
            y += 1;
        }
    };
    let mut seen = vec![false; w * h];
    let mut stack = Vec::new();
    if let Some(s) = settle(start.0 as i32, start.1 as i32) {
        stack.push(s);
    }
    while let Some((x, y)) = stack.pop() {
        if y < 0 || y >= h as i32 || seen[y as usize * w + x as usize] {
            continue;
        }
        seen[y as usize * w + x as usize] = true;
        let mut next = Vec::new();
        for dx in [-1, 1] {
            if passable(get(x + dx, y)) && passable(get(x + dx, y - 1)) {
                next.push(settle(x + dx, y));
            }
        }
        if get(x, y + 1) == PLAT {
            next.push(settle(x, y + 1));
        }
        for up in 1..=2 {
            if !(y - up - 1..y).all(|yy| passable(get(x, yy))) {
                break;
            }
            for dx in -3i32..=3 {
                let s = dx.signum();
                let clear = (1..=dx.abs()).all(|k| passable(get(x + s * k, y - up)) && passable(get(x + s * k, y - up - 1)));
                if clear {
                    next.push(settle(x + dx, y - up));
                }
            }
        }
        stack.extend(next.into_iter().flatten());
    }
    seen
}

/// Celda de los pies del jugador en su posición inicial.
#[cfg(test)]
pub fn start_cell(l: &Level) -> (usize, usize) {
    (((l.start.x + 4.0) / TS) as usize, ((l.start.y + 19.0) / TS) as usize)
}

fn spawn_at(kind: SpawnKind, tx: usize, ty_occupied: usize) -> Spawn {
    Spawn { kind, x: tx as f32 * TS + TS / 2.0, y: (ty_occupied + 1) as f32 * TS }
}

fn pool(depth: u8) -> Vec<SpawnKind> {
    use SpawnKind::*;
    let mut p = vec![Skeleton, Skeleton, Bat];
    if depth >= 2 {
        p.extend([Jaguar, Archer]);
    }
    if depth >= 3 {
        p.push(Shield);
    }
    if depth >= 4 {
        p.push(Eagle);
    }
    if depth >= 5 {
        p.push(Tzitzimitl);
    }
    if depth == 7 {
        // Teyollocualoyan: donde se comen los corazones, tierra de jaguares
        p.extend([Jaguar, Jaguar]);
    }
    p
}

fn is_flyer(k: SpawnKind) -> bool {
    matches!(k, SpawnKind::Bat | SpawnKind::Eagle | SpawnKind::Tzitzimitl)
}

/// Oleadas: los de tierra en celdas alcanzables (`ground`), los voladores en aire libre (`air`).
fn waves(r: &mut Rng, depth: u8, ground: &[(usize, usize)], air: &[(usize, usize)], extra: Option<SpawnKind>) -> Vec<Vec<Spawn>> {
    let mut pool = pool(depth);
    if let Some(k) = extra {
        pool.extend([k, k]);
    }
    let n_waves = (1 + depth as u32 / 3 + range(r, 0, 1)).min(3);
    let mut out = Vec::new();
    for _ in 0..n_waves {
        let per = (2 + depth as u32 / 2 + range(r, 0, 1)).min(7);
        let mut wave = Vec::new();
        for _ in 0..per {
            let kind = pool[(r.next_u32() as usize) % pool.len()];
            let cells = if is_flyer(kind) { air } else { ground };
            if cells.is_empty() {
                continue;
            }
            let (x, y) = cells[(r.next_u32() as usize) % cells.len()];
            wave.push(spawn_at(kind, x, y));
        }
        if wave.is_empty() {
            let (x, y) = ground[0];
            wave.push(spawn_at(SpawnKind::Skeleton, x, y));
        }
        out.push(wave);
    }
    out
}

fn room_level(g: G, spawns: Vec<Spawn>, depth: u8, start: (f32, f32), ambushes: Vec<AmbushDef>, hazards: Vec<HazardDef>) -> Level {
    Level {
        serial: crate::level::next_serial(),
        w: g.w,
        h: g.h,
        tiles: g.t,
        spawns,
        start: vec2(start.0, start.1),
        zone_starts: [0, 0, 0, 0],
        zone: Some(zone_for_level(depth)),
        gate_x: 0,
        arena_x: g.w + 100,
        ambushes,
        hazards,
    }
}

/// Geometría de una sala de combate antes de poblarla.
struct Layout {
    g: G,
    /// Posición inicial (píxeles, esquina superior izquierda del jugador).
    start: (f32, f32),
    /// Fila del piso donde van las puertas y columnas de las puertas.
    door_row: usize,
    door_cols: Vec<usize>,
    /// Zona de la pelea: columnas [x0, x1] y filas [y0, y1] de las celdas de pie válidas para oleadas.
    fight: (usize, usize, usize, usize),
    /// Fila mínima del jugador para disparar la emboscada.
    trigger_row: usize,
}

fn pasillo(r: &mut Rng, depth: u8, water: bool) -> Layout {
    let n_mid = range(r, 2, 3) as usize;
    let mut parts = vec![flat(8)];
    for _ in 0..n_mid {
        parts.push(to_vec(&MIDDLE[(r.next_u32() as usize) % MIDDLE.len()]));
    }
    parts.push(flat(16));
    let (w, tiles) = assemble(&parts);
    let mut g = G { w, h: H, t: tiles };
    // techo de cueva con estalactitas donde no estorban
    for x in 0..w {
        g.set(x, 0, SOLID);
        let clear = (x.saturating_sub(1)..=(x + 1).min(w - 1)).all(|c| (2..=5).all(|y| g.get(c as i32, y) == EMPTY));
        if clear && r.next_u32().is_multiple_of(3) {
            g.set(x, 1, SOLID);
        }
    }
    // ríos: los fosos sin fondo se vuelven agua con lecho de piedra
    if has_water(depth) || water {
        for x in 0..w {
            if (9..H).all(|y| g.get(x as i32, y as i32) == EMPTY) {
                g.set(x, 9, WATER);
                g.set(x, 10, WATER);
                g.set(x, 11, SOLID);
            }
        }
    }
    let end_x = w - 16;
    Layout {
        g,
        start: (2.0 * TS + 4.0, 9.0 * TS - 20.0),
        door_row: 9,
        door_cols: vec![end_x + 3, end_x + 8, end_x + 13],
        fight: (9, w - 3, 2, 8),
        trigger_row: 0,
    }
}

fn arena(r: &mut Rng, depth: u8, water: bool, floods: bool) -> Layout {
    let w = range(r, 22, 28) as usize;
    let mut g = G::new(w, H);
    g.fill(0, 0, w, 1, SOLID);
    g.fill(0, 0, 1, H, SOLID);
    g.fill(w - 1, 0, w, H, SOLID);
    g.fill(0, 9, w, H, SOLID);
    let safe = w - 14; // a la derecha quedan las puertas: piso parejo
    // escalones de 1 tile
    for _ in 0..range(r, 1, 2) {
        let x = range(r, 4, (safe - 4) as u32) as usize;
        let len = range(r, 2, 4) as usize;
        g.fill(x, 8, (x + len).min(safe), 9, SOLID);
    }
    // estanques (río, día Atl; con inundación, dos)
    let pools = if floods { 2 } else if has_water(depth) || water { 1 } else { 0 };
    for _ in 0..pools {
        let x = range(r, 5, (safe - 3).max(6) as u32) as usize;
        for c in x..(x + 3).min(safe) {
            if g.get(c as i32, 8) == EMPTY {
                g.set(c, 9, WATER);
                g.set(c, 10, WATER);
            }
        }
    }
    // pisos de plataformas
    for (row, n) in [(6usize, range(r, 2, 3)), (3usize, range(r, 1, 2))] {
        let mut x = 2 + range(r, 0, 3) as usize;
        for _ in 0..n {
            let len = range(r, 3, 5) as usize;
            if x + len >= w - 2 {
                break;
            }
            g.fill(x, row, x + len, row + 1, PLAT);
            x += len + range(r, 3, 6) as usize;
        }
    }
    Layout {
        g,
        start: (2.0 * TS + 4.0, 9.0 * TS - 20.0),
        door_row: 9,
        door_cols: vec![w - 11, w - 7, w - 3],
        fight: (3, w - 3, 2, 8),
        trigger_row: 0,
    }
}

fn descenso(r: &mut Rng, _depth: u8) -> Layout {
    let w = 20;
    let tiers = range(r, 5, 7) as usize;
    let floor = 4 + 4 * tiers + 4;
    let h = floor + 3;
    let mut g = G::new(w, h);
    g.fill(0, 0, 1, h, SOLID);
    g.fill(w - 1, 0, w, h, SOLID);
    g.fill(0, 0, w, 1, SOLID);
    g.fill(0, floor, w, h, SOLID);
    for k in 0..tiers {
        let row = 4 + 4 * k;
        // cornisa: tramos de roca y de plataforma
        let mut x = 1;
        while x < w - 1 {
            let len = range(r, 2, 5) as usize;
            let mat = if k == 0 || r.next_u32() % 5 < 3 { SOLID } else { PLAT };
            g.fill(x, row, (x + len).min(w - 1), row + 1, mat);
            x += len;
        }
        // hueco de bajada, alternando lados para zigzaguear
        let hole = if k % 2 == 0 { range(r, 12, 15) } else { range(r, 2, 5) } as usize;
        g.fill(hole, row, hole + 3, row + 1, EMPTY);
        if r.next_u32().is_multiple_of(3) {
            let extra = if k % 2 == 0 { range(r, 3, 6) } else { range(r, 11, 15) } as usize;
            g.fill(extra, row, extra + 2, row + 1, EMPTY);
        }
    }
    // cámara del fondo: dos repisas para malabares
    let ledge = floor - 4;
    g.fill(2, ledge, 6, ledge + 1, PLAT);
    g.fill(w - 6, ledge, w - 2, ledge + 1, PLAT);
    Layout {
        g,
        start: (2.0 * TS + 4.0, 4.0 * TS - 20.0),
        door_row: floor,
        door_cols: vec![4, 10, 15],
        fight: (2, w - 3, floor - 7, floor - 1),
        trigger_row: floor - 7,
    }
}

/// Coloca los peligros del nivel sobre la geometría (pura, para poder probarla).
fn hazards(r: &mut Rng, depth: u8, l: &Layout, reach: &[bool], opts: RoomOpts) -> Vec<HazardDef> {
    let g = &l.g;
    let (fx0, fx1, fy0, fy1) = l.fight;
    let px = |c: usize| c as f32 * TS;
    // celdas de pie lejos del inicio y de las puertas
    let start = ((l.start.0 + 4.0) / TS) as usize;
    let floor_cells: Vec<(usize, usize)> = (0..g.h)
        .flat_map(|y| (0..g.w).map(move |x| (x, y)))
        .filter(|&(x, y)| reach[y * g.w + x] && g.get(x as i32, y as i32 + 1) == SOLID && g.get(x as i32, y as i32) == EMPTY)
        .filter(|&(x, y)| x.abs_diff(start) > 3 && !(y + 1 == l.door_row && l.door_cols.iter().any(|d| d.abs_diff(x) <= 2)))
        .collect();
    let pick_floor = |n: usize, r: &mut Rng| -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        for _ in 0..n * 6 {
            if out.len() >= n || floor_cells.is_empty() {
                break;
            }
            let c = floor_cells[(r.next_u32() as usize) % floor_cells.len()];
            if out.iter().all(|o| o.0.abs_diff(c.0) > 3 || o.1 != c.1) {
                out.push(c);
            }
        }
        out
    };
    let mut out = Vec::new();
    let phase = |r: &mut Rng| (r.next_u32() % 100) as f32 / 100.0 * 3.0;
    match depth {
        1 => {
            // corrientes sobre cada tramo de agua
            let mut x = 0;
            while x < g.w {
                let wet: Vec<usize> = (0..g.h).filter(|&y| g.get(x as i32, y as i32) == WATER).collect();
                if wet.is_empty() {
                    x += 1;
                    continue;
                }
                let x0 = x;
                while x < g.w && (0..g.h).any(|y| g.get(x as i32, y as i32) == WATER) {
                    x += 1;
                }
                let (y0, y1) = (*wet.first().unwrap(), *wet.last().unwrap());
                let dir = if r.next_u32().is_multiple_of(2) { 1 } else { -1 };
                out.push(HazardDef { kind: HazardKind::Corriente(dir), x: px(x0), y: px(y0), w: px(x - x0), h: px(y1 - y0 + 1), phase: 0.0 });
            }
        }
        2 => {
            // cerros que chocan: una franja a la altura de la pelea
            out.push(HazardDef { kind: HazardKind::Cerros, x: px(1), y: px(fy1 - 2), w: px(g.w - 2), h: px(3), phase: phase(r) });
        }
        3 => {
            for (x, y) in pick_floor(range(r, 2, 4) as usize, r) {
                out.push(HazardDef { kind: HazardKind::Navajas, x: px(x.saturating_sub(1)), y: px(y), w: px(3), h: TS, phase: phase(r) });
            }
        }
        4 => out.push(HazardDef { kind: HazardKind::Viento, x: 0.0, y: 0.0, w: px(g.w), h: px(g.h), phase: phase(r) }),
        5 => {
            for (x, y) in pick_floor(range(r, 2, 3) as usize, r) {
                out.push(HazardDef { kind: HazardKind::Bandera, x: px(x), y: px(y + 1) - 2.0 * TS, w: TS, h: 2.0 * TS, phase: 0.0 });
            }
        }
        6 => out.push(HazardDef { kind: HazardKind::Flechas, x: px(fx0), y: px(fy0), w: px(fx1 - fx0 + 1), h: px(fy1 - fy0 + 1), phase: phase(r) }),
        9 => {
            for (x, y) in pick_floor(range(r, 2, 4) as usize, r) {
                out.push(HazardDef { kind: HazardKind::Humo, x: px(x), y: px(y + 1) - 3.0 * TS, w: TS, h: 3.0 * TS, phase: phase(r) });
            }
        }
        _ => {}
    }
    // peligros extra del Sol y del signo del día
    let has = |out: &Vec<HazardDef>, k: HazardKind| out.iter().any(|h| h.kind == k);
    if opts.wind && !has(&out, HazardKind::Viento) {
        out.push(HazardDef { kind: HazardKind::Viento, x: 0.0, y: 0.0, w: px(g.w), h: px(g.h), phase: phase(r) });
    }
    if opts.arrows && !has(&out, HazardKind::Flechas) {
        out.push(HazardDef { kind: HazardKind::Flechas, x: px(fx0), y: px(fy0), w: px(fx1 - fx0 + 1), h: px(fy1 - fy0 + 1), phase: phase(r) });
    }
    if opts.meteors {
        out.push(HazardDef { kind: HazardKind::Meteoros, x: px(fx0), y: px(fy0), w: px(fx1 - fx0 + 1), h: px(fy1 - fy0 + 1), phase: phase(r) });
    }
    if opts.blades && !has(&out, HazardKind::Navajas) {
        for (x, y) in pick_floor(2, r) {
            out.push(HazardDef { kind: HazardKind::Navajas, x: px(x.saturating_sub(1)), y: px(y), w: px(3), h: TS, phase: phase(r) });
        }
    }
    out
}

fn doors_for(r: &mut Rng, l: &Layout, depth: u8, opts: RoomOpts) -> Vec<DoorPlan> {
    let n_doors = range(r, 2, 3) as usize;
    let n_doors = if opts.three_doors { 3 } else { n_doors };
    let mut rewards = Vec::new();
    for _ in 0..n_doors {
        let rw = pick_reward(r, &rewards, depth, opts);
        rewards.push(rw);
    }
    // con 2 puertas se usan las de los extremos
    let cols: Vec<usize> = if n_doors == 2 { vec![l.door_cols[0], l.door_cols[2]] } else { l.door_cols.clone() };
    rewards
        .iter()
        .zip(cols.iter())
        .map(|(rw, c)| DoorPlan { x: *c as f32 * TS + TS / 2.0, y: l.door_row as f32 * TS, reward: Some(*rw), exit: Exit::Sala })
        .collect()
}

/// Sala de combate: forma según el nivel, peligros y oleadas. Si una variante saliera sin camino a las
/// puertas o a los enemigos (no debería), se reintenta con la siguiente.
fn combat_room(r: &mut Rng, depth: u8, opts: RoomOpts) -> RoomPlan {
    let shapes = level_shapes(depth);
    let shape = shapes[(r.next_u32() as usize) % shapes.len()];
    for attempt in 0..30 {
        let mut l = match (shape, attempt) {
            (_, 29) => arena(r, 0, false, false), // red de seguridad
            (Shape::Pasillo, _) => pasillo(r, depth, opts.water || opts.floods),
            (Shape::Arena, _) => arena(r, depth, opts.water, opts.floods),
            (Shape::Descenso, _) => descenso(r, depth),
        };
        // las puertas siempre sobre piso firme y con aire encima
        for &c in &l.door_cols {
            for x in c.saturating_sub(1)..=c + 1 {
                l.g.set(x, l.door_row, SOLID);
                for y in l.door_row.saturating_sub(2)..l.door_row {
                    l.g.set(x, y, EMPTY);
                }
            }
        }
        let start = (((l.start.0 + 4.0) / TS) as usize, ((l.start.1 + 19.0) / TS) as usize);
        let reach = reachable(l.g.w, l.g.h, &l.g.t, start);
        let ok_door = l.door_cols.iter().all(|&c| reach[(l.door_row - 1) * l.g.w + c]);
        let (x0, x1, y0, y1) = l.fight;
        let ground: Vec<(usize, usize)> =
            (y0..=y1).flat_map(|y| (x0..=x1).map(move |x| (x, y))).filter(|&(x, y)| reach[y * l.g.w + x]).collect();
        let air: Vec<(usize, usize)> = (y0.saturating_sub(4).max(1)..y1.saturating_sub(1))
            .flat_map(|y| (x0..=x1).map(move |x| (x, y)))
            .filter(|&(x, y)| (y.saturating_sub(1)..=y + 1).all(|yy| l.g.get(x as i32, yy as i32) == EMPTY))
            .collect();
        if !ok_door || ground.len() < 4 || air.is_empty() {
            continue;
        }
        let wv = waves(r, depth, &ground, &air, opts.extra_spawn);
        let hz = if attempt == 29 { Vec::new() } else { hazards(r, depth, &l, &reach, opts) };
        let doors = doors_for(r, &l, depth, opts);
        let amb = vec![AmbushDef { x0: 0, x1: l.g.w - 1, y0: l.trigger_row, waves: wv }];
        let start = l.start;
        return RoomPlan { kind: RoomKind::Combate, shape, level: room_level(l.g, Vec::new(), depth, start, amb, hz), doors };
    }
    unreachable!("la arena de seguridad siempre es transitable")
}

/// Construye la sala `idx` del nivel `depth`.
pub fn build_room(seed: u64, depth: u8, idx: usize, opts: RoomOpts) -> RoomPlan {
    let kinds = level_rooms(seed, depth);
    let kind = kinds[idx.min(kinds.len() - 1)];
    let mut r = Rng::new(room_seed(seed, depth, idx));
    match kind {
        RoomKind::Combate => combat_room(&mut r, depth, opts),
        RoomKind::Paso => {
            // santuario cerrado con el altar
            let mut g = G::new(22, H);
            g.fill(0, 0, 22, 1, SOLID);
            g.fill(0, 0, 1, H, SOLID);
            g.fill(21, 0, 22, H, SOLID);
            g.fill(0, 9, 22, H, SOLID);
            g.fill(5, 5, 10, 6, PLAT);
            g.fill(13, 5, 18, 6, PLAT);
            let spawns = vec![spawn_at(SpawnKind::Altar, 7, 8)];
            let doors = vec![DoorPlan { x: 16.0 * TS + TS / 2.0, y: 9.0 * TS, reward: None, exit: Exit::Nivel }];
            RoomPlan { kind, shape: Shape::Arena, level: room_level(g, spawns, depth, (2.0 * TS + 4.0, 9.0 * TS - 20.0), Vec::new(), Vec::new()), doors }
        }
        RoomKind::Jefe => {
            let (w, tiles) = assemble(&[flat(4), to_vec(&BOSS_ARENA)]);
            let spawns = vec![spawn_at(SpawnKind::Boss, 4 + 14, 8)];
            let doors = if depth < LEVELS {
                vec![DoorPlan { x: (w - 4) as f32 * TS + TS / 2.0, y: 9.0 * TS, reward: Some(Reward::Huesos), exit: Exit::Nivel }]
            } else {
                Vec::new()
            };
            let mut level = room_level(G { w, h: H, t: tiles }, spawns, depth, (2.0 * TS + 4.0, 9.0 * TS - 20.0), Vec::new(), Vec::new());
            level.arena_x = 4;
            RoomPlan { kind, shape: Shape::Arena, level, doors }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifica con `reachable` que desde el inicio se llega a todas las puertas y a cada enemigo de tierra,
    /// que nada aparece dentro de un bloque y que los peligros no tapan el inicio ni las puertas.
    fn traversable(p: &RoomPlan) -> Result<(), String> {
        let l = &p.level;
        let start = start_cell(l);
        let reach = reachable(l.w, l.h, &l.tiles, start);
        let at = |x: usize, y: usize| reach.get(y * l.w + x).copied().unwrap_or(false);
        if !at(start.0, start.1) {
            return Err(format!("el inicio {start:?} no tiene piso"));
        }
        for d in &p.doors {
            let (tx, ty) = ((d.x / TS) as usize, (d.y / TS) as usize - 1);
            if !at(tx, ty) {
                return Err(format!("puerta inalcanzable en ({tx},{ty})"));
            }
        }
        for s in p.waves().iter().flatten().chain(l.spawns.iter()) {
            let tx = (s.x / TS) as i32;
            let ty = (s.y / TS) as i32 - 1;
            if l.get(tx, ty) != EMPTY && l.get(tx, ty) != WATER {
                return Err(format!("{:?} aparece dentro de un bloque en ({tx},{ty})", s.kind));
            }
            if !is_flyer(s.kind) && !matches!(s.kind, SpawnKind::Boss | SpawnKind::Altar) && !at(tx as usize, ty as usize) {
                return Err(format!("{:?} en ({tx},{ty}) no se puede alcanzar", s.kind));
            }
        }
        for h in &l.hazards {
            if matches!(h.kind, HazardKind::Navajas | HazardKind::Humo | HazardKind::Bandera) {
                let r = (h.x / TS) as usize..((h.x + h.w) / TS).ceil() as usize;
                if r.contains(&start.0) && ((h.y + h.h) / TS) as usize == start.1 + 1 {
                    return Err(format!("{:?} encima del inicio", h.kind));
                }
                for d in &p.doors {
                    if r.contains(&((d.x / TS) as usize)) && (h.y + h.h - d.y).abs() < 1.0 {
                        return Err(format!("{:?} sobre una puerta", h.kind));
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn templates_are_well_formed() {
        for (i, m) in MIDDLE.iter().enumerate() {
            for (y, row) in m.iter().enumerate() {
                assert_eq!(row.len(), 12, "bloque {i} fila {y}");
                let edge = if y >= 9 { b'#' } else { b'.' };
                assert_eq!(row.as_bytes()[0], edge, "bloque {i}: borde izquierdo de la fila {y}");
                assert_eq!(row.as_bytes()[11], edge, "bloque {i}: borde derecho de la fila {y}");
            }
        }
        assert!(BOSS_ARENA.iter().all(|r| r.len() == BOSS_ARENA[0].len()));
    }

    #[test]
    fn every_level_has_5_to_7_rooms_and_right_ending() {
        for seed in 0..300u64 {
            for depth in 1..=LEVELS {
                let rooms = level_rooms(seed, depth);
                assert!((5..=7).contains(&rooms.len()), "nivel {depth}: {} salas", rooms.len());
                let last = *rooms.last().unwrap();
                if depth % 3 == 0 {
                    assert_eq!(last, RoomKind::Jefe, "nivel {depth} debe cerrar con jefe");
                } else {
                    assert_eq!(last, RoomKind::Paso, "nivel {depth} debe cerrar con sala de paso");
                }
                assert!(rooms[..rooms.len() - 1].iter().all(|k| *k == RoomKind::Combate));
            }
        }
    }

    #[test]
    fn same_seed_same_rooms_and_rewards() {
        for seed in [1u64, 42, 0xdead_beef, u64::MAX] {
            for depth in 1..=LEVELS {
                for idx in 0..level_rooms(seed, depth).len() {
                    let a = build_room(seed, depth, idx, RoomOpts::default());
                    let b = build_room(seed, depth, idx, RoomOpts::default());
                    assert_eq!(a.level.tiles, b.level.tiles);
                    assert_eq!(a.doors, b.doors);
                    let sa: Vec<(f32, f32)> = a.waves().iter().flatten().map(|s| (s.x, s.y)).collect();
                    let sb: Vec<(f32, f32)> = b.waves().iter().flatten().map(|s| (s.x, s.y)).collect();
                    assert_eq!(sa, sb);
                }
            }
            assert_eq!(first_reward(seed), first_reward(seed));
        }
    }

    #[test]
    fn different_seeds_give_variety() {
        let a: Vec<Vec<u8>> = (0..5).map(|i| build_room(1, 1, i, RoomOpts::default()).level.tiles).collect();
        let b: Vec<Vec<u8>> = (0..5).map(|i| build_room(2, 1, i, RoomOpts::default()).level.tiles).collect();
        assert_ne!(a, b);
    }

    #[test]
    fn rooms_stay_traversable_with_every_sun_and_day_option() {
        let all = [
            RoomOpts { wind: true, arrows: true, meteors: true, ..RoomOpts::default() },
            RoomOpts { water: true, blades: true, ..RoomOpts::default() },
            RoomOpts { floods: true, blades: true, three_doors: true, ..RoomOpts::default() },
            RoomOpts { extra_spawn: Some(SpawnKind::Jaguar), more_codices: true, ..RoomOpts::default() },
            RoomOpts { extra_spawn: Some(SpawnKind::Eagle), floods: true, wind: true, meteors: true, water: true, arrows: true, blades: true, ..RoomOpts::default() },
        ];
        for o in all {
            for seed in 0..200u64 {
                for depth in 1..=LEVELS {
                    for idx in 0..level_rooms(seed, depth).len() {
                        let p = build_room(seed, depth, idx, o);
                        if let Err(e) = traversable(&p) {
                            panic!("{o:?} semilla {seed}, nivel {depth}, sala {idx}: {e}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn rooms_are_traversable_for_1000_seeds() {
        for seed in 0..1000u64 {
            for depth in 1..=LEVELS {
                for idx in 0..level_rooms(seed, depth).len() {
                    let p = build_room(seed, depth, idx, RoomOpts::default());
                    if let Err(e) = traversable(&p) {
                        panic!("semilla {seed}, nivel {depth}, sala {idx}: {e}");
                    }
                }
            }
        }
    }

    #[test]
    fn combat_rooms_offer_2_or_3_distinct_rewards() {
        for seed in 0..200u64 {
            let p = build_room(seed, 1, 0, RoomOpts::default());
            assert_eq!(p.kind, RoomKind::Combate);
            assert!((2..=3).contains(&p.doors.len()));
            let rw: Vec<Reward> = p.doors.iter().map(|d| d.reward.unwrap()).collect();
            for (i, a) in rw.iter().enumerate() {
                assert!(!rw[i + 1..].contains(a), "recompensas repetidas: {rw:?}");
            }
            assert!(p.doors.iter().all(|d| d.exit == Exit::Sala));
            assert!(!p.waves().is_empty() && p.waves().iter().all(|w| !w.is_empty()));
        }
    }

    #[test]
    fn blessings_are_common_and_pacts_start_at_level_2() {
        let rewards = |depth: u8| -> Vec<Reward> {
            (0..300u64).flat_map(|s| build_room(s, depth, 0, RoomOpts::default()).doors.into_iter().filter_map(|d| d.reward)).collect()
        };
        let l1 = rewards(1);
        assert!(l1.iter().any(|r| matches!(r, Reward::Bendicion(_))));
        assert!(!l1.contains(&Reward::Pacto), "no hay pactos en el nivel 1");
        assert!(rewards(4).contains(&Reward::Pacto));
        assert!(matches!(first_reward(5), Reward::Bendicion(_)));
    }

    #[test]
    fn village_options_change_doors_and_codices() {
        let three = RoomOpts { three_doors: true, ..RoomOpts::default() };
        assert!((0..100u64).all(|s| build_room(s, 1, 0, three).doors.len() == 3));
        let codices = |o: RoomOpts| -> usize {
            (0..400u64).map(|s| build_room(s, 2, 0, o).doors.iter().filter(|d| d.reward == Some(Reward::Codice)).count()).sum()
        };
        assert!(codices(RoomOpts { more_codices: true, ..RoomOpts::default() }) > codices(RoomOpts::default()));
    }

    #[test]
    fn every_level_breaks_the_classic_corridor() {
        for depth in 1..=LEVELS {
            let shapes = level_shapes(depth);
            assert!(shapes.iter().any(|s| *s != Shape::Pasillo), "nivel {depth}: necesita arena o descenso");
            // y cada forma listada aparece de verdad con alguna semilla
            for s in shapes {
                assert!((0..200u64).any(|seed| build_room(seed, depth, 0, RoomOpts::default()).shape == *s), "nivel {depth}: falta {s:?}");
            }
        }
    }

    #[test]
    fn descents_are_tall_and_end_in_a_chamber() {
        let p = (0..200u64).map(|s| build_room(s, 3, 0, RoomOpts::default())).find(|p| p.shape == Shape::Descenso).unwrap();
        assert!(p.level.h >= 28, "un descenso es alto: {}", p.level.h);
        assert_eq!(p.level.w, 20, "cabe en una pantalla de ancho");
        let amb = &p.level.ambushes[0];
        assert!(amb.y0 > 20, "la pelea empieza en la cámara del fondo");
        assert!(p.doors.iter().all(|d| d.y > 20.0 * TS));
        assert!(p.waves().iter().flatten().all(|s| s.y / TS >= amb.y0 as f32), "las oleadas salen en la cámara");
    }

    #[test]
    fn mictlan_rooms_have_roof_or_walls() {
        // nada de cielo abierto con piso de pasto: todas las salas del Mictlán están cerradas por arriba
        for seed in 0..100u64 {
            for depth in 1..=LEVELS {
                let p = build_room(seed, depth, 0, RoomOpts::default());
                let roof = (0..p.level.w as i32).filter(|x| p.level.get(*x, 0) == SOLID).count();
                assert!(roof * 10 >= p.level.w * 9, "nivel {depth}: sala sin techo");
                assert!(rooms_zone_ok(depth));
            }
        }
    }

    fn rooms_zone_ok(depth: u8) -> bool {
        // zonas 0–3 son del prólogo (selva con pasto y cielo azul en la 0)
        zone_for_level(depth) >= 4
    }

    #[test]
    fn each_level_places_its_own_hazard() {
        let kinds = |depth: u8| -> Vec<HazardKind> {
            (0..100u64).flat_map(|s| build_room(s, depth, 0, RoomOpts::default()).level.hazards.into_iter().map(|h| h.kind)).collect()
        };
        assert!(kinds(1).iter().any(|k| matches!(k, HazardKind::Corriente(_))), "río con corriente");
        assert!(kinds(2).contains(&HazardKind::Cerros));
        assert!(kinds(3).contains(&HazardKind::Navajas));
        assert!(kinds(4).contains(&HazardKind::Viento));
        assert!(kinds(5).contains(&HazardKind::Bandera));
        assert!(kinds(6).contains(&HazardKind::Flechas));
        assert!(kinds(9).contains(&HazardKind::Humo));
        // 7 (corazones) y 8 (oscuridad) son efectos globales: ver hazards.rs
        assert!(level_shapes(8).contains(&Shape::Pasillo) && has_water(8));
    }

    #[test]
    fn reachability_model_is_conservative() {
        // escalón de 3: inalcanzable con el modelo (el salto real llega justo, mejor no contar con él)
        let mut g = G::new(8, 6);
        g.fill(0, 5, 8, 6, SOLID);
        g.fill(4, 2, 8, 5, SOLID);
        let r = reachable(8, 6, &g.t, (1, 4));
        assert!(r[4 * 8 + 1] && !r[8 + 5]);
        // escalón de 2: sí
        let mut g = G::new(8, 6);
        g.fill(0, 5, 8, 6, SOLID);
        g.fill(4, 3, 8, 5, SOLID);
        let r = reachable(8, 6, &g.t, (1, 4));
        assert!(r[2 * 8 + 5]);
    }

    #[test]
    fn boss_and_passage_rooms() {
        for seed in 0..50u64 {
            for depth in 1..=LEVELS {
                let last = level_rooms(seed, depth).len() - 1;
                let p = build_room(seed, depth, last, RoomOpts::default());
                match p.kind {
                    RoomKind::Jefe => {
                        assert!(p.level.spawns.iter().any(|s| matches!(s.kind, SpawnKind::Boss)));
                        if depth == LEVELS {
                            assert!(p.doors.is_empty(), "el jefe final no tiene puerta: se gana");
                        } else {
                            assert_eq!(p.doors.len(), 1);
                            assert_eq!(p.doors[0].exit, Exit::Nivel);
                        }
                    }
                    RoomKind::Paso => {
                        assert_eq!(p.doors.len(), 1);
                        assert_eq!(p.doors[0].exit, Exit::Nivel);
                        assert!(p.waves().is_empty());
                    }
                    RoomKind::Combate => panic!("la última sala no puede ser de combate"),
                }
            }
        }
    }

    #[test]
    fn deeper_levels_have_more_and_harder_enemies() {
        let count = |depth: u8| -> usize { (0..100u64).map(|s| build_room(s, depth, 0, RoomOpts::default()).waves().iter().flatten().count()).sum() };
        assert!(count(8) > count(1));
        let kinds = |depth: u8| -> bool {
            (0..100u64).any(|s| build_room(s, depth, 0, RoomOpts::default()).waves().iter().flatten().any(|sp| matches!(sp.kind, SpawnKind::Tzitzimitl)))
        };
        assert!(!kinds(1), "el nivel 1 no tiene tzitzimime");
        assert!(kinds(6));
    }
}
