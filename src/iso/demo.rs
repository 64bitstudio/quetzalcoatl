//! Escena de prueba del motor (ticket 060): Tenochtitlan junto al lago, la misma del piloto aprobado
//! (`tools/piloto-iso/`). Es un mundo denso de 360×360 vóxeles; el mundo por trozos llega en el 061.
#![allow(clippy::too_many_arguments)]
use super::mat::*;
use super::{fbm, hash3, noise, Voxels, ZMAX};

pub const N: i32 = 360;
const ZM: i32 = ZMAX;
pub const HERO: (i32, i32) = (138, 210);
const TENOCH: (i32, i32) = (120, 214);

pub struct World {
    m: Vec<u8>,
    lake: Vec<bool>,
    to_land: Vec<i32>,
    used: Vec<bool>,
    /// Gente de la escena: posición, tipo de personaje y si mira hacia +x.
    pub people: Vec<(i32, i32, i32, bool)>,
}

impl Voxels for World {
    fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        if x < 0 || y < 0 || z < 0 || x >= N || y >= N || z >= ZM {
            return AIR;
        }
        self.m[Self::i(x, y, z)]
    }
    fn to_land(&self, x: i32, y: i32) -> i32 {
        self.to_land[(y.clamp(0, N - 1) * N + x.clamp(0, N - 1)) as usize]
    }
}

