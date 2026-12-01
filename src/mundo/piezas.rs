//! Piezas de vóxeles (ticket 062, `docs/definiciones/mundo-abierto-mexica.md` D7): flora por bioma y arquitectura de
//! la cuenca, parametrizadas y deterministas (misma entrada → mismos vóxeles). Salen del piloto aprobado
//! (`tools/piloto-iso/`) y de la investigación (`docs/investigacion/`: encino, pino, mezquite, maguey, nopal, tule,
//! ahuejote, amate y selva). Dos especies no vienen de las notas y se eligieron por ser propias de su región: el
//! ahuehuete (el árbol de Chapultepec) y el pochote (*Ceiba aesculifolia*, náhuatl *pochotl*, de la tierra caliente;
//! se evita la ceiba para no mezclar con lo maya). En la cuenca no hay palmeras.
#![allow(clippy::too_many_arguments)]

use super::Bioma;
use crate::iso::hash3;
use crate::iso::mat::*;

/// Donde se dibujan las piezas (coordenadas absolutas de vóxel).
pub trait Lienzo {
    fn set(&mut self, x: i32, y: i32, z: i32, m: u8);
    fn fill(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, m: u8) {
        for z in z0..z1 {
            for y in y0..y1 {
                for x in x0..x1 {
                    self.set(x, y, z, m);
                }
            }
        }
    }
}

/// Plantas del mundo generado.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Planta {
    /// Árbol grande de copa redonda (ahuehuete, el árbol de Chapultepec).
    Ahuehuete,
    /// Encino: copa redonda más chica y oscura.
    Encino,
    /// Sauce columnar de las chinampas y las orillas.
    Ahuejote,
    Maguey,
    Nopal,
    Pino,
    /// Árbol bajo y ralo del semidesierto.
    Mezquite,
    /// Pochote de la tierra caliente: tronco con contrafuertes y copa en sombrilla.
    Pochote,
    /// Árbol de hoja ancha de la tierra caliente (amate).
    Amate,
    /// Tulares en la orilla.
    Tule,
    /// Matas de flores (cempasúchil).
    Flores,
}

impl Planta {
    /// ¿Ocupa su casilla para la colisión?
    pub fn bloquea(self) -> bool {
        !matches!(self, Planta::Flores | Planta::Tule)
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Planta::Ahuehuete => "ahuehuete",
            Planta::Encino => "encino",
            Planta::Ahuejote => "ahuejote",
            Planta::Maguey => "maguey",
            Planta::Nopal => "nopal",
            Planta::Pino => "pino",
            Planta::Mezquite => "mezquite",
            Planta::Pochote => "pochote",
            Planta::Amate => "amate",
            Planta::Tule => "tule",
            Planta::Flores => "cempasúchil",
        }
    }

    /// Dibuja la planta con su base en `(x, y, z0)`.
    pub fn dibujar(self, lz: &mut dyn Lienzo, x: i32, y: i32, z0: i32, seed: i32) {
        match self {
            Planta::Ahuehuete => copa_redonda(lz, x, y, z0, seed, 9, 5, 6.0, 3.5, LEAF, LEAF2),
            Planta::Encino => copa_redonda(lz, x, y, z0, seed, 5, 3, 4.5, 2.0, OAK, LEAF),
            Planta::Amate => copa_redonda(lz, x, y, z0, seed, 7, 4, 5.5, 2.5, JUNGLE_LEAF, LEAF2),
            Planta::Ahuejote => ahuejote(lz, x, y, z0),
            Planta::Maguey => maguey(lz, x, y, z0),
            Planta::Nopal => nopal(lz, x, y, z0, seed),
            Planta::Pino => pino(lz, x, y, z0, seed),
            Planta::Mezquite => mezquite(lz, x, y, z0, seed),
            Planta::Pochote => pochote(lz, x, y, z0, seed),
            Planta::Tule => tule(lz, x, y, z0, seed),
            Planta::Flores => flores(lz, x, y, z0, seed),
        }
    }
}

