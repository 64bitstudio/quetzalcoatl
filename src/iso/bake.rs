//! Horneado de una unidad: trazado de rayos isométrico con sol, sombras, oclusión ambiental y agua (del piloto
//! aprobado, `tools/piloto-iso/`).
use super::mat::*;
use super::{fbm, hash3, mix, mul, noise, ray_origin, Voxels, C3, UNIT, VIEW, ZMAX};

/// Dirección hacia el sol (fija; el día y la noche tiñen después).
pub const SUN: [f32; 3] = [-0.42, 0.62, 0.66];

/// Una unidad horneada: color y profundidad en píxeles internos, ubicada en coordenadas globales de pantalla.
pub struct Baked {
    pub ux: i32,
    pub uy: i32,
    /// Esquina superior izquierda en pantalla global.
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
    pub color: Vec<[u8; 3]>,
    /// Clave de profundidad `x + y + z` (mayor = más cerca); `NEG_INFINITY` donde la unidad no dibuja.
    pub key: Vec<f32>,
    /// Milisegundos de CPU que tomó.
    pub ms: f32,
}

impl Baked {
    pub fn bytes(&self) -> usize {
        self.color.len() * 3 + self.key.len() * 4
    }
    /// Huella para comparar dos horneados (pruebas de determinismo).
    #[cfg(test)]
    pub fn digest(&self) -> u64 {
        let mut h: u64 = 1469598103934665603;
        for (c, k) in self.color.iter().zip(&self.key) {
            for b in c.iter().copied().chain(k.to_bits().to_le_bytes()) {
                h = (h ^ b as u64).wrapping_mul(1099511628211);
            }
        }
        h
    }
}

pub struct Hit {
    pub t: f32,
    pub cell: [i32; 3],
    pub axis: usize,
    pub mat: u8,
}

/// Recorre la rejilla de vóxeles (DDA) hasta el primer sólido. `see_water`: el agua cuenta como sólido;
/// `see_fire`: el fuego también (los rayos de sombra lo atraviesan).
pub fn march(w: &dyn Voxels, o: [f32; 3], d: [f32; 3], tmax: f32, see_water: bool, see_fire: bool, ztop: i32) -> Option<Hit> {
    let mut cell = [o[0].floor() as i32, o[1].floor() as i32, o[2].floor() as i32];
    let mut step = [0i32; 3];
    let mut tm = [f32::INFINITY; 3];
    let mut td = [f32::INFINITY; 3];
    for a in 0..3 {
        if d[a] > 0.0 {
            step[a] = 1;
            td[a] = 1.0 / d[a];
            tm[a] = (cell[a] as f32 + 1.0 - o[a]) / d[a];
        } else if d[a] < 0.0 {
            step[a] = -1;
            td[a] = -1.0 / d[a];
            tm[a] = (o[a] - cell[a] as f32) / -d[a];
        }
    }
    loop {
        let a = if tm[0] <= tm[1] && tm[0] <= tm[2] { 0 } else if tm[1] <= tm[2] { 1 } else { 2 };
        let t = tm[a];
        if t > tmax {
            return None;
        }
        cell[a] += step[a];
        tm[a] += td[a];
        if cell[2] < 0 || (step[2] > 0 && cell[2] >= ztop) {
            return None;
        }
        let m = w.get(cell[0], cell[1], cell[2]);
        if m != AIR && (see_water || m != WATER) && (see_fire || m != FIRE) {
            return Some(Hit { t, cell, axis: a, mat: m });
        }
    }
}

