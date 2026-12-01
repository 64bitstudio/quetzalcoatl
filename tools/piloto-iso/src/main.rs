//! Piloto visual isométrico (spike, no es código del juego): Tenochtitlan junto al lago.
//! Mundo de vóxeles (1 tile = 8 vóxeles) trazado por rayos en proyección 2:1, con sol, sombras,
//! oclusión ambiental y agua con profundidad. Todo procedural; salida PNG.
use macroquad::color::Color;
use macroquad::texture::Image;
mod chars;

const N: i32 = 360;
const ZM: i32 = 96;
const W: i32 = 960;
const H: i32 = 540;
const S: i32 = 2;
const HERO: (i32, i32) = (138, 210);
const TENOCH: (i32, i32) = (120, 214);

// materiales
const AIR: u8 = 0;
const GRASS: u8 = 1;
const DIRT: u8 = 2;
const SAND: u8 = 3;
const MUD: u8 = 4;
const STUCCO: u8 = 5;
const STONE: u8 = 6;
const RED: u8 = 7;
const BLUE: u8 = 8;
const WHITE: u8 = 9;
const THATCH: u8 = 10;
const WOOD: u8 = 11;
const LEAF: u8 = 12;
const TRUNK: u8 = 13;
const MAIZE: u8 = 14;
const SOIL: u8 = 15;
const WATER: u8 = 16;
const SKIN: u8 = 17;
const CLOTH: u8 = 18;
const HAIR: u8 = 19;
const REED: u8 = 20;
const MAGUEY: u8 = 21;
const FIRE: u8 = 22;
const JAGUAR: u8 = 23;
const FEATHER: u8 = 24;
const ADOBE: u8 = 25;
const PATH: u8 = 26;
const FLOWER: u8 = 27;
const DOOR: u8 = 28;
const STAIR: u8 = 29;
const TASSEL: u8 = 30;
const LEAF2: u8 = 31;
const POT: u8 = 32;
const MAT: u8 = 33;
const RING: u8 = 34;
const PAINT: u8 = 35;

fn hash3(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ (z as u32).wrapping_mul(2147483647);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h & 0xffff) as f32 / 65535.0
}
fn noise(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - xi as f32, y - yi as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (a, b, c, d) = (hash3(xi, yi, 7), hash3(xi + 1, yi, 7), hash3(xi, yi + 1, 7), hash3(xi + 1, yi + 1, 7));
    let (u, v) = (s(fx), s(fy));
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}
fn fbm(x: f32, y: f32) -> f32 {
    noise(x, y) * 0.55 + noise(x * 2.1 + 5.0, y * 2.1) * 0.3 + noise(x * 4.3, y * 4.3 + 9.0) * 0.15
}
type C3 = [f32; 3];
fn mix(a: C3, b: C3, t: f32) -> C3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn mul(a: C3, k: f32) -> C3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