/// La flora de cada bioma, con su peso relativo.
pub fn flora(b: Bioma) -> &'static [(Planta, u32)] {
    use Planta::*;
    match b {
        Bioma::Cuenca => &[(Ahuehuete, 3), (Maguey, 3), (Nopal, 2), (Flores, 3), (Encino, 1)],
        Bioma::Chichimeca => &[(Nopal, 4), (Maguey, 3), (Mezquite, 3), (Flores, 1)],
        Bioma::Pinar => &[(Pino, 6), (Encino, 3), (Flores, 1)],
        Bioma::Caliente => &[(Amate, 4), (Pochote, 2), (Flores, 1)],
        Bioma::Altos => &[(Pino, 4), (Encino, 3), (Maguey, 2), (Nopal, 1)],
    }
}

/// Qué tan poblado de plantas está cada bioma (probabilidad por casilla candidata).
pub fn densidad(b: Bioma) -> f32 {
    match b {
        Bioma::Cuenca => 0.22,
        Bioma::Chichimeca => 0.25,
        Bioma::Pinar => 0.75,
        Bioma::Caliente => 0.8,
        Bioma::Altos => 0.5,
    }
}

fn copa_redonda(lz: &mut dyn Lienzo, x: i32, y: i32, z0: i32, seed: i32, tronco: i32, tronco_var: i32, r0: f32, r_var: f32, hoja: u8, hoja_luz: u8) {
    let th = tronco + (hash3(seed, 4, 1) * tronco_var as f32) as i32;
    lz.fill(x, y, z0 - 1, x + 2, y + 2, z0 + th, TRUNK);
    let r = r0 + hash3(seed, 5, 1) * r_var;
    let (cz, ri) = (z0 as f32 + th as f32 + r * 0.6, r.ceil() as i32 + 1);
    for dz in -ri..=ri {
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let (fx, fy, fz) = (dx as f32 - 0.5, dy as f32 - 0.5, dz as f32 * 1.25);
                let d = (fx * fx + fy * fy + fz * fz).sqrt() + (hash3(x + dx, y + dy, dz + 50) - 0.5) * 1.6;
                if d < r {
                    let m = if dz > 0 && hash3(x + dx, y + dy, dz) > 0.5 { hoja_luz } else { hoja };
                    lz.set(x + 1 + dx, y + 1 + dy, cz as i32 + dz, m);
                }
            }
        }
    }
}

fn ahuejote(lz: &mut dyn Lienzo, x: i32, y: i32, z0: i32) {
    lz.fill(x, y, z0 - 1, x + 1, y + 1, z0 + 4, TRUNK);
    for z in z0 + 2..z0 + 18 {
        let r: i32 = if !(z0 + 5..=z0 + 15).contains(&z) { 1 } else { 2 };
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r + 1 && hash3(x + dx, y + dy, z) > 0.12 {
                    lz.set(x + dx, y + dy, z, if hash3(x + dx, y + dy, z + 3) > 0.6 { LEAF2 } else { LEAF });
                }
            }
        }
    }
}

fn maguey(lz: &mut dyn Lienzo, x: i32, y: i32, z0: i32) {
    lz.fill(x, y, z0, x + 1, y + 1, z0 + 3, MAGUEY);
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        lz.set(x + dx, y + dy, z0, MAGUEY);
        lz.set(x + dx, y + dy, z0 + 1, MAGUEY);
        lz.set(x + 2 * dx, y + 2 * dy, z0 + 1, MAGUEY);
    }
    for (dx, dy) in [(1, 1), (-1, -1), (1, -1), (-1, 1)] {
        lz.set(x + dx, y + dy, z0, MAGUEY);
    }
}

fn nopal(lz: &mut dyn Lienzo, x: i32, y: i32, z0: i32, seed: i32) {
    // pencas planas encadenadas, alternando de plano, con tunas rojas en los bordes
    lz.fill(x, y, z0 - 1, x + 1, y + 1, z0 + 2, NOPAL);
    let pencas = 3 + (hash3(seed, 6, 2) * 3.0) as i32;
    for i in 0..pencas {
        let (px, py, pz) = (x + (i % 3) - 1, y + ((i + 1) % 3) - 1, z0 + 1 + i * 2);
        let en_x = i % 2 == 0;
        for a in -1..=1 {
            for b in 0..3 {
                let (vx, vy) = if en_x { (px + a, py) } else { (px, py + a) };
                lz.set(vx, vy, pz + b, NOPAL);
            }
        }
        if hash3(seed, i, 9) > 0.5 {
            let (vx, vy) = if en_x { (px + 1, py) } else { (px, py + 1) };
            lz.set(vx, vy, pz + 3, TUNA);
        }
    }
}