pub fn albedo(m: u8, c: [i32; 3], axis: usize) -> C3 {
    let h = hash3(c[0], c[1], c[2]);
    let (x, y, z) = (c[0], c[1], c[2]);
    let v = if m == GRASS || m == STUCCO { 0.97 + 0.06 * h } else { 0.93 + 0.14 * h };
    let base: C3 = match m {
        GRASS => {
            let n = fbm(x as f32 * 0.035, y as f32 * 0.035);
            let g = mix([0.36, 0.56, 0.18], [0.58, 0.70, 0.24], n);
            if h > 0.9 {
                [0.30, 0.47, 0.15]
            } else if h < 0.03 {
                [0.85, 0.80, 0.45]
            } else {
                g
            }
        }
        DIRT => [0.60, 0.46, 0.30],
        PATH => [0.74, 0.63, 0.46],
        SAND => [0.86, 0.78, 0.56],
        MUD => [0.44, 0.40, 0.30],
        SOIL => [0.36, 0.27, 0.18],
        STUCCO => {
            if axis == 2 && ((x / 6 + y / 6) % 2 == 0) {
                [0.88, 0.85, 0.77]
            } else {
                [0.92, 0.89, 0.80]
            }
        }
        STONE => {
            // hiladas de sillares desfasadas
            let along = if axis == 0 { y } else { x };
            let joint = z % 3 == 0 || (along + (z / 3) * 2).rem_euclid(5) == 0;
            let s = if axis == 2 { [0.66, 0.62, 0.53] } else { [0.62, 0.58, 0.49] };
            if joint && axis != 2 {
                mul(s, 0.78)
            } else {
                mix(s, [0.55, 0.60, 0.45], (fbm(x as f32 * 0.2, (y + z) as f32 * 0.2) - 0.5).max(0.0) * 0.8)
            }
        }
        STAIR => {
            if axis == 2 {
                [0.80, 0.77, 0.70]
            } else {
                [0.55, 0.52, 0.47]
            }
        }
        RED => [0.72, 0.16, 0.11],
        BLUE => [0.16, 0.40, 0.74],
        WHITE => [0.95, 0.94, 0.90],
        THATCH => {
            if (z + x) % 2 == 0 {
                [0.80, 0.66, 0.38]
            } else {
                [0.70, 0.56, 0.31]
            }
        }
        WOOD => [0.46, 0.31, 0.18],
        LEAF => [0.20, 0.42, 0.14],
        LEAF2 => [0.34, 0.58, 0.19],
        TRUNK => [0.36, 0.26, 0.18],
        MAIZE => [0.48, 0.64, 0.20],
        TASSEL => [0.90, 0.78, 0.38],
        REED => [0.50, 0.60, 0.26],
        MAGUEY => [0.40, 0.60, 0.52],
        ADOBE => [0.80, 0.64, 0.44],
        FLOWER => [0.98, 0.58, 0.08],
        DOOR => [0.10, 0.07, 0.06],
        POT => [0.66, 0.36, 0.20],
        MAT => {
            if (x + y) % 2 == 0 {
                [0.82, 0.70, 0.45]
            } else {
                [0.70, 0.57, 0.34]
            }
        }
        RING => [1.0, 0.86, 0.35],
        DRY => mix([0.72, 0.62, 0.38], [0.62, 0.58, 0.32], fbm(x as f32 * 0.05, y as f32 * 0.05)),
        NEEDLES => mix([0.34, 0.38, 0.18], [0.46, 0.36, 0.20], fbm(x as f32 * 0.06, y as f32 * 0.06)),
        JUNGLE => mix([0.20, 0.52, 0.16], [0.30, 0.62, 0.20], fbm(x as f32 * 0.04, y as f32 * 0.04)),
        OAK => [0.16, 0.34, 0.13],
        JUNGLE_LEAF => [0.12, 0.44, 0.16],
        NOPAL => {
            if h > 0.85 {
                [0.70, 0.74, 0.50]
            } else {
                [0.36, 0.56, 0.36]
            }
        }
        TUNA => [0.82, 0.18, 0.30],
        PINE => [0.12, 0.30, 0.16],
        MESQUITE => [0.46, 0.56, 0.26],
        BARK => [0.56, 0.54, 0.48],
        SNOW => [0.95, 0.97, 1.0],
        STONE_DARK => [0.46, 0.43, 0.38],
        BASALT => [0.34, 0.33, 0.33],
        SHELL => [0.97, 0.94, 0.86],
        GOLD_DULL => [0.80, 0.64, 0.28],
        FEATHER_GREEN => [0.10, 0.56, 0.40],
        VOID => [0.02, 0.015, 0.03],
        ROCK => {
            let n = fbm(x as f32 * 0.15, (y + z) as f32 * 0.15);
            mix([0.50, 0.48, 0.45], [0.62, 0.60, 0.55], n)
        }
        _ => [1.0, 0.0, 1.0],
    };
    mul(base, v)
}

fn solid_for_ao(m: u8) -> bool {
    m != AIR && m != WATER && m != FIRE
}