struct World {
    m: Vec<u8>,
    lake: Vec<bool>,
    to_land: Vec<i32>,
    used: Vec<bool>,
    inst: Vec<Inst>,
    models: Vec<(i32, chars::Model)>,
}
struct Inst {
    model: usize,
    o: [f32; 3],
    rot: bool,
    f: f32,
}
impl World {
    fn i(x: i32, y: i32, z: i32) -> usize {
        ((z * N + y) * N + x) as usize
    }
    fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        if x < 0 || y < 0 || z < 0 || x >= N || y >= N || z >= ZM {
            return AIR;
        }
        self.m[Self::i(x, y, z)]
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

// ---------- construcción de la escena ----------
fn build() -> World {
    let n2 = (N * N) as usize;
    let mut w = World { m: vec![AIR; (N * N * ZM) as usize], lake: vec![false; n2], to_land: vec![99; n2], used: vec![false; n2], inst: vec![], models: vec![] };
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
            let border = px < 2 || px > 19 || py < 2 || py > 55;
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
        let r: i32 = if z < 13 || z > 23 { 1 } else { 2 };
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
fn person(w: &mut World, x: i32, y: i32, z: i32, kind: i32) {
    let rot = hash3(x, y, 5) > 0.5 && kind != 999 && kind != 0;
    place(w, x, y, z, kind, rot);
}
fn place(w: &mut World, x: i32, y: i32, z: i32, kind: i32, rot: bool) {
    let model = match w.models.iter().position(|(k, _)| *k == kind) {
        Some(i) => i,
        None => {
            w.models.push((kind, chars::build(kind)));
            w.models.len() - 1
        }
    };
    let f = if kind == 999 { 2.7 } else { 3.2 };
    let h = chars::DX as f32 / f / 2.0;
    w.inst.push(Inst { model, o: [x as f32 + 0.5 - h, y as f32 + 0.5 - h, z as f32], rot, f });
    w.mark(x - 2, y - 2, x + 4, y + 4);
}
fn hero(w: &mut World, x: i32, y: i32, z: i32) {
    // anillo de selección en el suelo
    for dy in -6i32..=7 {
        for dx in -6i32..=7 {
            let (fx, fy) = (dx as f32 - 0.5, dy as f32 - 0.5);
            let d = (fx * fx + fy * fy).sqrt();
            if (5.0..6.3).contains(&d) {
                w.set(x + dx, y + dy, z - 1, RING);
            }
        }
    }
    place(w, x, y, z, 999, false);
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
struct Hit {
    t: f32,
    cell: [i32; 3],
    axis: usize,
    mat: u8,
}
fn march(w: &World, o: [f32; 3], d: [f32; 3], tmax: f32, see_water: bool) -> Option<Hit> {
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
        if cell[0] < 0 || cell[1] < 0 || cell[2] < 0 || cell[0] >= N || cell[1] >= N || cell[2] >= ZM {
            if step[a] < 0 || cell[2] >= ZM {
                return None;
            }
            continue;
        }
        let m = w.get(cell[0], cell[1], cell[2]);
        if m != AIR && (see_water || m != WATER) && m != FIRE {
            return Some(Hit { t, cell, axis: a, mat: m });
        }
    }
}

struct CHit {
    t: f32,
    cell: [i32; 3],
    axis: usize, // eje en el modelo
    waxis: usize, // eje en el mundo
    mat: u8,
    inst: usize,
}
fn dda_model(m: &chars::Model, o: [f32; 3], d: [f32; 3], tmax: f32) -> Option<(f32, [i32; 3], usize, u8)> {
    let dims = [chars::DX as f32, chars::DY as f32, chars::DZ as f32];
    let (mut t0, mut t1, mut ent) = (f32::NEG_INFINITY, f32::INFINITY, 0usize);
    for a in 0..3 {
        if d[a].abs() < 1e-9 {
            if o[a] < 0.0 || o[a] > dims[a] {
                return None;
            }
            continue;
        }
        let (mut ta, mut tb) = ((0.0 - o[a]) / d[a], (dims[a] - o[a]) / d[a]);
        if ta > tb {
            std::mem::swap(&mut ta, &mut tb);
        }
        if ta > t0 {
            t0 = ta;
            ent = a;
        }
        t1 = t1.min(tb);
    }
    if t0 > t1 || t1 < 0.0 || t0 > tmax {
        return None;
    }
    let ts = t0.max(0.0);
    let p = [o[0] + d[0] * (ts + 1e-4), o[1] + d[1] * (ts + 1e-4), o[2] + d[2] * (ts + 1e-4)];
    let mut cell = [0i32; 3];
    let mut step = [0i32; 3];
    let mut tm = [f32::INFINITY; 3];
    let mut td = [f32::INFINITY; 3];
    for a in 0..3 {
        cell[a] = (p[a].floor() as i32).clamp(0, dims[a] as i32 - 1);
        if d[a] > 0.0 {
            step[a] = 1;
            td[a] = 1.0 / d[a];
            tm[a] = ts + (cell[a] as f32 + 1.0 - p[a]) / d[a];
        } else if d[a] < 0.0 {
            step[a] = -1;
            td[a] = -1.0 / d[a];
            tm[a] = ts + (p[a] - cell[a] as f32) / -d[a];
        }
    }
    let mut t = ts;
    let mut axis = ent;
    loop {
        if t > tmax {
            return None;
        }
        let v = m.get(cell[0], cell[1], cell[2]);
        if v != 0 {
            return Some((t, cell, axis, v));
        }
        let a = if tm[0] <= tm[1] && tm[0] <= tm[2] { 0 } else if tm[1] <= tm[2] { 1 } else { 2 };
        t = tm[a];
        axis = a;
        cell[a] += step[a];
        tm[a] += td[a];
        if cell[a] < 0 || cell[a] >= dims[a] as i32 {
            return None;
        }
    }
}
fn to_model(i: &Inst, p: [f32; 3], d: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let mut q = [(p[0] - i.o[0]) * i.f, (p[1] - i.o[1]) * i.f, (p[2] - i.o[2]) * i.f];
    let mut e = [d[0] * i.f, d[1] * i.f, d[2] * i.f];
    if i.rot {
        q.swap(0, 1);
        e.swap(0, 1);
    }
    (q, e)
}
fn trace_chars(w: &World, o: [f32; 3], d: [f32; 3], tmax: f32) -> Option<CHit> {
    let mut best: Option<CHit> = None;
    for (k, i) in w.inst.iter().enumerate() {
        let (q, e) = to_model(i, o, d);
        let lim = best.as_ref().map_or(tmax, |b| b.t);
        if let Some((t, cell, axis, mat)) = dda_model(&w.models[i.model].1, q, e, lim) {
            let waxis = if i.rot && axis < 2 { 1 - axis } else { axis };
            best = Some(CHit { t, cell, axis, waxis, mat, inst: k });
        }
    }
    best
}
fn occluded(w: &World, p: [f32; 3], dir: [f32; 3]) -> bool {
    march(w, p, dir, 160.0, false).is_some() || trace_chars(w, p, dir, 160.0).is_some()
}
fn shade_char(w: &World, h: &CHit, o: [f32; 3], d: [f32; 3]) -> C3 {
    let i = &w.inst[h.inst];
    let m = &w.models[i.model].1;
    let alb = chars::albedo(h.mat, h.cell, h.axis);
    // normal en el modelo (cara de entrada)
    let (_, e) = to_model(i, o, d);
    let mut nm = [0i32; 3];
    nm[h.axis] = if e[h.axis] > 0.0 { -1 } else { 1 };
    let mut q = h.cell;
    q[0] += nm[0];
    q[1] += nm[1];
    q[2] += nm[2];
    let (a1, a2) = match h.axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let mut occ = 0.0f32;
    for (da, db, wg) in [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 0.5), (-1, -1, 0.5), (1, -1, 0.5), (-1, 1, 0.5)] {
        let mut r = q;
        r[a1] += da;
        r[a2] += db;
        if m.get(r[0], r[1], r[2]) != 0 {
            occ += wg;
        }
    }
    let ao = (1.0 - 0.09 * occ).max(0.4);
    let mut n = [0.0f32; 3];
    n[h.waxis] = nm[h.axis] as f32;
    let ndl = (n[0] * SUN[0] + n[1] * SUN[1] + n[2] * SUN[2]).max(0.0);
    let p = [o[0] + d[0] * h.t, o[1] + d[1] * h.t, o[2] + d[2] * h.t];
    let mut sh = 1.0;
    if ndl > 0.0 {
        let s = [p[0] + n[0] * 0.08 + SUN[0] * 0.3, p[1] + n[1] * 0.08 + SUN[1] * 0.3, p[2] + n[2] * 0.08 + SUN[2] * 0.3];
        if occluded(w, s, SUN) {
            sh = 0.0;
        }
    }
    let sky = if h.waxis == 2 { 1.0 } else { 0.85 };
    let amb = [0.55 * sky, 0.60 * sky, 0.72 * sky];
    let sun = [1.05, 0.97, 0.84];
    let mut out = [0.0; 3];
    for c in 0..3 {
        out[c] = alb[c] * (amb[c] * ao + sun[c] * 0.80 * ndl * sh);
    }
    out
}

const SUN: [f32; 3] = [-0.42, 0.62, 0.66];

fn albedo(m: u8, c: [i32; 3], p: [f32; 3], axis: usize) -> C3 {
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
            // hiladas de sillares: junta cada 3 en z y cada 4 a lo largo, desfasadas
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
        SKIN => [0.58, 0.38, 0.25],
        CLOTH => [0.93, 0.91, 0.85],
        HAIR => [0.10, 0.08, 0.08],
        REED => [0.50, 0.60, 0.26],
        MAGUEY => [0.40, 0.60, 0.52],
        JAGUAR => {
            if h > 0.62 {
                [0.25, 0.17, 0.09]
            } else {
                [0.86, 0.64, 0.24]
            }
        }
        FEATHER => [0.10, 0.62, 0.42],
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
        PAINT => [0.16, 0.14, 0.15],
        _ => [1.0, 0.0, 1.0],
    };
    let _ = p;
    mul(base, v)
}