impl World {
    fn i(x: i32, y: i32, z: i32) -> usize {
        ((z * N + y) * N + x) as usize
    }
    /// Altura del suelo (primer aire sobre lo sólido, sin contar el agua) en una columna.
    pub fn ground(&self, x: i32, y: i32) -> i32 {
        let mut z = ZM - 1;
        while z > 0 && matches!(self.get(x, y, z), AIR | WATER) {
            z -= 1;
        }
        z + 1
    }
    fn set(&mut self, x: i32, y: i32, z: i32, v: u8) {
        if x < 0 || y < 0 || z < 0 || x >= N || y >= N || z >= ZM {
            return;
        }
        self.m[Self::i(x, y, z)] = v;
    }
    fn fill(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, v: u8) {
        for z in z0..z1 {
            for y in y0..y1 {
                for x in x0..x1 {
                    self.set(x, y, z, v);
                }
            }
        }
    }
    fn mark(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        for y in y0.max(0)..y1.min(N) {
            for x in x0.max(0)..x1.min(N) {
                self.used[(y * N + x) as usize] = true;
            }
        }
    }
    fn is_used(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        for y in y0.max(0)..y1.min(N) {
            for x in x0.max(0)..x1.min(N) {
                if self.used[(y * N + x) as usize] || self.lake[(y * N + x) as usize] {
                    return true;
                }
            }
        }
        false
    }
}
pub fn build() -> World {
    let n2 = (N * N) as usize;
    let mut w = World { m: vec![AIR; (N * N * ZM) as usize], lake: vec![false; n2], to_land: vec![99; n2], used: vec![false; n2], people: vec![] };
    // máscara del lago: abajo (cerca) y una entrada de agua a la derecha
    for y in 0..N {
        for x in 0..N {
            let (u, v) = ((x - y) as f32, (x + y) as f32);
            let edge = 400.0 + 24.0 * (u * 0.032).sin() + 30.0 * (fbm(x as f32 * 0.02, y as f32 * 0.02) - 0.5);
            let right = u > 118.0 + 20.0 * (v * 0.03).sin() && v > 250.0;
            let canal = (166..174).contains(&x) && y < 200;
            w.lake[(y * N + x) as usize] = v > edge || right || canal;
        }
    }
    // chinampas: parcelas rectangulares dentro del lago, a la izquierda
    let mut chin = vec![false; n2];
    for y in 0..N {
        for x in 0..N {
            let (u, v) = (x - y, x + y);
            if (-170..-28).contains(&u) && (418..600).contains(&v) {
                let (px, py) = ((x + 4).rem_euclid(30), (y + 2).rem_euclid(66));
                if px < 22 && py < 58 {
                    chin[(y * N + x) as usize] = true;
                }
            }
        }
    }
    // distancia (chebyshev) de cada agua a tierra
    let land = |w: &World, chin: &Vec<bool>, x: i32, y: i32| -> bool {
        let k = (y * N + x) as usize;
        !w.lake[k] || chin[k]
    };
    for y in 0..N {
        for x in 0..N {
            if land(&w, &chin, x, y) {
                continue;
            }
            let mut best = 99;
            'r: for r in 1i32..12 {
                for dy in -r..=r {
                    for dx in -r..=r {
                        if dx.abs() != r && dy.abs() != r {
                            continue;
                        }
                        let (xx, yy) = (x + dx, y + dy);
                        if xx >= 0 && yy >= 0 && xx < N && yy < N && land(&w, &chin, xx, yy) {
                            best = r;
                            break 'r;
                        }
                    }
                }
            }
            w.to_land[(y * N + x) as usize] = best;
        }
    }
    // suelo
    for y in 0..N {
        for x in 0..N {
            let k = (y * N + x) as usize;
            if chin[k] {
                w.fill(x, y, 0, x + 1, y + 1, 7, MUD);
                w.set(x, y, 7, SOIL);
                continue;
            }
            if w.lake[k] {
                let d = w.to_land[k].min(8);
                let bed = (6 - d / 2).max(2);
                w.fill(x, y, 0, x + 1, y + 1, bed, if d <= 3 { SAND } else { MUD });
                w.fill(x, y, bed, x + 1, y + 1, 7, WATER);
            } else {
                w.fill(x, y, 0, x + 1, y + 1, 7, DIRT);
                // arena junto al agua
                let mut near = false;
                for dy in -3..=3 {
                    for dx in -3..=3 {
                        let (xx, yy) = (x + dx, y + dy);
                        if xx >= 0 && yy >= 0 && xx < N && yy < N && w.lake[(yy * N + xx) as usize] && !chin[(yy * N + xx) as usize] {
                            near = true;
                        }
                    }
                }
                let n = fbm(x as f32 * 0.04, y as f32 * 0.04);
                let top = if near { SAND } else if n > 0.68 { DIRT } else { GRASS };
                w.set(x, y, 7, top);
            }
        }
    }
    // marcar chinampas como tierra para colocar cosas
    for k in 0..n2 {
        if chin[k] {
            w.lake[k] = false;
        }
    }

    // ---- plaza y templo doble ----
    let (cx, cy) = (110, 150);
    for y in cy - 50..cy + 66 {
        for x in cx - 46..cx + 46 {
            let j = hash3(x / 3, y / 3, 3);
            w.set(x, y, 7, if j > 0.93 { PATH } else { STUCCO });
        }
    }
    w.mark(cx - 46, cy - 50, cx + 46, cy + 66);
    let base = 30;
    for k in 0..4 {
        let h = base - 6 * k;
        let z0 = 8 + 7 * k;
        w.fill(cx - h, cy - h, z0, cx + h, cy + h, z0 + 7, STONE);
        // cornisa roja arriba de cada cuerpo
        for x in cx - h..cx + h {
            for y in cy - h..cy + h {
                if x == cx - h || y == cy - h || x == cx + h - 1 || y == cy + h - 1 {
                    w.set(x, y, z0 + 6, RED);
                }
            }
        }
    }
    let ztop = 8 + 28;
    let htop = base - 18;
    // escalinatas dobles hacia +y (cara izquierda en pantalla)
    for (sx0, sx1) in [(cx - 11, cx - 2), (cx + 2, cx + 11)] {
        for y in (cy + htop)..(cy + htop + 30) {
            let hz = ztop - (y - (cy + htop));
            if hz <= 8 {
                break;
            }
            w.fill(sx0, y, 7, sx1, y + 1, hz, STAIR);
            // alfardas
            w.fill(sx0 - 2, y, 7, sx0, y + 1, hz + 1, STUCCO);
            w.fill(sx1, y, 7, sx1 + 2, y + 1, hz + 1, STUCCO);
        }
    }
    // adoratorios: Huitzilopochtli (rojo) y Tláloc (azul)
    for (x0, col) in [(cx - 11, RED), (cx + 1, BLUE)] {
        let (y0, y1) = (cy - 10, cy + 4);
        w.fill(x0, y0, ztop, x0 + 10, y1, ztop + 9, STUCCO);
        w.fill(x0 + 3, y1 - 1, ztop, x0 + 7, y1, ztop + 6, DOOR);
        w.fill(x0, y0, ztop + 7, x0 + 10, y1, ztop + 9, col);
        // techo escalonado en franjas
        for s in 0..5 {
            let m = if s % 2 == 0 { col } else { WHITE };
            w.fill(x0 + 1 + s / 2, y0 + 1 + s / 2, ztop + 9 + s * 2, x0 + 9 - s / 2, y1 - 1 - s / 2, ztop + 11 + s * 2, m);
        }
        // brasero
        w.fill(x0 + 4, y1 + 3, ztop, x0 + 6, y1 + 5, ztop + 2, STONE);
        w.fill(x0 + 4, y1 + 3, ztop + 2, x0 + 6, y1 + 5, ztop + 4, FIRE);
    }

    // ---- calzada que cruza el lago hacia abajo a la derecha ----
    for x in 150..N {
        for y in 200..212 {
            let edge = y == 200 || y == 211;
            w.fill(x, y, 0, x + 1, y + 1, 7, STONE);
            w.set(x, y, 7, if edge { STONE } else { PATH });
            if edge && x % 6 == 0 {
                w.set(x, y, 8, STONE);
            }
            w.lake[(y * N + x) as usize] = false;
        }
    }
    // puente de madera (corte de la calzada)
    for x in 286..298 {
        for y in 200..212 {
            w.fill(x, y, 0, x + 1, y + 1, 7, AIR);
            w.fill(x, y, 0, x + 1, y + 1, 3, MUD);
            w.fill(x, y, 3, x + 1, y + 1, 7, WATER);
            w.set(x, y, 7, WOOD);
        }
    }
    w.mark(150, 196, N, 216);

    // ---- casas ----
    let mut houses: Vec<(i32, i32, i32, i32, i32, u8)> = vec![
        (180, 70, 22, 18, 10, STUCCO),
        (210, 100, 18, 20, 9, ADOBE),
        (200, 140, 20, 16, 10, STUCCO),
        (240, 150, 16, 18, 8, ADOBE),
        (230, 190, 22, 16, 11, STUCCO),
        (60, 70, 18, 18, 9, ADOBE),
        (30, 110, 16, 20, 8, ADOBE),
        (40, 200, 20, 16, 10, STUCCO),
        (80, 230, 18, 18, 9, ADOBE),
        (150, 40, 18, 16, 9, ADOBE),
        (260, 110, 18, 18, 9, STUCCO),
        (120, 250, 16, 16, 8, ADOBE),
        (20, 160, 16, 18, 8, STUCCO),
        (270, 180, 16, 16, 8, ADOBE),
    ];
    for i in 0..400 {
        let sw = 12 + (hash3(i, 1, 31) * 10.0) as i32;
        let sd = 12 + (hash3(i, 2, 31) * 10.0) as i32;
        let x0 = (hash3(i, 3, 31) * (N - 30) as f32) as i32 + 6;
        let y0 = (hash3(i, 4, 31) * (N - 30) as f32) as i32 + 6;
        let sh = 7 + (hash3(i, 5, 31) * 4.0) as i32;
        houses.push((x0, y0, sw, sd, sh, if hash3(i, 6, 31) > 0.45 { ADOBE } else { STUCCO }));
    }
    for (i, &(x0, y0, sw, sd, sh0, wall)) in houses.iter().enumerate() {
        let sh = sh0 + 5;
        if w.is_used(x0 - 2, y0 - 2, x0 + sw + 2, y0 + sd + 2) {
            continue;
        }
        w.mark(x0 - 4, y0 - 4, x0 + sw + 4, y0 + sd + 4);
        // patio de tierra apisonada
        for y in y0 - 3..y0 + sd + 3 {
            for x in x0 - 3..x0 + sw + 3 {
                if w.get(x, y, 7) == GRASS {
                    w.set(x, y, 7, PATH);
                }
            }
        }
        w.fill(x0, y0, 8, x0 + sw, y0 + sd, 8 + sh, wall);
        // zócalo de piedra
        w.fill(x0, y0, 8, x0 + sw, y0 + sd, 10, STONE);
        // franja roja bajo el pretil
        for x in x0..x0 + sw {
            for y in y0..y0 + sd {
                if x == x0 || y == y0 || x == x0 + sw - 1 || y == y0 + sd - 1 {
                    w.set(x, y, 8 + sh - 2, RED);
                    w.set(x, y, 8 + sh, wall);
                }
            }
        }
        // puerta en +y y ventana en +x
        let dx = x0 + sw / 2 - 2;
        w.fill(dx, y0 + sd - 1, 10, dx + 4, y0 + sd, 19, DOOR);
        w.fill(x0 + sw - 1, y0 + 5, 15, x0 + sw, y0 + 8, 18, DOOR);
        if i % 3 == 1 {
            // jacal: techo de paja a dos aguas encima
            for s in 0..7 {
                w.fill(x0 - 1 + s, y0 - 1, 8 + sh + 1 + s, x0 + sw + 1 - s, y0 + sd + 1, 8 + sh + 2 + s, THATCH);
            }
        } else {
            // macetas y ollas en la azotea / patio
            w.set(x0 + 2, y0 + sd + 2, 8, POT);
            w.set(x0 + 5, y0 + sd + 2, 8, POT);
        }
    }

    // ---- cultivos en chinampas y ahuejotes en sus orillas ----
    for y in 0..N {
        for x in 0..N {
            let k = (y * N + x) as usize;
            if !chin[k] {
                continue;
            }
            let (px, py) = ((x + 4).rem_euclid(30), (y + 2).rem_euclid(66));
            let border = !(2..=19).contains(&px) || !(2..=55).contains(&py);
            if border {
                if px == 0 && py % 19 == 5 {
                    ahuejote(&mut w, x, y);
                }
                continue;
            }
            let field = ((x + 4) / 30 + (y + 2) / 66) % 3;
            if field == 0 && px % 3 == 0 && py % 2 == 0 {
                let h = 3 + (hash3(x, y, 1) * 3.0) as i32;
                w.fill(x, y, 8, x + 1, y + 1, 8 + h, MAIZE);
                w.set(x, y, 8 + h, TASSEL);
            } else if field == 1 && px % 2 == 0 {
                w.set(x, y, 8, if hash3(x, y, 2) > 0.5 { LEAF2 } else { LEAF });
            } else if field == 2 && hash3(x, y, 3) > 0.6 {
                w.set(x, y, 8, FLOWER);
            }
        }
    }

    // ---- árboles, magueyes, tulares ----
    for i in 0..900 {
        let x = (hash3(i, 1, 11) * N as f32) as i32;
        let y = (hash3(i, 2, 11) * N as f32) as i32;
        if w.get(x, y, 7) != GRASS || w.is_used(x - 5, y - 5, x + 6, y + 6) {
            continue;
        }
        let r = hash3(i, 3, 11);
        if r < 0.45 {
            tree(&mut w, x, y, i);
            w.mark(x - 6, y - 6, x + 7, y + 7);
        } else if r < 0.7 {
            maguey(&mut w, x, y);
            w.mark(x - 3, y - 3, x + 4, y + 4);
        } else if r < 0.85 {
            // flores de cempasúchil
            for d in 0..6 {
                let (fx, fy) = (x + (hash3(i, d, 4) * 6.0) as i32 - 3, y + (hash3(i, d, 5) * 6.0) as i32 - 3);
                if w.get(fx, fy, 7) == GRASS {
                    w.set(fx, fy, 8, FLOWER);
                }
            }
        }
    }
    for y in 0..N {
        for x in 0..N {
            let k = (y * N + x) as usize;
            if w.lake[k] && w.to_land[k] <= 2 && hash3(x, y, 9) > 0.8 && noise(x as f32 * 0.1, y as f32 * 0.1) > 0.45 {
                let h = 2 + (hash3(x, y, 10) * 4.0) as i32;
                w.fill(x, y, 7, x + 1, y + 1, 7 + h, REED);
            }
        }
    }

    // ---- gente ----
    // plaza: tianguis con petates
    for (j, &(mx, my)) in [(160, 150), (166, 172), (150, 186), (172, 128)].iter().enumerate() {
        for y in my..my + 6 {
            for x in mx..mx + 8 {
                w.set(x, y, 7, MAT);
            }
        }
        w.set(mx + 2, my + 2, 8, POT);
        w.set(mx + 5, my + 3, 8, if j % 2 == 0 { TASSEL } else { FLOWER });
        w.set(mx + 4, my + 1, 8, POT);
        person(&mut w, mx + 3, my + 8, 8, j as i32);
        person(&mut w, mx + 10, my + 4, 8, j as i32 + 3);
    }
    hero(&mut w, HERO.0, HERO.1, 8);
    person(&mut w, TENOCH.0, TENOCH.1, 8, 0);
    // guerreros jaguar y águila frente a las escalinatas
    for k in 0..6 {
        person(&mut w, cx - 40 + k * 7, cy + 44 + (k % 2) * 5, 8, 100 + k);
    }
    for k in 0..10 {
        person(&mut w, 70 + (hash3(k, 1, 61) * 80.0) as i32, 100 + (hash3(k, 2, 61) * 12.0) as i32, 8, k + 40);
    }
    // gente en la calzada
    for k in 0..7 {
        person(&mut w, 170 + k * 22 + (k % 3), 203 + (k * 5) % 7, 8, k + 20);
    }
    // canoas
    for &(x, y) in &[(250, 300), (300, 250), (200, 330), (320, 300), (280, 330), (330, 230), (235, 262), (300, 178), (312, 160), (262, 244)] {
        if w.lake[(y * N + x) as usize] {
            canoe(&mut w, x, y);
        }
    }
    w
}