fn pino(lz: &mut dyn Lienzo, x: i32, y: i32, z0: i32, seed: i32) {
    let h = 18 + (hash3(seed, 7, 3) * 8.0) as i32;
    lz.fill(x, y, z0 - 1, x + 1, y + 1, z0 + h, TRUNK);
    // capas cónicas de agujas
    let base = z0 + 5;
    for z in base..z0 + h + 2 {
        let t = (z - base) as f32 / (z0 + h + 2 - base) as f32;
        let r = (4.2 * (1.0 - t) + 0.6) * if (z - base) % 4 == 0 { 1.0 } else { 0.82 };
        let ri = r.ceil() as i32;
        for dy in -ri..=ri {
            for dx in -ri..=ri {
                let d = ((dx * dx + dy * dy) as f32).sqrt() + (hash3(x + dx, y + dy, z) - 0.5) * 0.8;
                if d < r {
                    lz.set(x + dx, y + dy, z, if hash3(x + dx, y + dy, z + 5) > 0.7 { LEAF } else { PINE });
                }
            }
        }
    }
}

fn mezquite(lz: &mut dyn Lienzo, x: i32, y: i32, z0: i32, seed: i32) {
    // tronco torcido y copa ancha, plana y rala
    let lean = if hash3(seed, 8, 4) > 0.5 { 1 } else { -1 };
    for z in 0..6 {
        let off = if z > 2 { lean } else { 0 };
        lz.set(x + off, y, z0 - 1 + z, TRUNK);
    }
    let (cx, cz) = (x + lean, z0 + 6);
    for dz in 0..3 {
        let r = 5 - dz;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r && hash3(cx + dx, y + dy, cz + dz) > 0.45 {
                    lz.set(cx + dx, y + dy, cz + dz, MESQUITE);
                }
            }
        }
    }
}

fn pochote(lz: &mut dyn Lienzo, x: i32, y: i32, z0: i32, seed: i32) {
    let h = 24 + (hash3(seed, 9, 5) * 6.0) as i32;
    lz.fill(x - 1, y - 1, z0 - 1, x + 2, y + 2, z0 + h, BARK);
    // contrafuertes
    for (dx, dy) in [(2, 0), (-2, 0), (0, 2), (0, -2)] {
        lz.fill(x + dx, y + dy, z0 - 1, x + dx + 1, y + dy + 1, z0 + 3, BARK);
    }
    // copa en sombrilla, ancha y delgada
    let cz = z0 + h;
    for dz in 0..4 {
        let r = 11 - dz * 2;
        for dy in -r..=r {
            for dx in -r..=r {
                let d = ((dx * dx + dy * dy) as f32).sqrt() + (hash3(x + dx, y + dy, cz + dz) - 0.5) * 2.0;
                if d < r as f32 {
                    lz.set(x + dx, y + dy, cz + dz, if dz > 1 && hash3(x + dx, y + dy, dz) > 0.5 { LEAF2 } else { JUNGLE_LEAF });
                }
            }
        }
    }
}

fn tule(lz: &mut dyn Lienzo, x: i32, y: i32, z0: i32, seed: i32) {
    for i in 0..9 {
        let (dx, dy) = ((hash3(seed, i, 11) * 6.0) as i32 - 3, (hash3(seed, i, 12) * 6.0) as i32 - 3);
        let h = 3 + (hash3(seed, i, 13) * 4.0) as i32;
        lz.fill(x + dx, y + dy, z0 - 1, x + dx + 1, y + dy + 1, z0 + h, REED);
    }
}

fn flores(lz: &mut dyn Lienzo, x: i32, y: i32, z0: i32, seed: i32) {
    for i in 0..7 {
        let (dx, dy) = ((hash3(seed, i, 4) * 6.0) as i32 - 3, (hash3(seed, i, 5) * 6.0) as i32 - 3);
        lz.set(x + dx, y + dy, z0, FLOWER);
    }
}