fn lit(w: &World, hit: &Hit, o: [f32; 3], d: [f32; 3]) -> C3 {
    let p = [o[0] + d[0] * hit.t, o[1] + d[1] * hit.t, o[2] + d[2] * hit.t];
    let mut n = [0.0f32; 3];
    n[hit.axis] = 1.0; // solo se ven las caras +x, +y, +z
    let alb = albedo(hit.mat, hit.cell, p, hit.axis);
    shade(w, alb, hit.cell, hit.axis, p, n)
}

fn shade(w: &World, alb: C3, c: [i32; 3], axis: usize, p: [f32; 3], n: [f32; 3]) -> C3 {
    // oclusión ambiental: vecinos sólidos alrededor de la cara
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
        let m = w.get(r[0], r[1], r[2]);
        if m != AIR && m != WATER && m != FIRE {
            occ += wgt;
        }
    }
    // oclusión de gran escala: cuánto hay encima/alrededor a 3-6 vóxeles
    let mut big = 0.0f32;
    for (dx, dy) in [(4, 0), (-4, 0), (0, 4), (0, -4)] {
        let m = w.get(q[0] + dx, q[1] + dy, q[2] + 2);
        if m != AIR && m != WATER {
            big += 1.0;
        }
    }
    let ao = (1.0 - 0.085 * occ - 0.06 * big).max(0.35);
    let ndl = (n[0] * SUN[0] + n[1] * SUN[1] + n[2] * SUN[2]).max(0.0);
    let mut sh = 1.0;
    if ndl > 0.0 {
        let o = [p[0] + n[0] * 0.02, p[1] + n[1] * 0.02, p[2] + n[2] * 0.02];
        if occluded(w, o, SUN) {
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

fn water_color(w: &World, hit: &Hit, o: [f32; 3], d: [f32; 3]) -> C3 {
    let p = [o[0] + d[0] * hit.t, o[1] + d[1] * hit.t, o[2] + d[2] * hit.t];
    let (x, y) = (hit.cell[0], hit.cell[1]);
    let k = (y.clamp(0, N - 1) * N + x.clamp(0, N - 1)) as usize;
    let dl = w.to_land[k];
    // fondo
    let o2 = [p[0] + d[0] * 0.01, p[1] + d[1] * 0.01, p[2] + d[2] * 0.01];
    let under = march(w, o2, d, 40.0, false);
    let (bottom, depth) = match &under {
        Some(h) => (lit(w, h, o2, d), h.t),
        None => ([0.1, 0.3, 0.4], 30.0),
    };
    let shallow = [0.30, 0.78, 0.78];
    let deep = [0.10, 0.42, 0.66];
    let wc = mix(shallow, deep, (depth / 9.0).min(1.0));
    let mut col = mix(mul(bottom, 0.9), wc, 1.0 - (-depth * 0.55).exp() * 0.85);
    // sombra proyectada sobre el agua
    let sh = if occluded(w, [p[0], p[1], p[2] + 0.02], SUN) { 0.62 } else { 1.0 };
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
    // lirios / ninfeas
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

fn lamina() {
    // hoja de personajes: cada modelo solo, ampliado, con luz sencilla
    let kinds = [999, 0, 100, 101, 5, 3, 6, 1, 4];
    let (cw, ch, sc) = (200i32, 300i32, 1.0f32);
    let mut img = Image::gen_image_color((cw * kinds.len() as i32) as u16, ch as u16, Color::new(0.85, 0.82, 0.74, 1.0));
    for (n, &k) in kinds.iter().enumerate() {
        let m = chars::build(k);
        for py in 0..ch {
            for px in 0..cw {
                // pantalla en unidades finas: sx = 2(x-y), sy = x+y-2z, a 3 px por unidad
                let sx = (px - cw / 2) as f32 / 3.0 * sc;
                let sy = (py - ch + 40) as f32 / 3.0 * sc + 18.0;
                let z = chars::DZ as f32 + 20.0;
                let x = (sy + 2.0 * z + sx / 2.0) / 2.0;
                let y = (sy + 2.0 * z - sx / 2.0) / 2.0;
                if let Some((_, cell, axis, mat)) = dda_model(&m, [x, y, z], [-1.0, -1.0, -1.0], 400.0) {
                    let a = chars::albedo(mat, cell, axis);
                    let l = [0.75, 0.95, 1.05][axis];
                    let c = Color::new((a[0] * l).min(1.0), (a[1] * l).min(1.0), (a[2] * l).min(1.0), 1.0);
                    img.set_pixel((n as i32 * cw + px) as u32, (ch - 1 - py) as u32, c);
                }
            }
        }
    }
    img.export_png("lamina.png");
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("lamina") {
        lamina();
        return;
    }
    let w = build();
    let d = [-1.0f32, -1.0, -1.0];
    let (cu, cv) = (-120.0f32, 284.0f32);
    let mut buf = vec![[0.0f32; 3]; (W * H) as usize];
    let mut depth = vec![f32::INFINITY; (W * H) as usize];
    let mut ids = vec![0usize; (W * H) as usize];
    for py in 0..H {
        for px in 0..W {
            let sx = (px as f32 + 0.5 - W as f32 / 2.0) / 2.0 + cu;
            let sy = (py as f32 + 0.5 - H as f32 / 2.0) / 2.0 + cv;
            // sx = 2(x-y), sy = x+y-2z  →  en z: x = (sy+2z+sx/2)/2, y = (sy+2z-sx/2)/2
            let z = ZM as f32 - 0.001;
            let x = (sy + 2.0 * z + sx / 2.0) / 2.0;
            let y = (sy + 2.0 * z - sx / 2.0) / 2.0;
            let t0 = (0.0f32).max(x - N as f32 + 0.001).max(y - N as f32 + 0.001);
            let o = [x - t0, y - t0, z - t0];
            let k = (py * W + px) as usize;
            let wh = march(&w, o, d, 1000.0, true);
            let ch = trace_chars(&w, o, d, wh.as_ref().map_or(1000.0, |h| h.t));
            if let Some(c) = ch {
                depth[k] = t0 + c.t;
                ids[k] = c.inst + 1;
                buf[k] = shade_char(&w, &c, o, d);
                continue;
            }
            let col = match wh {
                Some(h) if h.mat == WATER => {
                    depth[k] = t0 + h.t;
                    water_color(&w, &h, o, d)
                }
                Some(h) => {
                    depth[k] = t0 + h.t;
                    lit(&w, &h, o, d)
                }
                None => [0.20, 0.32, 0.16],
            };
            buf[k] = col;
        }
    }
    // fuego: emisivo, encima de todo lo que no lo tape
    // (se dibuja aparte: proyecta los vóxeles FIRE)
    for z in 0..ZM {
        for y in 0..N {
            for x in 0..N {
                if w.get(x, y, z) != FIRE {
                    continue;
                }
                let sx = 2 * (2 * (x - y) - cu as i32) + W / 2;
                let sy = 2 * (x + y - 2 * z - cv as i32) + H / 2;
                for oy in -6..2 {
                    for ox in -4..4 {
                        let (qx, qy) = (sx + ox, sy + oy);
                        if qx < 0 || qy < 0 || qx >= W || qy >= H {
                            continue;
                        }
                        let k = (qy * W + qx) as usize;
                        let t = (x + y + z) as f32;
                        let tt = ((ZM as f32 - 0.001) - z as f32) + 0.0;
                        let _ = t;
                        if depth[k] + 1.5 >= tt {
                            let f = hash3(qx, qy, 77);
                            buf[k] = if f > 0.6 { [1.0, 0.92, 0.5] } else { [1.0, 0.55 + f * 0.2, 0.12] };
                        }
                    }
                }
            }
        }
    }
    // contorno suave en discontinuidades de profundidad + gradación
    let mut img = Image::gen_image_color((W * S) as u16, (H * S) as u16, Color::new(0.0, 0.0, 0.0, 1.0));
    for py in 0..H {
        for px in 0..W {
            let k = (py * W + px) as usize;
            let mut c = buf[k];
            let me = depth[k];
            let mut edge = false;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (qx, qy) = (px + dx, py + dy);
                if qx < 0 || qy < 0 || qx >= W || qy >= H {
                    continue;
                }
                if depth[(qy * W + qx) as usize] - me > 5.0 {
                    edge = true;
                }
            }
            if edge {
                c = mul(c, 0.72);
            }
            if ids[k] > 0 {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (qx, qy) = (px + dx, py + dy);
                    if qx < 0 || qy < 0 || qx >= W || qy >= H {
                        continue;
                    }
                    let q = (qy * W + qx) as usize;
                    if ids[q] != ids[k] && (ids[q] == 0 || depth[q] > me + 0.6) {
                        c = mul(c, 0.42);
                        break;
                    }
                }
            }
            // saturación y viñeta ligeras
            let l = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
            let s = 1.12;
            let (fx, fy) = (px as f32 / W as f32 - 0.5, py as f32 / H as f32 - 0.5);
            let vig = 1.0 - (fx * fx + fy * fy) * 0.35;
            let c = [
                ((l + (c[0] - l) * s) * vig).clamp(0.0, 1.0),
                ((l + (c[1] - l) * s) * vig).clamp(0.0, 1.0),
                ((l + (c[2] - l) * s) * vig).clamp(0.0, 1.0),
            ];
            let col = Color::new(c[0], c[1], c[2], 1.0);
            for oy in 0..S {
                for ox in 0..S {
                    img.set_pixel((px * S + ox) as u32, (H * S - 1 - (py * S + oy)) as u32, col);
                }
            }
        }
    }
    let out = std::env::args().nth(1).unwrap_or("piloto.png".into());
    img.export_png(&out);
    // minimapa cenital
    let mut mm = Image::gen_image_color(N as u16, N as u16, Color::new(0.0, 0.0, 0.0, 1.0));
    for y in 0..N {
        for x in 0..N {
            let mut z = ZM - 1;
            while z > 0 && w.get(x, y, z) == AIR {
                z -= 1;
            }
            let m = w.get(x, y, z);
            let c = if m == WATER { [0.20, 0.62, 0.72] } else { mul(albedo(m, [x, y, z], [0.0; 3], 2), 0.85 + (z - 7) as f32 * 0.012) };
            mm.set_pixel(x as u32, (N - 1 - y) as u32, Color::new(c[0].min(1.0), c[1].min(1.0), c[2].min(1.0), 1.0));
        }
    }
    mm.export_png("minimapa.png");
    let scr = |x: i32, y: i32, z: i32| ((2 * (2 * (x - y) - cu as i32) + W / 2) * S, (2 * (x + y - 2 * z - cv as i32) + H / 2) * S);
    println!("heroe {:?} tenoch {:?} templo {:?}", scr(HERO.0, HERO.1, 24), scr(TENOCH.0, TENOCH.1, 21), scr(110, 150, 60));
    println!("listo: {out}");
}
