//! Láminas de piezas para revisión del PO (ticket 062): `QZ_ISO=piezas` (flora por bioma) y `QZ_ISO=obras`
//! (arquitectura y agua de la cuenca).
use super::mat::*;
use super::{Voxels, ZMAX};
use crate::mundo::piezas::{self, Lienzo, Planta};

pub const N: i32 = 384;
/// Nivel del suelo de las láminas (el agua queda un vóxel abajo).
const Z0: i32 = 8;

pub struct Denso {
    m: Vec<u8>,
    /// Rótulos: texto y punto del mundo sobre el que van.
    pub rotulos: Vec<(String, [f32; 3])>,
}

impl Voxels for Denso {
    fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        if x < 0 || y < 0 || z < 0 || x >= N || y >= N || z >= ZMAX {
            return AIR;
        }
        self.m[((z * N + y) * N + x) as usize]
    }
    fn to_land(&self, x: i32, y: i32) -> i32 {
        // agua solo en la franja de abajo: distancia al borde de la orilla
        if self.get(x, y, Z0 - 2) != WATER {
            return 0;
        }
        let mut d = 1;
        while d < 16 && [(d, 0), (-d, 0), (0, d), (0, -d)].iter().all(|(dx, dy)| matches!(self.get(x + dx, y + dy, Z0 - 2), WATER | AIR)) {
            d += 1;
        }
        d
    }
}

impl Lienzo for Denso {
    fn set(&mut self, x: i32, y: i32, z: i32, m: u8) {
        if x < 0 || y < 0 || z < 0 || x >= N || y >= N || z >= ZMAX {
            return;
        }
        self.m[((z * N + y) * N + x) as usize] = m;
    }
}

impl Denso {
    fn llano(suelo: u8) -> Denso {
        let mut d = Denso { m: vec![AIR; (N * N * ZMAX) as usize], rotulos: vec![] };
        d.fill(0, 0, 0, N, N, Z0 - 1, DIRT);
        d.fill(0, 0, Z0 - 1, N, N, Z0, suelo);
        d
    }
    pub fn ground(&self, x: f32, y: f32) -> f32 {
        let (x, y) = (x as i32, y as i32);
        let mut z = ZMAX - 1;
        while z > 0 && matches!(self.get(x, y, z), AIR | WATER) {
            z -= 1;
        }
        (z + 1) as f32
    }
}

/// Un punto a `k` pasos a lo ancho de la pantalla y `fila` hacia abajo, alrededor del centro.
fn lugar(k: f32, fila: f32) -> (i32, i32) {
    let c = N as f32 / 2.0;
    ((c + k * 15.0 + fila * 30.0) as i32, (c - k * 15.0 + fila * 30.0) as i32)
}

/// Flora: cada planta sobre un parche del suelo de su bioma, en dos filas.
pub fn flora() -> Denso {
    let mut d = Denso::llano(GRASS);
    let filas: [&[(Planta, u8)]; 2] = [
        &[(Planta::Ahuehuete, GRASS), (Planta::Encino, GRASS), (Planta::Ahuejote, SAND), (Planta::Maguey, GRASS), (Planta::Nopal, DRY), (Planta::Mezquite, DRY)],
        &[(Planta::Pino, NEEDLES), (Planta::Pochote, JUNGLE), (Planta::Amate, JUNGLE), (Planta::Tule, SAND), (Planta::Flores, GRASS)],
    ];
    for (fi, fila) in filas.iter().enumerate() {
        let n = fila.len() as f32;
        for (i, &(p, suelo)) in fila.iter().enumerate() {
            let (x, y) = lugar((i as f32 - (n - 1.0) / 2.0) * 1.3, fi as f32 * 2.2 - 1.3);
            d.fill(x - 8, y - 8, Z0 - 1, x + 9, y + 9, Z0, suelo);
            p.dibujar(&mut d, x, y, Z0, 11 + i as i32);
            d.rotulos.push((p.nombre().to_string(), [x as f32, y as f32, Z0 as f32 - 4.0]));
        }
    }
    d
}

/// Obras en tierra: casa de adobe, casa de estuco, jacal y el templo doble.
pub fn obras() -> Denso {
    let mut d = Denso::llano(GRASS);
    for (k, nombre, muro, paja, (w, h)) in [(-3.3, "casa de adobe", ADOBE, false, (20, 14)), (-1.8, "casa de estuco", STUCCO, false, (20, 14)), (-0.3, "jacal", ADOBE, true, (16, 12))] {
        let (x, y) = lugar(k, -1.9);
        piezas::casa(&mut d, x, y, Z0, w, 16, h, muro, paja);
        d.rotulos.push((nombre.into(), [x as f32 + w as f32 / 2.0, y as f32 + 16.0, Z0 as f32 - 2.0]));
    }
    let (x, y) = lugar(1.9, 0.2);
    piezas::templo(&mut d, x, y, Z0);
    d.rotulos.push(("templo doble".into(), [x as f32 + 4.0, y as f32 + 62.0, Z0 as f32 - 2.0]));
    d
}

/// Obras en el agua: chinampas (maíz, hortaliza, flores), calzada con puente, canoa y tule en la orilla.
pub fn agua() -> Denso {
    let mut d = Denso::llano(GRASS);
    for y in 0..N {
        for x in 0..N {
            let v = x + y;
            if v > N - 70 {
                d.fill(x, y, 0, x + 1, y + 1, 2, MUD);
                d.fill(x, y, 2, x + 1, y + 1, Z0 - 1, WATER);
                d.set(x, y, Z0 - 1, AIR);
            } else if v > N - 76 {
                d.set(x, y, Z0 - 1, SAND);
            }
        }
    }
    let (x, y) = lugar(-3.0, 0.3);
    for (i, cultivo) in [0, 1, 2].iter().enumerate() {
        piezas::chinampa(&mut d, x + i as i32 * 26, y - i as i32 * 26, 2, Z0 - 1, 20, 40, *cultivo);
    }
    d.rotulos.push(("chinampas".into(), [x as f32 + 36.0, y as f32 - 10.0, Z0 as f32 + 10.0]));
    let (x, y) = lugar(0.6, -0.3);
    piezas::calzada(&mut d, x, y, 2, Z0 - 1, 80, 12);
    for xx in x + 36..x + 46 {
        for yy in y..y + 12 {
            d.fill(xx, yy, 2, xx + 1, yy + 1, Z0 - 1, WATER);
            d.set(xx, yy, Z0 - 1, AIR);
        }
    }
    piezas::puente(&mut d, x + 36, y, Z0 - 1, 10, 12);
    d.rotulos.push(("calzada y puente".into(), [x as f32 + 41.0, y as f32 + 16.0, Z0 as f32 - 2.0]));
    let (x, y) = lugar(2.6, 1.0);
    piezas::canoa(&mut d, x, y, Z0 - 2);
    d.rotulos.push(("canoa".into(), [x as f32 + 7.0, y as f32 + 5.0, Z0 as f32 - 2.0]));
    let (x, y) = lugar(-1.2, -1.15);
    Planta::Tule.dibujar(&mut d, x, y, Z0 - 1, 5);
    Planta::Tule.dibujar(&mut d, x + 9, y - 6, Z0 - 1, 6);
    d.rotulos.push(("tule".into(), [x as f32 + 4.0, y as f32 + 4.0, Z0 as f32 - 2.0]));
    d
}
