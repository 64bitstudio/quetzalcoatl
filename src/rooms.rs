//! Generador de salas del descenso (ticket 003, HU-1 y decisión técnica 2 de
//! `docs/definiciones/roguelite-mictlan.md`).
//!
//! - Cada nivel del Mictlán (1–9) tiene 5–7 salas y termina en una sala de paso, o de jefe en 3, 6 y 9.
//! - Las salas se arman con bloques de 12×12 hechos a mano cuyos bordes siempre son piso plano en la fila 9,
//!   así cualquier combinación encaja y se puede recorrer sin doble salto.
//! - Todo sale de `room_seed(semilla, nivel, sala)`: la misma semilla da las mismas salas y recompensas,
//!   sin importar qué puertas elija el jugador.
//!
//! Este módulo es puro (sin gráficos) para poder probarlo a fondo.

use macroquad::prelude::vec2;

use crate::boons::{God, GODS};
use crate::level::{AmbushDef, Level, Spawn, SpawnKind, EMPTY, PLAT, SOLID, SPIKE, TS};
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

/// Arte de zona que usa cada nivel hasta que existan los biomas propios (ticket 009).
pub fn zone_for_level(depth: u8) -> usize {
    match depth {
        1 | 2 => 0,
        3..=5 => 1,
        6..=8 => 2,
        _ => 3,
    }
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
}