// ---------------------------------------------------------------- arquitectura

/// Casa de adobe o de estuco con zócalo de piedra, franja roja, puerta (+y) y ventana (+x). Con `paja`, jacal con
/// techo de paja a dos aguas.
pub fn casa(lz: &mut dyn Lienzo, x0: i32, y0: i32, z0: i32, sw: i32, sd: i32, sh: i32, muro: u8, paja: bool) {
    lz.fill(x0, y0, z0, x0 + sw, y0 + sd, z0 + sh, muro);
    lz.fill(x0, y0, z0, x0 + sw, y0 + sd, z0 + 2, STONE);
    for x in x0..x0 + sw {
        for y in y0..y0 + sd {
            if x == x0 || y == y0 || x == x0 + sw - 1 || y == y0 + sd - 1 {
                lz.set(x, y, z0 + sh - 2, RED);
                lz.set(x, y, z0 + sh, muro);
            }
        }
    }
    let dx = x0 + sw / 2 - 2;
    lz.fill(dx, y0 + sd - 1, z0 + 2, dx + 4, y0 + sd, z0 + 11, DOOR);
    lz.fill(x0 + sw - 1, y0 + 5, z0 + 7, x0 + sw, y0 + 8, z0 + 10, DOOR);
    if paja {
        for s in 0..7 {
            lz.fill(x0 - 1 + s, y0 - 1, z0 + sh + 1 + s, x0 + sw + 1 - s, y0 + sd + 1, z0 + sh + 2 + s, THATCH);
        }
    }
}

/// El templo doble (Huitzilopochtli en rojo, Tláloc en azul) con escalinatas hacia +y, sobre una base de 60×60
/// vóxeles centrada en `(cx, cy)`.
pub fn templo(lz: &mut dyn Lienzo, cx: i32, cy: i32, z0: i32) {
    templo_cuerpos(lz, cx, cy, z0, 4);
}

/// El templo doble en una etapa temprana (074): tres cuerpos en vez de cuatro, 48 vóxeles de lado. Es el de
/// Tenochtitlan en tiempos de Acamapichtli: cabe en el islote y deja paso alrededor.
pub fn templo_etapa(lz: &mut dyn Lienzo, cx: i32, cy: i32, z0: i32) {
    templo_cuerpos(lz, cx, cy, z0, 3);
}

fn templo_cuerpos(lz: &mut dyn Lienzo, cx: i32, cy: i32, z0: i32, cuerpos: i32) {
    let base = 12 + 6 * (cuerpos - 1);
    for k in 0..cuerpos {
        let h = base - 6 * k;
        let zk = z0 + 7 * k;
        lz.fill(cx - h, cy - h, zk, cx + h, cy + h, zk + 7, STONE);
        for x in cx - h..cx + h {
            for y in cy - h..cy + h {
                if x == cx - h || y == cy - h || x == cx + h - 1 || y == cy + h - 1 {
                    lz.set(x, y, zk + 6, RED);
                }
            }
        }
    }
    let ztop = z0 + 7 * cuerpos;
    let htop = 12;
    for (sx0, sx1) in [(cx - 11, cx - 2), (cx + 2, cx + 11)] {
        for y in (cy + htop)..(cy + htop + 30) {
            let hz = ztop - (y - (cy + htop));
            if hz <= z0 {
                break;
            }
            lz.fill(sx0, y, z0 - 1, sx1, y + 1, hz, STAIR);
            lz.fill(sx0 - 2, y, z0 - 1, sx0, y + 1, hz + 1, STUCCO);
            lz.fill(sx1, y, z0 - 1, sx1 + 2, y + 1, hz + 1, STUCCO);
        }
    }
    for (x0, col) in [(cx - 11, RED), (cx + 1, BLUE)] {
        let (y0, y1) = (cy - 10, cy + 4);
        lz.fill(x0, y0, ztop, x0 + 10, y1, ztop + 9, STUCCO);
        lz.fill(x0 + 3, y1 - 1, ztop, x0 + 7, y1, ztop + 6, DOOR);
        lz.fill(x0, y0, ztop + 7, x0 + 10, y1, ztop + 9, col);
        for s in 0..5 {
            let m = if s % 2 == 0 { col } else { WHITE };
            lz.fill(x0 + 1 + s / 2, y0 + 1 + s / 2, ztop + 9 + s * 2, x0 + 9 - s / 2, y1 - 1 - s / 2, ztop + 11 + s * 2, m);
        }
        lz.fill(x0 + 4, y1 + 3, ztop, x0 + 6, y1 + 5, ztop + 2, STONE);
        lz.fill(x0 + 4, y1 + 3, ztop + 2, x0 + 6, y1 + 5, ztop + 4, FIRE);
    }
}