/// Luz de una cara visible: cielo con oclusión ambiental más sol con sombra proyectada.
/// Como [`shade`]; con `soft`, un vecino de un solo vóxel de alto no oscurece (relieve natural en escalones).
pub fn shade_soft(w: &dyn Voxels, alb: C3, c: [i32; 3], axis: usize, p: [f32; 3], ztop: i32, soft: bool) -> C3 {
    let mut q = c;
    q[axis] += 1;
    let (a1, a2) = match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let mut occ = 0.0f32;
    for (da, db, wgt) in [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 0.5), (-1, -1, 0.5), (1, -1, 0.5), (-1, 1, 0.5)] {
        let mut r = q;
        r[a1] += da;
        r[a2] += db;
        if solid_for_ao(w.get(r[0], r[1], r[2])) && !(soft && !solid_for_ao(w.get(r[0], r[1], r[2] + 1))) {
            occ += wgt;
        }
    }
    let mut big = 0.0f32;
    for (dx, dy) in [(4, 0), (-4, 0), (0, 4), (0, -4)] {
        let m = w.get(q[0] + dx, q[1] + dy, q[2] + 2);
        if m != AIR && m != WATER {
            big += 1.0;
        }
    }
    let ao = (1.0 - 0.085 * occ - 0.06 * big).max(0.35);
    let mut n = [0.0f32; 3];
    n[axis] = 1.0; // la cámara solo ve caras +x, +y, +z
    let ndl = (n[0] * SUN[0] + n[1] * SUN[1] + n[2] * SUN[2]).max(0.0);
    let mut sh = 1.0;
    if ndl > 0.0 {
        // en relieve natural el rayo de sombra sale un vóxel más arriba: un escalón de uno no da sombra
        let lift = if soft { 1.05 } else { 0.0 };
        let o = [p[0] + n[0] * 0.02, p[1] + n[1] * 0.02, p[2] + n[2] * 0.02 + lift];
        if march(w, o, SUN, 160.0, false, false, ztop).is_some() {
            sh = 0.0;
        }
    }
    let sky = if axis == 2 { 1.0 } else { 0.78 };
    let amb = [0.50 * sky, 0.56 * sky, 0.70 * sky];
    let sun = [1.05, 0.97, 0.82];
    let mut out = [0.0; 3];
    for i in 0..3 {
        out[i] = alb[i] * (amb[i] * ao + sun[i] * 0.78 * ndl * sh * (0.6 + 0.4 * ao));
    }
    out
}

/// Suelos naturales: sus escalones bajos se leen como pendiente.
fn natural_ground(m: u8) -> bool {
    matches!(m, GRASS | DRY | NEEDLES | JUNGLE | SAND | MUD | DIRT | ROCK | SOIL | SNOW)
}

fn surface(w: &dyn Voxels, hit: &Hit, o: [f32; 3], d: [f32; 3], ztop: i32) -> C3 {
    let p = [o[0] + d[0] * hit.t, o[1] + d[1] * hit.t, o[2] + d[2] * hit.t];
    let c = hit.cell;
    // costado de un escalón de un solo vóxel en suelo natural: se ilumina como la cara de arriba (pendiente
    // suave), un poco más oscuro, en vez de como pared (ticket 061: si no, el relieve se llena de rayas oscuras)
    if hit.axis != 2 && natural_ground(hit.mat) && w.get(c[0], c[1], c[2] + 1) == AIR {
        let mut q = c;
        q[hit.axis] += 1;
        if solid_for_ao(w.get(q[0], q[1], q[2] - 1)) {
            let top = [p[0], p[1], c[2] as f32 + 1.0];
            return mul(shade_soft(w, albedo(hit.mat, c, 2), c, 2, top, ztop, true), 0.9);
        }
    }
    let soft = hit.axis == 2 && natural_ground(hit.mat);
    shade_soft(w, albedo(hit.mat, c, hit.axis), c, hit.axis, p, ztop, soft)
}