fn tree(w: &mut World, x: i32, y: i32, seed: i32) {
    let th = 9 + (hash3(seed, 4, 1) * 5.0) as i32;
    w.fill(x, y, 8, x + 2, y + 2, 8 + th, TRUNK);
    let r = 6.0 + hash3(seed, 5, 1) * 3.5;
    let (cz, ri) = (8.0 + th as f32 + r * 0.6, r.ceil() as i32 + 1);
    for dz in -ri..=ri {
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let (fx, fy, fz) = (dx as f32 - 0.5, dy as f32 - 0.5, dz as f32 * 1.25);
                let d = (fx * fx + fy * fy + fz * fz).sqrt() + (hash3(x + dx, y + dy, dz + 50) - 0.5) * 1.6;
                if d < r {
                    let m = if dz > 0 && hash3(x + dx, y + dy, dz) > 0.5 { LEAF2 } else { LEAF };
                    w.set(x + 1 + dx, y + 1 + dy, cz as i32 + dz, m);
                }
            }
        }
    }
}
fn ahuejote(w: &mut World, x: i32, y: i32) {
    w.fill(x, y, 8, x + 1, y + 1, 12, TRUNK);
    for z in 10..26 {
        let r: i32 = if !(13..=23).contains(&z) { 1 } else { 2 };
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r + 1 && hash3(x + dx, y + dy, z) > 0.12 {
                    w.set(x + dx, y + dy, z, if hash3(x + dx, y + dy, z + 3) > 0.6 { LEAF2 } else { LEAF });
                }
            }
        }
    }
}
fn maguey(w: &mut World, x: i32, y: i32) {
    w.fill(x, y, 8, x + 1, y + 1, 11, MAGUEY);
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        w.set(x + dx, y + dy, 8, MAGUEY);
        w.set(x + dx, y + dy, 9, MAGUEY);
        w.set(x + 2 * dx, y + 2 * dy, 9, MAGUEY);
    }
    for (dx, dy) in [(1, 1), (-1, -1), (1, -1), (-1, 1)] {
        w.set(x + dx, y + dy, 8, MAGUEY);
    }
}
fn person(w: &mut World, x: i32, y: i32, _z: i32, kind: i32) {
    let rot = hash3(x, y, 5) > 0.5 && kind != 0;
    w.people.push((x, y, kind, rot));
    w.mark(x - 2, y - 2, x + 4, y + 4);
}
fn hero(w: &mut World, x: i32, y: i32, _z: i32) {
    // el héroe y su anillo los dibuja el compositor; aquí solo se reserva su lugar
    w.mark(x - 3, y - 3, x + 5, y + 5);
}
fn canoe(w: &mut World, x: i32, y: i32) {
    for i in 0..14 {
        let half = if i == 0 || i == 13 { 0 } else { 1 };
        w.fill(x + i, y - half, 6, x + i + 1, y + half + 1, 7, WOOD);
        w.set(x + i, y - half, 7, WOOD);
        w.set(x + i, y + half, 7, WOOD);
    }
    person(w, x + 4, y, 7, 2);
    person(w, x + 9, y, 7, 7);
}

// ---------- trazado ----------