pub struct RoomPlan {
    pub kind: RoomKind,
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

fn ground_row(tiles: &[u8], w: usize, x: usize) -> Option<usize> {
    let mut top = None;
    for y in (0..H).rev() {
        if tiles[y * w + x] == SOLID {
            top = Some(y);
        } else {
            break;
        }
    }
    top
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
    p
}

fn waves(r: &mut Rng, depth: u8, tiles: &[u8], w: usize, x_lo: usize, x_hi: usize) -> Vec<Vec<Spawn>> {
    let pool = pool(depth);
    let n_waves = (1 + depth as u32 / 3 + range(r, 0, 1)).min(3);
    let mut out = Vec::new();
    for _ in 0..n_waves {
        let per = (2 + depth as u32 / 2 + range(r, 0, 1)).min(7);
        let mut wave = Vec::new();
        for _ in 0..per {
            let kind = pool[(r.next_u32() as usize) % pool.len()];
            let flyer = matches!(kind, SpawnKind::Bat | SpawnKind::Eagle | SpawnKind::Tzitzimitl);
            for _ in 0..40 {
                let tx = range(r, x_lo as u32, x_hi as u32) as usize;
                if flyer {
                    let ty = range(r, 2, 4) as usize;
                    if tiles[ty * w + tx] == EMPTY {
                        wave.push(spawn_at(kind, tx, ty));
                        break;
                    }
                } else if let Some(g) = ground_row(tiles, w, tx) {
                    if g >= 1 && tiles[(g - 1) * w + tx] == EMPTY {
                        wave.push(spawn_at(kind, tx, g - 1));
                        break;
                    }
                }
            }
        }
        out.push(wave);
    }
    out
}

fn room_level(w: usize, tiles: Vec<u8>, spawns: Vec<Spawn>, depth: u8, boss: bool, ambushes: Vec<AmbushDef>) -> Level {
    Level {
        w,
        h: H,
        tiles,
        spawns,
        start: vec2(2.0 * TS + 4.0, 9.0 * TS - 20.0),
        zone_starts: [0, 0, 0, 0],
        zone: Some(zone_for_level(depth)),
        gate_x: 0,
        arena_x: if boss { 4 } else { w + 100 },
        ambushes,
    }
}

/// Construye la sala `idx` del nivel `depth`.
pub fn build_room(seed: u64, depth: u8, idx: usize, opts: RoomOpts) -> RoomPlan {
    let kinds = level_rooms(seed, depth);
    let kind = kinds[idx.min(kinds.len() - 1)];
    let mut r = Rng::new(room_seed(seed, depth, idx));
    match kind {
        RoomKind::Combate => {
            let n_mid = range(&mut r, 2, 3) as usize;
            let mut parts = vec![flat(8)];
            for _ in 0..n_mid {
                parts.push(to_vec(&MIDDLE[(r.next_u32() as usize) % MIDDLE.len()]));
            }
            parts.push(flat(16));
            let (w, tiles) = assemble(&parts);
            let wv = waves(&mut r, depth, &tiles, w, 9, w - 3);
            // puertas hacia la siguiente sala, con recompensa visible
            let n_doors = range(&mut r, 2, 3) as usize;
            let n_doors = if opts.three_doors { 3 } else { n_doors };
            let mut rewards = Vec::new();
            for _ in 0..n_doors {
                let rw = pick_reward(&mut r, &rewards, depth, opts);
                rewards.push(rw);
            }
            let end_x = w - 16;
            let cols = [end_x + 3, end_x + 8, end_x + 13];
            let doors = rewards
                .iter()
                .zip(cols.iter())
                .map(|(rw, c)| DoorPlan { x: *c as f32 * TS + TS / 2.0, y: 9.0 * TS, reward: Some(*rw), exit: Exit::Sala })
                .collect();
            let amb = vec![AmbushDef { x0: 0, x1: w - 1, waves: wv }];
            RoomPlan { kind, level: room_level(w, tiles, Vec::new(), depth, false, amb), doors }
        }
        RoomKind::Paso => {
            let (w, tiles) = assemble(&[flat(22)]);
            let spawns = vec![spawn_at(SpawnKind::Altar, 7, 8)];
            let doors = vec![DoorPlan { x: 16.0 * TS + TS / 2.0, y: 9.0 * TS, reward: None, exit: Exit::Nivel }];
            RoomPlan { kind, level: room_level(w, tiles, spawns, depth, false, Vec::new()), doors }
        }
        RoomKind::Jefe => {
            let (w, tiles) = assemble(&[flat(4), to_vec(&BOSS_ARENA)]);
            let spawns = vec![spawn_at(SpawnKind::Boss, 4 + 14, 8)];
            let doors = if depth < LEVELS {
                vec![DoorPlan { x: (w - 4) as f32 * TS + TS / 2.0, y: 9.0 * TS, reward: Some(Reward::Huesos), exit: Exit::Nivel }]
            } else {
                Vec::new()
            };
            RoomPlan { kind, level: room_level(w, tiles, spawns, depth, true, Vec::new()), doors }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifica que una sala se puede recorrer con el moveset base (salto ≈ 3.7 tiles de largo, 3 de alto):
    /// huecos sin piso ni plataforma ≤ 3, escalones de subida ≤ 2, y todo aparece sobre algo y fuera de bloques.
    fn traversable(p: &RoomPlan) -> Result<(), String> {
        let l = &p.level;
        let g = |x: i32| ground_row(&l.tiles, l.w, x as usize);
        let mut run = 0;
        for x in 0..l.w as i32 {
            let has_floor = g(x).is_some() || (0..l.h as i32).any(|y| l.get(x, y) == PLAT);
            run = if has_floor { 0 } else { run + 1 };
            if run > 3 {
                return Err(format!("hueco > 3 tiles en la columna {x}"));
            }
            if x + 1 < l.w as i32 {
                if let (Some(a), Some(b)) = (g(x), g(x + 1)) {
                    if (a as i32 - b as i32).abs() > 2 {
                        return Err(format!("escalón de {} tiles en la columna {x}", a as i32 - b as i32));
                    }
                }
            }
        }
        for s in p.waves().iter().flatten().chain(l.spawns.iter()) {
            let tx = (s.x / TS) as i32;
            let ty = (s.y / TS) as i32 - 1;
            if l.get(tx, ty) != EMPTY {
                return Err(format!("{:?} aparece dentro de un bloque en ({tx},{ty})", s.kind));
            }
            let flyer = matches!(s.kind, SpawnKind::Bat | SpawnKind::Eagle | SpawnKind::Tzitzimitl);
            let below = l.get(tx, ty + 1);
            if !flyer && below != SOLID && below != PLAT {
                return Err(format!("{:?} flota en ({tx},{ty})", s.kind));
            }
        }
        for d in &p.doors {
            let tx = (d.x / TS) as i32;
            if l.get(tx, 9) != SOLID || l.get(tx, 8) != EMPTY {
                return Err(format!("puerta sin piso en la columna {tx}"));
            }
        }
        // el jugador empieza sobre piso
        let sx = ((l.start.x + 4.0) / TS) as i32;
        if l.get(sx, 9) != SOLID {
            return Err("el inicio no tiene piso".into());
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