// ---------------------------------------------------------------- ruinas (ticket 064)

/// Pirámide escalonada en talud-tablero: cada cuerpo tiene un talud inclinado y un tablero vertical enmarcado; la
/// escalinata sube por +y. `musgo` cubre de verde parte de la piedra (ruinas en abandono).
pub fn piramide(lz: &mut dyn Lienzo, cx: i32, cy: i32, z0: i32, half: i32, cuerpos: i32, alto: i32, piedra: u8, musgo: bool) {
    let mut h = half;
    let mut z = z0;
    let paso = (half - 6) / cuerpos.max(1);
    for k in 0..cuerpos {
        let talud = alto * 2 / 3;
        for dz in 0..talud {
            let r = h - dz / 2;
            lz.fill(cx - r, cy - r, z + dz, cx + r, cy + r, z + dz + 1, piedra);
        }
        let r = h - talud / 2;
        lz.fill(cx - r, cy - r, z + talud, cx + r, cy + r, z + alto, piedra);
        // marco del tablero
        for x in cx - r..cx + r {
            for y in cy - r..cy + r {
                if x == cx - r || y == cy - r || x == cx + r - 1 || y == cy + r - 1 {
                    lz.set(x, y, z + talud, STONE_DARK);
                    lz.set(x, y, z + alto - 1, STONE_DARK);
                }
            }
        }
        if musgo {
            for x in cx - r..cx + r {
                for y in cy - r..cy + r {
                    if hash3(x, y, z + k) > 0.78 {
                        lz.set(x, y, z + alto, if hash3(x, y, 3) > 0.5 { GRASS } else { LEAF });
                    }
                }
            }
        }
        z += alto;
        h -= paso;
    }
    // escalinata por el frente (+y)
    let top = z;
    let ancho = (half / 4).max(3);
    for y in (cy + h)..(cy + half + (top - z0)) {
        let hz = top - (y - (cy + h));
        if hz <= z0 {
            break;
        }
        lz.fill(cx - ancho, y, z0 - 1, cx + ancho, y + 1, hz, STAIR);
    }
}

/// Teotihuacan en ruinas: la Pirámide del Sol, la de la Luna al norte y la Calzada de los Muertos entre ellas (la
/// calzada la pone el terreno). Coordenadas: el Sol en `(cx, cy)`.
pub fn teotihuacan(lz: &mut dyn Lienzo, cx: i32, cy: i32, z0: i32) {
    piramide(lz, cx, cy, z0, 40, 5, 9, STONE, true);
    piramide(lz, cx + 4, cy - 150, z0, 28, 4, 8, STONE, true);
    // la Ciudadela al sur: plataforma con el templo de la Serpiente Emplumada (azul y conchas)
    let (qx, qy) = (cx - 2, cy + 120);
    lz.fill(qx - 34, qy - 34, z0 - 1, qx + 34, qy + 34, z0 + 3, STONE);
    lz.fill(qx - 28, qy - 28, z0, qx + 28, qy + 28, z0 + 4, AIR);
    lz.fill(qx - 28, qy - 28, z0 - 1, qx + 28, qy + 28, z0, PATH);
    piramide(lz, qx, qy - 8, z0, 14, 3, 6, BLUE, false);
    for i in 0..6 {
        lz.set(qx - 10 + i * 4, qy + 7, z0 + 3, SHELL);
    }
}

