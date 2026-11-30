//! Mapa de tiles y diseño del nivel: Selva -> Templo -> Mictlán -> Arena de Tezcatlipoca.

use macroquad::prelude::*;


pub const TS: f32 = 16.0;
pub const EMPTY: u8 = 0;
pub const SOLID: u8 = 1;
pub const PLAT: u8 = 2;
pub const SPIKE: u8 = 3;
/// Agua (ríos del Mictlán): no es sólida; frena, deja nadar y puede llevar corriente.
pub const WATER: u8 = 4;

#[derive(Clone, Copy, Debug)]
pub enum SpawnKind {
    Skeleton,
    Bat,
    Tzitzimitl,
    Jaguar,
    Eagle,
    Shield,
    Archer,
    Boss,
    Feather,
    Cacao,
    Altar,
    /// Letrero del tutorial del prólogo (índice en `PROLOGUE_SIGNS`).
    Sign(u8),
}

/// Letreros del prólogo: enseñan el moveset antes del primer descenso.
pub const PROLOGUE_SIGNS: [&str; 7] = [
    "Flechas o A D: moverte. Espacio o W: saltar (mantén para saltar más alto).",
    "Z o J: atacar. Tres veces seguidas: combo con remate.",
    "C o L: esquivar. Esquiva justo antes del golpe: cámara lenta y contraataque.",
    "Abajo + Z: lanzar al aire. En el aire, Z: malabares.",
    "En el aire, abajo + Z: clavado con onda expansiva.",
    "F: frenesí cuando la barra roja se llene. Tab: tu build.",
    "Arriba o E frente a la puerta: entrar. Te espera Tamoanchan.",
];

/// Posición en píxeles: centro horizontal del tile, borde inferior del tile.
#[derive(Clone, Copy, Debug)]
pub struct Spawn {
    pub kind: SpawnKind,
    pub x: f32,
    pub y: f32,
}

/// Emboscada: al entrar se cierran muros en las columnas `x0` y `x1` y llegan oleadas.
#[derive(Clone, Debug)]
pub struct AmbushDef {
    pub x0: usize,
    pub x1: usize,
    /// Fila mínima (del jugador) para que empiece; 0 = cualquiera. En las salas de descenso la pelea
    /// empieza al llegar a la cámara de abajo.
    pub y0: usize,
    pub waves: Vec<Vec<Spawn>>,
}

/// Peligro propio de un nivel del Mictlán (ticket 009). Rectángulo en píxeles; `phase` desfasa su ciclo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HazardKind {
    /// Corriente del río Apanohuaya: empuja dentro del agua (`dir` ±1).
    Corriente(i8),
    /// Cerros que chocan: dos masas de roca entran desde las paredes a lo largo de una franja.
    Cerros,
    /// Navajas de obsidiana que brotan del suelo.
    Navajas,
    /// Ráfaga de viento de obsidiana para toda la sala.
    Viento,
    /// Estandarte (pantli): da escudo a los enemigos cercanos; se puede romper.
    Bandera,
    /// Lluvia de flechas sobre la sala.
    Flechas,
    /// Respiradero de humo que lanza una columna ardiente.
    Humo,
    /// Meteoros del Sol de Lluvia de fuego.
    Meteoros,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HazardDef {
    pub kind: HazardKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub phase: f32,
}