fn water(w: &dyn Voxels, hit: &Hit, o: [f32; 3], d: [f32; 3], ztop: i32) -> C3 {
    let p = [o[0] + d[0] * hit.t, o[1] + d[1] * hit.t, o[2] + d[2] * hit.t];
    let (x, y) = (hit.cell[0], hit.cell[1]);
    let dl = w.to_land(x, y);
    let o2 = [p[0] + d[0] * 0.01, p[1] + d[1] * 0.01, p[2] + d[2] * 0.01];
    let under = march(w, o2, d, 40.0, false, false, ztop);
    let (bottom, depth) = match &under {
        Some(h) => (surface(w, h, o2, d, ztop), h.t),
        None => ([0.1, 0.3, 0.4], 30.0),
    };
    let wc = mix([0.30, 0.78, 0.78], [0.10, 0.42, 0.66], (depth / 9.0).min(1.0));
    let mut col = mix(mul(bottom, 0.9), wc, 1.0 - (-depth * 0.55).exp() * 0.85);
    let sh = if march(w, [p[0], p[1], p[2] + 0.02], SUN, 160.0, false, false, ztop).is_some() { 0.62 } else { 1.0 };
    col = mul(col, sh);
    // destellos
    let wv = noise(p[0] * 0.35 + p[1] * 0.12, p[1] * 0.35 - p[0] * 0.05);
    let wv2 = noise(p[0] * 0.9, p[1] * 0.9 + 3.0);
    if wv > 0.76 && wv2 > 0.62 {
        col = mix(col, [0.85, 0.97, 1.0], 0.22 * sh);
    }
    // espuma en la orilla
    if dl <= 1 && hash3(x, y, (p[0] * 2.0) as i32) > 0.35 {
        col = mix(col, [0.95, 0.98, 0.95], 0.55);
    }
    // lirios
    if (2..16).contains(&dl) && fbm(p[0] * 0.06, p[1] * 0.06) > 0.44 {
        let (gx, gy) = ((p[0] / 3.0).floor() as i32, (p[1] / 3.0).floor() as i32);
        let (cx, cy) = (gx as f32 * 3.0 + 0.5 + hash3(gx, gy, 21) * 2.0, gy as f32 * 3.0 + 0.5 + hash3(gx, gy, 22) * 2.0);
        let r = 0.55 + hash3(gx, gy, 23) * 0.8;
        let dd = ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)).sqrt();
        if dd < r && hash3(gx, gy, 24) > 0.25 {
            let pad = if hash3(gx, gy, 25) > 0.9 && dd < 0.45 {
                [0.98, 0.70, 0.80]
            } else if dd > r - 0.25 {
                [0.22, 0.45, 0.16]
            } else {
                [0.38, 0.64, 0.22]
            };
            col = mul(pad, 0.55 + 0.6 * sh);
        }
    }
    col
}

/// Color final de un píxel visible (con la saturación del piloto).
fn grade(c: C3) -> [u8; 3] {
    let l = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    let s = 1.12;
    let f = |v: f32| ((l + (v - l) * s).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    [f(c[0]), f(c[1]), f(c[2])]
}

/// Rectángulo de pantalla global que cubre una unidad hasta la altura `zmax`.
pub fn unit_rect(ux: i32, uy: i32, zmax: i32) -> (i32, i32, i32, i32) {
    let (x0, y0) = (ux * UNIT, uy * UNIT);
    let left = 4 * (x0 - (y0 + UNIT));
    let right = 4 * ((x0 + UNIT) - y0);
    let top = 2 * (x0 + y0) - 4 * zmax;
    let bottom = 2 * (x0 + y0 + 2 * UNIT);
    (left, top, right - left, bottom - top)
}

/// Hornea la unidad `(ux, uy)`: cada píxel de su rectángulo traza el rayo de cámara y se queda con el primer vóxel
/// visible **si pertenece a esta unidad** (así las unidades no se duplican y el compositor elige por profundidad).
pub fn bake_unit(w: &dyn Voxels, ux: i32, uy: i32) -> Baked {
    let t0 = std::time::Instant::now();
    let (bx, by) = (ux * UNIT, uy * UNIT);
    let mut zmax = 1;
    for y in by..by + UNIT {
        for x in bx..bx + UNIT {
            zmax = zmax.max(w.top(x, y));
        }
    }
    let ztop = ZMAX;
    let (x0, y0, ww, hh) = unit_rect(ux, uy, zmax);
    let n = (ww * hh) as usize;
    let mut color = vec![[0u8; 3]; n];
    let mut key = vec![f32::NEG_INFINITY; n];
    for py in 0..hh {
        for px in 0..ww {
            let (sx, sy) = ((x0 + px) as f32 + 0.5, (y0 + py) as f32 + 0.5);
            let o = ray_origin(sx, sy, ztop as f32 - 0.001);
            let Some(h) = march(w, o, VIEW, 1000.0, true, true, ztop) else { continue };
            if h.cell[0] < bx || h.cell[0] >= bx + UNIT || h.cell[1] < by || h.cell[1] >= by + UNIT {
                continue;
            }
            let c = match h.mat {
                WATER => water(w, &h, o, VIEW, ztop),
                FIRE => {
                    let f = hash3(px, py, 77);
                    if f > 0.6 {
                        [1.0, 0.92, 0.5]
                    } else {
                        [1.0, 0.55 + f * 0.2, 0.12]
                    }
                }
                _ => surface(w, &h, o, VIEW, ztop),
            };
            let k = (py * ww + px) as usize;
            color[k] = grade(c);
            key[k] = o[0] + o[1] + o[2] - 3.0 * h.t;
        }
    }
    Baked { ux, uy, x0, y0, w: ww, h: hh, color, key, ms: t0.elapsed().as_secs_f32() * 1000.0 }
}