/// Tula en ruinas: la Pirámide B con los cuatro atlantes, el muro de serpientes (coatepantli) y las columnas rotas
/// del Palacio Quemado.
pub fn tula(lz: &mut dyn Lienzo, cx: i32, cy: i32, z0: i32) {
    piramide(lz, cx, cy, z0, 22, 5, 5, STONE, true);
    let top = z0 + 25;
    for (dx, dy) in [(-6, -4), (-2, -4), (2, -4), (6, -4)] {
        let (x, y) = (cx + dx, cy + dy);
        lz.fill(x, y, top, x + 2, y + 2, top + 12, BASALT);
        lz.fill(x - 1, y - 1, top + 12, x + 3, y + 3, top + 14, BASALT); // tocado de plumas
        lz.set(x, y + 1, top + 6, GOLD_DULL); // pectoral de mariposa
    }
    // coatepantli: muro bajo con franjas de serpiente
    for x in cx - 30..cx + 30 {
        for z in 0..4 {
            lz.set(x, cy - 30, z0 + z, if (x + z) % 4 < 2 { RED } else { WHITE });
        }
    }
    // columnas rotas
    for i in 0..10 {
        let (x, y) = (cx - 26 + (i % 5) * 6, cy + 30 + (i / 5) * 8);
        let h = 2 + (hash3(x, y, 9) * 7.0) as i32;
        lz.fill(x, y, z0 - 1, x + 2, y + 2, z0 + h, STONE);
    }
}

/// Xochicalco: la pirámide de la Serpiente Emplumada en lo alto de terrazas, con su friso de plumas.
pub fn xochicalco(lz: &mut dyn Lienzo, cx: i32, cy: i32, z0: i32) {
    for k in 0..3 {
        let r = 44 - k * 10;
        lz.fill(cx - r, cy - r, z0 - 1, cx + r, cy + r, z0 + k * 4 + 3, STONE);
    }
    let z = z0 + 11;
    piramide(lz, cx, cy, z, 14, 1, 10, STONE, true);
    // friso: serpiente emplumada en verde y rojo sobre el talud
    for x in cx - 13..cx + 13 {
        let off = ((x as f32 * 0.6).sin() * 2.0) as i32;
        lz.set(x, cy + 13, z + 3 + off, FEATHER_GREEN);
        lz.set(x, cy + 13, z + 4 + off, if x % 3 == 0 { RED } else { FEATHER_GREEN });
    }
}

/// Cholula: el Tlachihualtépetl, "cerro hecho a mano", cubierto de vegetación, y el templo de Quetzalcóatl de la
/// ciudad a su lado (el relieve del cerro lo pone el terreno; aquí, la vegetación y el templo).
pub fn cholula(lz: &mut dyn Lienzo, cx: i32, cy: i32, z0: i32) {
    piramide(lz, cx + 70, cy + 20, z0, 18, 3, 7, STUCCO, false);
    lz.fill(cx + 62, cy + 12, z0 + 21, cx + 78, cy + 26, z0 + 30, WHITE);
    lz.fill(cx + 62, cy + 12, z0 + 30, cx + 78, cy + 26, z0 + 33, RED);
}

/// Altar del viento (Ehécatl): pedestal redondo de piedra con franja de pluma verde y un caracol encima (070).
pub fn altar_viento(lz: &mut dyn Lienzo, cx: i32, cy: i32, z0: i32) {
    for y in -3..=3 {
        for x in -3..=3 {
            if x * x + y * y <= 10 {
                lz.fill(cx + x, cy + y, z0 - 1, cx + x + 1, cy + y + 1, z0 + 4, STONE);
                if x * x + y * y >= 6 {
                    lz.set(cx + x, cy + y, z0 + 2, FEATHER_GREEN);
                }
            }
        }
    }
    lz.fill(cx - 1, cy - 1, z0 + 4, cx + 1, cy + 1, z0 + 6, SHELL);
}