/// Número de serie para cada `Level` nuevo.
pub fn next_serial() -> u64 {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

pub struct Level {
    /// Identificador único de cada nivel construido (el terreno horneado sabe cuándo cambió la sala).
    pub serial: u64,
    pub w: usize,
    pub h: usize,
    pub tiles: Vec<u8>,
    pub spawns: Vec<Spawn>,
    pub start: Vec2,
    /// Columna (tile) donde empieza cada zona.
    pub zone_starts: [usize; 4],
    /// Zona fija para toda la sala (salas del descenso); `None` en el nivel lineal.
    pub zone: Option<usize>,
    /// Columna que se cierra al entrar a la arena.
    pub gate_x: usize,
    pub arena_x: usize,
    pub ambushes: Vec<AmbushDef>,
    pub hazards: Vec<HazardDef>,
}

impl Level {
    pub fn get(&self, tx: i32, ty: i32) -> u8 {
        if tx < 0 || tx >= self.w as i32 {
            return SOLID;
        }
        if ty < 0 || ty >= self.h as i32 {
            return EMPTY;
        }
        self.tiles[ty as usize * self.w + tx as usize]
    }
    pub fn set(&mut self, tx: usize, ty: usize, t: u8) {
        if tx < self.w && ty < self.h {
            self.tiles[ty * self.w + tx] = t;
        }
    }
    pub fn tile_at(&self, px: f32, py: f32) -> u8 {
        self.get((px / TS).floor() as i32, (py / TS).floor() as i32)
    }
    pub fn solid_at(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == SOLID
    }
    pub fn zone_at_tile(&self, tx: i32) -> usize {
        if let Some(z) = self.zone {
            return z;
        }
        let mut z = 0;
        for (i, s) in self.zone_starts.iter().enumerate() {
            if tx >= *s as i32 {
                z = i;
            }
        }
        z
    }
    pub fn width_px(&self) -> f32 {
        self.w as f32 * TS
    }
    pub fn height_px(&self) -> f32 {
        self.h as f32 * TS
    }
    pub fn set_gate(&mut self, closed: bool) {
        for ty in 0..9 {
            self.set(self.gate_x, ty, if closed { SOLID } else { EMPTY });
        }
    }
}

struct B {
    w: usize,
    h: usize,
    tiles: Vec<u8>,
    spawns: Vec<Spawn>,
}

impl B {
    fn ground(&mut self, x0: usize, x1: usize, top: usize) {
        for x in x0..x1 {
            for y in top..self.h {
                self.tiles[y * self.w + x] = SOLID;
            }
        }
    }
    fn plat(&mut self, x: usize, y: usize, len: usize) {
        for i in x..x + len {
            self.tiles[y * self.w + i] = PLAT;
        }
    }
    fn spikes(&mut self, x0: usize, x1: usize, y: usize) {
        for x in x0..x1 {
            self.tiles[y * self.w + x] = SPIKE;
        }
    }
    /// `ty` = fila del tile donde "está parado" el objeto (su borde inferior es el piso).
    fn put(&mut self, kind: SpawnKind, tx: usize, ty: usize) {
        self.spawns.push(Spawn { kind, x: tx as f32 * TS + TS / 2.0, y: (ty + 1) as f32 * TS });
    }
}

pub fn build() -> Level {
    use SpawnKind::*;
    let (w, h) = (230, 12);
    let mut b = B { w, h, tiles: vec![EMPTY; w * h], spawns: Vec::new() };

    // ------------------------------------------------ ZONA 1: SELVA
    b.ground(0, 12, 9);
    b.put(Altar, 3, 8);
    b.plat(8, 6, 3);
    b.put(Feather, 9, 5);
    b.ground(12, 20, 8);
    b.put(Skeleton, 16, 7);
    b.ground(20, 23, 10);
    b.spikes(20, 23, 9);
    b.ground(23, 34, 9);
    b.plat(25, 7, 3);
    b.put(Jaguar, 29, 8);
    b.put(Bat, 32, 4);
    b.plat(35, 8, 1);
    b.ground(37, 50, 9);
    b.plat(40, 7, 4);
    b.put(Skeleton, 44, 8);
    b.put(Skeleton, 47, 8);
    b.put(Bat, 43, 3);
    b.ground(50, 53, 7);
    b.ground(53, 62, 9);
    b.plat(53, 5, 3);
    b.put(Feather, 54, 4);
    b.put(Bat, 56, 4);
    b.put(Cacao, 57, 8);
    b.put(Altar, 60, 8);

    // ------------------------------------------------ ZONA 2: TEMPLO
    b.ground(62, 66, 9);
    b.ground(66, 70, 7);
    b.put(Tzitzimitl, 68, 3);
    b.ground(70, 74, 5);
    b.put(Archer, 72, 4);
    b.ground(74, 78, 7);
    b.put(Skeleton, 76, 6);
    b.ground(78, 86, 9);
    b.spikes(80, 83, 8);
    b.put(Skeleton, 85, 8);
    b.ground(86, 88, 9);
    b.plat(89, 7, 2);
    b.put(Eagle, 88, 3);
    b.put(Cacao, 90, 6);
    b.ground(91, 100, 9);
    b.plat(93, 6, 3);
    b.plat(97, 4, 3);
    b.put(Tzitzimitl, 95, 3);
    b.put(Shield, 96, 8);
    b.ground(100, 104, 7);
    b.plat(102, 5, 2);
    b.put(Feather, 102, 4);
    b.ground(104, 110, 9);
    b.put(Bat, 106, 4);
    b.put(Skeleton, 108, 8);
    b.ground(110, 124, 9);
    b.plat(115, 6, 3);
    b.put(Tzitzimitl, 117, 3);
    b.put(Skeleton, 119, 8);
    b.put(Skeleton, 121, 8);
    b.put(Altar, 122, 8);

    // ------------------------------------------------ ZONA 3: MICTLÁN
    b.ground(124, 130, 9);
    b.ground(130, 132, 10);
    b.spikes(130, 132, 9);
    b.ground(132, 140, 9);
    b.put(Bat, 134, 3);
    b.put(Bat, 137, 5);
    b.put(Skeleton, 138, 8);
    b.plat(141, 8, 2);
    b.plat(144, 7, 2);
    b.put(Cacao, 145, 6);
    b.plat(147, 8, 2);
    b.ground(150, 160, 9);
    b.put(Tzitzimitl, 153, 4);
    b.put(Skeleton, 156, 8);
    b.ground(160, 164, 7);
    b.plat(162, 5, 2);
    b.put(Feather, 162, 4);
    b.ground(164, 172, 9);
    b.spikes(166, 168, 8);
    b.put(Archer, 170, 8);
    b.put(Bat, 168, 4);
    b.ground(172, 176, 8);
    b.put(Cacao, 174, 7);
    b.ground(176, 186, 9);
    b.put(Tzitzimitl, 180, 3);
    b.put(Tzitzimitl, 184, 4);
    b.put(Jaguar, 182, 8);
    b.plat(187, 8, 2);
    b.plat(190, 6, 2);
    b.put(Eagle, 191, 2);
    b.plat(193, 8, 2);
    b.ground(196, 208, 9);
    b.put(Cacao, 196, 8);
    b.put(Bat, 198, 4);
    b.put(Bat, 200, 3);
    b.put(Skeleton, 202, 8);
    b.put(Altar, 205, 8);

    // ------------------------------------------------ ZONA 4: ARENA DE TEZCATLIPOCA
    b.ground(208, 230, 9);
    b.plat(212, 6, 3);
    b.plat(219, 5, 3);
    b.plat(225, 6, 3);
    b.put(Boss, 222, 8);

    let sp = |kind: SpawnKind, tx: usize, ty: usize| Spawn { kind, x: tx as f32 * TS + TS / 2.0, y: (ty + 1) as f32 * TS };
    let ambushes = vec![
        AmbushDef {
            x0: 37,
            x1: 50,
            y0: 0,
            waves: vec![
                vec![sp(Skeleton, 40, 8), sp(Skeleton, 46, 8), sp(Jaguar, 48, 8)],
                vec![sp(Jaguar, 39, 8), sp(Bat, 42, 3), sp(Bat, 46, 3), sp(Skeleton, 44, 8), sp(Shield, 47, 8)],
            ],
        },
        AmbushDef {
            x0: 110,
            x1: 124,
            y0: 0,
            waves: vec![
                vec![sp(Eagle, 113, 4), sp(Skeleton, 114, 8), sp(Skeleton, 118, 8), sp(Archer, 121, 8)],
                vec![sp(Shield, 113, 8), sp(Shield, 120, 8), sp(Jaguar, 117, 8), sp(Tzitzimitl, 116, 3)],
                vec![sp(Jaguar, 112, 8), sp(Jaguar, 121, 8), sp(Archer, 116, 5), sp(Eagle, 118, 3), sp(Skeleton, 114, 8)],
            ],
        },
        AmbushDef {
            x0: 150,
            x1: 160,
            y0: 0,
            waves: vec![
                vec![sp(Skeleton, 152, 8), sp(Skeleton, 157, 8), sp(Bat, 153, 3), sp(Bat, 156, 3), sp(Bat, 158, 4)],
                vec![sp(Jaguar, 152, 8), sp(Shield, 157, 8), sp(Eagle, 154, 3), sp(Eagle, 158, 3)],
                vec![sp(Tzitzimitl, 152, 3), sp(Tzitzimitl, 158, 3), sp(Archer, 151, 8), sp(Jaguar, 156, 8), sp(Shield, 158, 8)],
            ],
        },
    ];

    Level {
        serial: next_serial(),
        w,
        h,
        tiles: b.tiles,
        spawns: b.spawns,
        start: vec2(1.0 * TS + 4.0, 8.0 * TS - 20.0),
        zone_starts: [0, 62, 124, 208],
        zone: None,
        gate_x: 207,
        arena_x: 210,
        ambushes,
        hazards: Vec::new(),
    }
}

/// Prólogo jugable (decisión P9): la selva y el templo del nivel lineal, con letreros de tutorial,
/// una sola emboscada y una puerta a Tamoanchan al final. Sin jefe.
pub fn build_prologue() -> Level {
    let full = build();
    let w = 124;
    let mut tiles = vec![EMPTY; w * full.h];
    for y in 0..full.h {
        for x in 0..w {
            tiles[y * w + x] = full.tiles[y * full.w + x];
        }
    }
    let limit = (w - 6) as f32 * TS;
    let mut spawns: Vec<Spawn> = full
        .spawns
        .iter()
        .copied()
        .filter(|s| s.x < limit && !matches!(s.kind, SpawnKind::Boss | SpawnKind::Altar))
        .collect();
    let sign = |i: u8, tx: usize, ty: usize| Spawn { kind: SpawnKind::Sign(i), x: tx as f32 * TS + TS / 2.0, y: (ty + 1) as f32 * TS };
    spawns.extend([sign(0, 5, 8), sign(1, 10, 8), sign(2, 25, 8), sign(3, 33, 8), sign(4, 54, 8), sign(5, 64, 8), sign(6, 114, 8)]);
    spawns.push(Spawn { kind: SpawnKind::Altar, x: 3.0 * TS + TS / 2.0, y: 9.0 * TS });
    Level {
        serial: next_serial(),
        w,
        h: full.h,
        tiles,
        spawns,
        start: full.start,
        zone_starts: [0, 62, 1000, 1000],
        zone: None,
        gate_x: 0,
        arena_x: w + 100,
        ambushes: full.ambushes.into_iter().take(1).collect(),
        hazards: Vec::new(),
    }
}

/// Columna de la puerta del prólogo hacia Tamoanchan.
pub const PROLOGUE_EXIT_X: usize = 119;