/// Boca del Mictlán (072): dos jambas de basalto con un dintel de cráneos esquemáticos y la oscuridad detrás.
pub fn boca_mictlan(lz: &mut dyn Lienzo, cx: i32, cy: i32, z0: i32) {
    // la peña de atrás, irregular, a la que se abre la cueva
    for y in cy - 12..cy - 3 {
        for x in cx - 12..cx + 12 {
            let borde = (x - cx).abs().max((cy - 7 - y).abs() * 2);
            let alto = 22 - borde / 2 + (hash3(x / 2, y / 2, 72) * 5.0) as i32;
            if alto > 2 {
                lz.fill(x, y, z0 - 1, x + 1, y + 1, z0 + alto, ROCK);
            }
        }
    }
    // la oscuridad del fondo
    lz.fill(cx - 4, cy - 8, z0 - 1, cx + 4, cy - 3, z0 + 16, VOID);
    // jambas y dintel
    for x in [cx - 8, cx + 4] {
        lz.fill(x, cy - 4, z0 - 1, x + 4, cy + 2, z0 + 16, STONE_DARK);
    }
    lz.fill(cx - 8, cy - 4, z0 + 16, cx + 8, cy + 2, z0 + 20, STONE_DARK);
    for x in (cx - 6..cx + 6).step_by(3) {
        lz.fill(x, cy + 1, z0 + 17, x + 2, cy + 2, z0 + 19, WHITE);
    }
    // el umbral: un piso de basalto que se hunde hacia la oscuridad
    lz.fill(cx - 4, cy - 4, z0 - 2, cx + 4, cy + 3, z0, BASALT);
    lz.fill(cx - 4, cy - 4, z0 - 1, cx + 4, cy - 1, z0, VOID);
}

/// Templo de 1325: plataforma baja de tierra con escalera y un adoratorio de tule y paja encima.
pub fn templo_tule(lz: &mut dyn Lienzo, cx: i32, cy: i32, z0: i32) {
    lz.fill(cx - 10, cy - 10, z0 - 1, cx + 10, cy + 10, z0 + 5, ADOBE);
    for (i, y) in (cy + 10..cy + 16).enumerate() {
        lz.fill(cx - 3, y, z0 - 1, cx + 3, y + 1, z0 + 5 - i as i32, STAIR);
    }
    casa(lz, cx - 5, cy - 5, z0 + 5, 10, 9, 7, REED, true);
    lz.fill(cx - 1, cy + 6, z0 + 5, cx + 1, cy + 8, z0 + 7, FIRE);
}

/// Cultivo de una chinampa (la tierra la pone el terreno): maíz, hortaliza o flores y ahuejotes en una orilla.
pub fn cultivo(lz: &mut dyn Lienzo, x0: i32, y0: i32, z: i32, w: i32, d: i32, cultivo: i32) {
    for y in y0 + 2..y0 + d - 2 {
        for x in x0 + 2..x0 + w - 2 {
            let (px, py) = (x - x0, y - y0);
            match cultivo {
                0 if px % 3 == 0 && py % 2 == 0 => {
                    let h = 3 + (hash3(x, y, 1) * 3.0) as i32;
                    lz.fill(x, y, z, x + 1, y + 1, z + h, MAIZE);
                    lz.set(x, y, z + h, TASSEL);
                }
                1 if px % 2 == 0 => lz.set(x, y, z, if hash3(x, y, 2) > 0.5 { LEAF2 } else { LEAF }),
                2 if hash3(x, y, 3) > 0.6 => lz.set(x, y, z, FLOWER),
                _ => {}
            }
        }
    }
    let mut yy = y0 + 5;
    while yy < y0 + d - 2 {
        ahuejote(lz, x0, yy, z);
        yy += 19;
    }
}

/// Chinampa: parcela de lodo y tierra levantada sobre el agua hasta `z_agua`, con un cultivo (0 maíz, 1 hortaliza,
/// 2 flores) y ahuejotes en una orilla.
pub fn chinampa(lz: &mut dyn Lienzo, x0: i32, y0: i32, z_lecho: i32, z_agua: i32, w: i32, d: i32, tipo: i32) {
    lz.fill(x0, y0, z_lecho, x0 + w, y0 + d, z_agua, MUD);
    lz.fill(x0, y0, z_agua, x0 + w, y0 + d, z_agua + 1, SOIL);
    cultivo(lz, x0, y0, z_agua + 1, w, d, tipo);
}

/// Calzada de piedra sobre el agua, a lo largo de x, con bordillo y postes.
pub fn calzada(lz: &mut dyn Lienzo, x0: i32, y0: i32, z_lecho: i32, z_agua: i32, largo: i32, ancho: i32) {
    for x in x0..x0 + largo {
        for y in y0..y0 + ancho {
            let edge = y == y0 || y == y0 + ancho - 1;
            lz.fill(x, y, z_lecho, x + 1, y + 1, z_agua, STONE);
            lz.set(x, y, z_agua, if edge { STONE } else { PATH });
            if edge && x % 6 == 0 {
                lz.set(x, y, z_agua + 1, STONE);
            }
        }
    }
}

/// Puente de madera sobre un corte de calzada (deja el agua debajo).
pub fn puente(lz: &mut dyn Lienzo, x0: i32, y0: i32, z_agua: i32, largo: i32, ancho: i32) {
    lz.fill(x0, y0, z_agua, x0 + largo, y0 + ancho, z_agua + 1, WOOD);
}

/// Canoa (acalli) a lo largo de x, flotando con el fondo en `z`.
pub fn canoa(lz: &mut dyn Lienzo, x: i32, y: i32, z: i32) {
    for i in 0..14 {
        let half = if i == 0 || i == 13 { 0 } else { 1 };
        lz.fill(x + i, y - half, z, x + i + 1, y + half + 1, z + 1, WOOD);
        lz.set(x + i, y - half, z + 1, WOOD);
        lz.set(x + i, y + half, z + 1, WOOD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Mapa(BTreeMap<(i32, i32, i32), u8>);
    impl Lienzo for Mapa {
        fn set(&mut self, x: i32, y: i32, z: i32, m: u8) {
            self.0.insert((x, y, z), m);
        }
    }

    const TODAS: [Planta; 11] = [
        Planta::Ahuehuete,
        Planta::Encino,
        Planta::Ahuejote,
        Planta::Maguey,
        Planta::Nopal,
        Planta::Pino,
        Planta::Mezquite,
        Planta::Pochote,
        Planta::Amate,
        Planta::Tule,
        Planta::Flores,
    ];

    #[test]
    fn the_same_piece_with_the_same_input_gives_the_same_voxels() {
        for p in TODAS {
            let (mut a, mut b) = (Mapa::default(), Mapa::default());
            p.dibujar(&mut a, 40, 50, 12, 7);
            p.dibujar(&mut b, 40, 50, 12, 7);
            assert_eq!(a.0, b.0, "{p:?}");
            assert!(!a.0.is_empty(), "{p:?} dibuja algo");
        }
        let (mut a, mut b) = (Mapa::default(), Mapa::default());
        templo(&mut a, 100, 100, 8);
        templo(&mut b, 100, 100, 8);
        assert_eq!(a.0, b.0);
        // otra semilla da otro árbol
        let (mut c, mut d) = (Mapa::default(), Mapa::default());
        Planta::Pino.dibujar(&mut c, 0, 0, 10, 1);
        Planta::Pino.dibujar(&mut d, 0, 0, 10, 2);
        assert_ne!(c.0, d.0);
    }

    /// La flora nativa de cada bioma (notas de `docs/investigacion/` más ahuehuete y pochote, ver el encabezado).
    fn nativa(b: Bioma) -> &'static [Planta] {
        use Planta::*;
        match b {
            Bioma::Cuenca => &[Ahuehuete, Encino, Ahuejote, Maguey, Nopal, Tule, Flores],
            Bioma::Chichimeca => &[Nopal, Maguey, Mezquite, Flores],
            Bioma::Pinar => &[Pino, Encino, Flores],
            Bioma::Caliente => &[Amate, Pochote, Tule, Flores],
            Bioma::Altos => &[Pino, Encino, Maguey, Nopal, Flores],
        }
    }

    #[test]
    fn each_biome_only_lists_its_own_flora() {
        for b in [Bioma::Cuenca, Bioma::Chichimeca, Bioma::Pinar, Bioma::Caliente, Bioma::Altos] {
            for (p, _) in flora(b) {
                assert!(nativa(b).contains(p), "{p:?} no es de {b:?}");
            }
        }
        // nada de flora tropical en la cuenca ni en los pinares
        for b in [Bioma::Cuenca, Bioma::Pinar, Bioma::Altos, Bioma::Chichimeca] {
            assert!(!flora(b).iter().any(|(p, _)| matches!(p, Planta::Pochote | Planta::Amate)), "{b:?}");
        }
    }
}
