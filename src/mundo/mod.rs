//! Mundo abierto continuo por trozos (ticket 061, `docs/definiciones/mundo-abierto-mexica.md` D1 y HU-1).
//!
//! - El mundo mide **1024×1024 casillas** en **trozos de 32×32**. Una casilla mide 8 vóxeles de lado en el motor
//!   isométrico (`crate::iso`).
//! - **Plan de región:** una rejilla gruesa (una celda por trozo) con bioma y altura base, sacada de la semilla.
//! - **Detalle puro:** la altura y el suelo de cada casilla son función de `(semilla, tx, ty)`. Por eso un trozo sale
//!   igual sin importar en qué orden se visite y los bordes entre trozos empalman.
//! - **Cambios del jugador** (obras, lo que se rompa): van aparte, en `cambios`, y se aplican al generar el trozo.
//!   Aplicar un cambio da un mundo nuevo que comparte los trozos que no se tocaron.
//! - Las anclas, los caminos pochtecas y los ríos los traza el plan en el ticket 064; la cuenca fija la estampa el 063.

pub mod cuenca;
pub mod piezas;
pub mod red;

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, OnceLock};

use crate::iso::{self, mat, Voxels};
use crate::rpg::motion::Grid;

/// Casillas de lado del mundo.
pub const LADO: i32 = 1024;
/// Casillas de lado de un trozo.
pub const TROZO: i32 = 32;
/// Trozos de lado del mundo.
pub const TROZOS: i32 = LADO / TROZO;
/// Vóxeles por casilla.
pub const VOX: i32 = iso::VOX;
/// Altura (en vóxeles) de la superficie del agua: hay agua en las columnas más bajas que esto.
pub const NIVEL_AGUA: i32 = 12;
/// Lo más que se sube a pie de una casilla a la vecina (en vóxeles); más alto es un risco.
pub const SUBIDA: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, serde::Deserialize)]
pub enum Bioma {
    /// La cuenca de México (el 063 la sustituye por el mapa fijo).
    Cuenca,
    /// Semidesierto chichimeca, al norte.
    Chichimeca,
    /// Pinares del poniente.
    Pinar,
    /// Tierra caliente, al sur.
    Caliente,
    /// Tierras altas del oriente, tras los volcanes.
    Altos,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Suelo {
    Pasto,
    Seco,
    Hojarasca,
    Selva,
    Roca,
    Arena,
    Lodo,
    /// Cumbres nevadas (cuenca, 063).
    Nieve,
    /// Tierra de chinampa levantada sobre el agua.
    Chinampa,
    /// Calzada sobre el agua.
    Calzada,
    /// Camino pochteca (064).
    Camino,
    /// Puente de madera sobre un río (064).
    Puente,
    /// Cauce de un río: agua por encima del nivel del lago (064).
    Rio,
}

impl Suelo {
    pub const TODOS: [Suelo; 13] = [
        Suelo::Pasto,
        Suelo::Seco,
        Suelo::Hojarasca,
        Suelo::Selva,
        Suelo::Roca,
        Suelo::Arena,
        Suelo::Lodo,
        Suelo::Nieve,
        Suelo::Chinampa,
        Suelo::Calzada,
        Suelo::Camino,
        Suelo::Puente,
        Suelo::Rio,
    ];
    /// El suelo por su nombre (`Debug`), para el guardado.
    pub fn de_nombre(n: &str) -> Option<Suelo> {
        Self::TODOS.iter().copied().find(|s| format!("{s:?}") == n)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Casilla {
    /// Altura del suelo en vóxeles.
    pub alt: u8,
    pub suelo: Suelo,
}

impl Casilla {
    pub fn agua(&self) -> bool {
        (self.alt as i32) < NIVEL_AGUA || self.suelo == Suelo::Rio
    }
}

/// Fuera del mundo: roca alta, nunca pisable.
const BORDE: Casilla = Casilla { alt: 90, suelo: Suelo::Roca };

/// Plan de región: una celda por trozo.
#[derive(Clone)]
pub struct Plan {
    pub bioma: Vec<Bioma>,
    pub base: Vec<f32>,
}

fn h64(seed: u64, a: i64, b: i64) -> u64 {
    let mut h = seed ^ 0x9E37_79B9_7F4A_7C15;
    for v in [a as u64, b as u64] {
        h ^= v.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h = (h ^ (h >> 31)).wrapping_mul(0x94D0_49BB_1331_11EB);
    }
    h ^ (h >> 29)
}

/// Desplazamiento del ruido por semilla (cada semilla lee otra región del mismo campo de ruido).
fn offset(seed: u64, k: i64) -> (f32, f32) {
    let h = h64(seed, k, 77);
    (((h & 0xffff) as f32) * 0.37, (((h >> 16) & 0xffff) as f32) * 0.37)
}

fn fbm_s(seed: u64, k: i64, x: f32, y: f32) -> f32 {
    let (ox, oy) = offset(seed, k);
    iso::fbm(x + ox, y + oy)
}

impl Plan {
    pub fn new(seed: u64) -> Plan {
        let n = (TROZOS * TROZOS) as usize;
        let (mut bioma, mut base) = (Vec::with_capacity(n), Vec::with_capacity(n));
        let c = TROZOS as f32 / 2.0;
        for j in 0..TROZOS {
            for i in 0..TROZOS {
                let (dx, dy) = (i as f32 + 0.5 - c, j as f32 + 0.5 - c);
                // la semilla tuerce los límites entre regiones
                let wob = fbm_s(seed, 1, i as f32 * 0.25, j as f32 * 0.25) - 0.5;
                let d = (dx * dx + dy * dy).sqrt() + wob * 2.5;
                let ang = dy.atan2(dx) + wob * 1.2; // 0 = oriente (+x), π/2 = sur (+y)
                let var = (fbm_s(seed, 2, i as f32 * 0.4, j as f32 * 0.4) - 0.5) * 12.0;
                let (b, h) = if d < 4.6 {
                    // la cuenca: lago al centro, llano y sierras en el borde
                    let h = if d < 2.4 { 3.0 } else if d < 3.8 { 15.0 + (d - 2.4) * 4.0 } else { 24.0 + (d - 3.8) * 22.0 };
                    (Bioma::Cuenca, h)
                } else {
                    let q = ((ang / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4);
                    match q {
                        0 => (Bioma::Altos, 40.0 + var),
                        1 => (Bioma::Caliente, 17.0 + var * 0.6),
                        2 => (Bioma::Pinar, 34.0 + var),
                        _ => (Bioma::Chichimeca, 27.0 + var * 0.7),
                    }
                };
                bioma.push(b);
                base.push(h);
            }
        }
        Plan { bioma, base }
    }

    fn cell(&self, i: i32, j: i32) -> usize {
        (j.clamp(0, TROZOS - 1) * TROZOS + i.clamp(0, TROZOS - 1)) as usize
    }

    pub fn bioma_de(&self, tx: i32, ty: i32) -> Bioma {
        self.bioma[self.cell(tx.div_euclid(TROZO), ty.div_euclid(TROZO))]
    }

    /// Altura base interpolada (bilineal entre centros de celda).
    fn base_en(&self, tx: i32, ty: i32) -> f32 {
        let fx = (tx as f32 + 0.5) / TROZO as f32 - 0.5;
        let fy = (ty as f32 + 0.5) / TROZO as f32 - 0.5;
        let (i, j) = (fx.floor() as i32, fy.floor() as i32);
        let (u, v) = (fx - i as f32, fy - j as f32);
        let b = |a, c| self.base[self.cell(a, c)];
        let top = b(i, j) * (1.0 - u) + b(i + 1, j) * u;
        let bot = b(i, j + 1) * (1.0 - u) + b(i + 1, j + 1) * u;
        top * (1.0 - v) + bot * v
    }
}

/// Un trozo generado: sus casillas, la altura de cada columna de vóxeles y los objetos (plantas, obras).
pub struct Trozo {
    pub casillas: Vec<Casilla>,
    /// Altura (exclusiva) de cada columna de vóxeles del trozo, `(TROZO·VOX)²`.
    pub col: Vec<u8>,
    /// Objetos por columna: 0 = ninguna; `n` = la columna `n − 1` de `obj_pool` (`ZMAX` materiales).
    pub obj_ref: Vec<u32>,
    pub obj_pool: Vec<u8>,
    /// Casillas del trozo con algo que estorba el paso (troncos, magueyes).
    pub estorbo: Vec<bool>,
}

/// Lienzo que escribe solo lo que cae dentro de un trozo (los objetos de los vecinos asoman por el margen).
struct LienzoTrozo<'a> {
    x0: i32,
    y0: i32,
    refs: &'a mut Vec<u32>,
    pool: &'a mut Vec<u8>,
}

impl piezas::Lienzo for LienzoTrozo<'_> {
    fn set(&mut self, x: i32, y: i32, z: i32, m: u8) {
        let n = TROZO * VOX;
        let (lx, ly) = (x - self.x0, y - self.y0);
        if !(0..n).contains(&lx) || !(0..n).contains(&ly) || !(0..iso::ZMAX).contains(&z) {
            return;
        }
        let i = (ly * n + lx) as usize;
        if self.refs[i] == 0 {
            self.pool.extend(std::iter::repeat_n(mat::AIR, iso::ZMAX as usize));
            self.refs[i] = (self.pool.len() / iso::ZMAX as usize) as u32;
        }
        self.pool[(self.refs[i] as usize - 1) * iso::ZMAX as usize + z as usize] = m;
    }
}

/// El mundo: semilla, plan, cambios del jugador y los trozos generados bajo demanda.
#[derive(Clone)]
pub struct Mundo {
    pub semilla: u64,
    pub plan: Arc<Plan>,
    pub cambios: Arc<HashMap<(i32, i32), Casilla>>,
    /// Banderas de la era que deciden las obras de la cuenca.
    pub banderas: Arc<BTreeSet<String>>,
    pub obras: Arc<cuenca::Obras>,
    /// Anclas, caminos, ríos y aldeas de fuera de la cuenca (064).
    pub red: Arc<red::Red>,
    slots: Vec<OnceLock<Arc<Trozo>>>,
}

impl std::fmt::Debug for Mundo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Mundo {{ semilla: {} }}", self.semilla)
    }
}

impl Mundo {
    pub fn new(semilla: u64) -> Mundo {
        let mut m = Mundo::sin_red(semilla);
        m.red = Arc::new(red::Red::new(&m));
        m
    }

    /// El mundo sin la red de anclas y caminos (para calcularla, y para pruebas que solo miran el terreno).
    pub fn sin_red(semilla: u64) -> Mundo {
        Mundo {
            semilla,
            plan: Arc::new(Plan::new(semilla)),
            cambios: Default::default(),
            banderas: Default::default(),
            obras: Arc::new(cuenca::Obras::new(&BTreeSet::new())),
            red: Default::default(),
            slots: (0..TROZOS * TROZOS).map(|_| OnceLock::new()).collect(),
        }
    }

    /// La casilla donde empieza toda partida: Tenochtitlan (P2).
    pub fn inicio(&self) -> (i32, i32) {
        let c = cuenca::cuenca();
        cuenca::Cuenca::en_mundo(c.lugar("Tenochtitlan").expect("Tenochtitlan en cuenca.ron"))
    }

    /// Un mundo con otras banderas de la era: rehace las obras y regenera los trozos de la cuenca.
    pub fn con_banderas(&self, banderas: BTreeSet<String>) -> Mundo {
        let mut out = self.clone();
        out.obras = Arc::new(cuenca::Obras::new(&banderas));
        out.banderas = Arc::new(banderas);
        let (c0, c1) = ((cuenca::X0 - 3) / TROZO, (cuenca::X0 + cuenca::LADO_C + 3) / TROZO);
        for cy in c0.max(0)..=c1.min(TROZOS - 1) {
            for cx in c0.max(0)..=c1.min(TROZOS - 1) {
                out.slots[(cy * TROZOS + cx) as usize] = OnceLock::new();
            }
        }
        out
    }

    /// La casilla sin cambios del jugador: la cuenca fija en el centro, lo generado alrededor.
    pub fn casilla_pura(&self, tx: i32, ty: i32) -> Casilla {
        if cuenca::Cuenca::dentro(tx, ty) {
            return cuenca::cuenca().casilla(tx, ty, || self.casilla_generada(tx, ty)).expect("dentro de la cuenca");
        }
        self.casilla_generada(tx, ty)
    }

    /// La casilla generada: función pura de la semilla y las coordenadas.
    fn casilla_generada(&self, tx: i32, ty: i32) -> Casilla {
        if !(0..LADO).contains(&tx) || !(0..LADO).contains(&ty) {
            return BORDE;
        }
        let alt = self.alt_pura(tx, ty);
        let bioma = self.plan.bioma_de(tx, ty);
        let suelo = if alt < NIVEL_AGUA - 2 {
            Suelo::Lodo
        } else if alt <= NIVEL_AGUA + 1 {
            Suelo::Arena
        } else {
            let slope = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|(dx, dy)| (self.alt_pura(tx + dx, ty + dy) - alt).abs()).max().unwrap_or(0);
            if slope > 6 || alt > 62 {
                Suelo::Roca
            } else {
                match bioma {
                    Bioma::Cuenca => Suelo::Pasto,
                    Bioma::Chichimeca => Suelo::Seco,
                    Bioma::Pinar => Suelo::Hojarasca,
                    Bioma::Caliente => Suelo::Selva,
                    Bioma::Altos => Suelo::Pasto,
                }
            }
        };
        Casilla { alt: alt.clamp(1, 88) as u8, suelo }
    }

    fn alt_pura(&self, tx: i32, ty: i32) -> i32 {
        let amp = match self.plan.bioma_de(tx, ty) {
            Bioma::Cuenca => 6.0,
            Bioma::Chichimeca => 10.0,
            Bioma::Pinar => 18.0,
            Bioma::Caliente => 10.0,
            Bioma::Altos => 16.0,
        };
        // relieve suave: de una casilla a la vecina casi nunca hay más de un escalón (los riscos son piezas, 062)
        let n = fbm_s(self.semilla, 3, tx as f32 * 0.03, ty as f32 * 0.03) - 0.5;
        let fine = fbm_s(self.semilla, 4, tx as f32 * 0.15, ty as f32 * 0.15) - 0.5;
        (self.plan.base_en(tx, ty) + n * amp * 2.0 + fine * 1.5).round() as i32
    }

    fn con_cambios(&self, tx: i32, ty: i32) -> Casilla {
        self.cambios
            .get(&(tx, ty))
            .or_else(|| self.obras.terreno.get(&(tx, ty)))
            .or_else(|| self.red.terreno.get(&(tx, ty)))
            .copied()
            .unwrap_or_else(|| self.casilla_pura(tx, ty))
    }

    /// El trozo `(cx, cy)`, generado la primera vez que se pide.
    pub fn trozo(&self, cx: i32, cy: i32) -> &Arc<Trozo> {
        let i = (cy * TROZOS + cx) as usize;
        self.slots[i].get_or_init(|| Arc::new(self.generar(cx, cy)))
    }

    fn generar(&self, cx: i32, cy: i32) -> Trozo {
        let (t0x, t0y) = (cx * TROZO, cy * TROZO);
        // casillas del trozo con un margen de 1 (para suavizar los bordes)
        let m = TROZO + 2;
        let mut g = Vec::with_capacity((m * m) as usize);
        for y in -1..=TROZO {
            for x in -1..=TROZO {
                g.push(self.con_cambios(t0x + x, t0y + y));
            }
        }
        let at = |x: i32, y: i32| g[((y + 1) * m + (x + 1)) as usize];
        let casillas = (0..TROZO).flat_map(|y| (0..TROZO).map(move |x| (x, y))).map(|(x, y)| at(x, y)).collect();
        // columnas: interpolación bilineal entre centros de casilla, salvo hacia un risco (se queda el escalón)
        let n = TROZO * VOX;
        let mut col = vec![0u8; (n * n) as usize];
        for vy in 0..n {
            for vx in 0..n {
                let (tx, ty) = (vx / VOX, vy / VOX);
                let own = at(tx, ty).alt as f32;
                let fx = (vx as f32 + 0.5) / VOX as f32 - 0.5;
                let fy = (vy as f32 + 0.5) / VOX as f32 - 0.5;
                let (i, j) = (fx.floor() as i32, fy.floor() as i32);
                let (u, v) = (fx - i as f32, fy - j as f32);
                let h = |a: i32, b: i32| {
                    let o = at(a, b).alt as f32;
                    // bajo el agua no hay riscos: el fondo siempre se suaviza
                    if (o - own).abs() > SUBIDA as f32 && o.max(own) >= NIVEL_AGUA as f32 {
                        own
                    } else {
                        o
                    }
                };
                let top = h(i, j) * (1.0 - u) + h(i + 1, j) * u;
                let bot = h(i, j + 1) * (1.0 - u) + h(i + 1, j + 1) * u;
                col[(vy * n + vx) as usize] = (top * (1.0 - v) + bot * v).round().clamp(1.0, 90.0) as u8;
            }
        }
        // objetos: las plantas de este trozo y las de los vecinos cuya copa asoma (margen de 3 casillas)
        let (mut obj_ref, mut obj_pool) = (vec![0u32; (n * n) as usize], Vec::new());
        {
            let mut lz = LienzoTrozo { x0: t0x * VOX, y0: t0y * VOX, refs: &mut obj_ref, pool: &mut obj_pool };
            for ty in t0y - 3..t0y + TROZO + 3 {
                for tx in t0x - 3..t0x + TROZO + 3 {
                    if let Some((p, ax, ay, z0)) = self.planta_en(tx, ty) {
                        p.dibujar(&mut lz, ax, ay, z0, tx * 7919 + ty * 104729);
                    }
                }
            }
            // las obras de la cuenca que tocan el trozo
            let (vx0, vy0, vx1, vy1) = (t0x * VOX, t0y * VOX, (t0x + TROZO) * VOX, (t0y + TROZO) * VOX);
            for d in self.obras.dibujos.iter().chain(&self.red.dibujos) {
                let (a, b, c, e) = d.caja();
                if a < vx1 && c > vx0 && b < vy1 && e > vy0 {
                    d.dibujar(&mut lz);
                }
            }
        }
        let estorbo = (0..TROZO * TROZO)
            .map(|i| {
                let (tx, ty) = (t0x + i % TROZO, t0y + i / TROZO);
                self.obras.ocupadas.contains(&(tx, ty)) || self.red.ocupadas.contains(&(tx, ty)) || self.planta_en(tx, ty).is_some_and(|(p, ..)| p.bloquea())
            })
            .collect();
        Trozo { casillas, col, obj_ref, obj_pool, estorbo }
    }

    /// La planta de una casilla, si tiene: su tipo y su base en vóxeles. Es pura (semilla y coordenadas); una casilla
    /// con un cambio del jugador no tiene planta. Una planta por bloque de 2×2 casillas como mucho.
    pub fn planta_en(&self, tx: i32, ty: i32) -> Option<(piezas::Planta, i32, i32, i32)> {
        if !(0..LADO).contains(&tx) || !(0..LADO).contains(&ty) || self.cambios.contains_key(&(tx, ty)) {
            return None;
        }
        if self.obras.ocupadas.contains(&(tx, ty)) || self.obras.sin_plantas.contains(&(tx, ty)) || self.red.ocupadas.contains(&(tx, ty)) || self.red.sin_plantas.contains(&(tx, ty)) {
            return None;
        }
        // la cuenca (salvo su borde) es igual en toda partida, también sus plantas
        let semilla = if cuenca::Cuenca::dentro(tx, ty) && cuenca::cuenca().letra(tx, ty) != b'#' { 1325 } else { self.semilla };
        let h = h64(semilla, tx as i64, ty as i64 ^ 0x5151);
        // la casilla elegida de su bloque de 2×2
        let b = h64(semilla, tx.div_euclid(2) as i64, ty.div_euclid(2) as i64);
        if (b % 4) as i32 != tx.rem_euclid(2) + 2 * ty.rem_euclid(2) {
            return None;
        }
        let c = self.casilla_pura(tx, ty);
        if c.agua() || c.suelo == Suelo::Nieve {
            return None;
        }
        let bioma = self.bioma_flora(tx, ty)?;
        let u = ((h >> 8) & 0xffff) as f32 / 65535.0;
        let orilla = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| self.casilla_pura(tx + dx, ty + dy).agua());
        let p = if c.suelo == Suelo::Arena {
            // la orilla: tulares (y ahuejotes en la cuenca)
            if !orilla || !matches!(bioma, Bioma::Cuenca | Bioma::Caliente) || u > 0.5 {
                return None;
            }
            if bioma == Bioma::Cuenca && u < 0.12 {
                piezas::Planta::Ahuejote
            } else {
                piezas::Planta::Tule
            }
        } else {
            let dens = piezas::densidad(bioma) * if c.suelo == Suelo::Roca { 0.25 } else { 1.0 };
            if u > dens {
                return None;
            }
            let f = piezas::flora(bioma);
            let total: u32 = f.iter().map(|(_, w)| w).sum();
            let mut k = ((h >> 32) % total as u64) as u32;
            let mut elegida = f[0].0;
            for (pl, w) in f {
                if k < *w {
                    elegida = *pl;
                    break;
                }
                k -= w;
            }
            elegida
        };
        let jx = ((h >> 24) % 4) as i32 + 2;
        let jy = ((h >> 28) % 4) as i32 + 2;
        Some((p, tx * VOX + jx, ty * VOX + jy, c.alt as i32))
    }

    /// El bioma cuya flora crece en la casilla. En la cuenca sigue al relieve del mapa: pinares en las sierras, alta
    /// montaña en los volcanes y nada en el salitre.
    pub fn bioma_flora(&self, tx: i32, ty: i32) -> Option<Bioma> {
        if !cuenca::Cuenca::dentro(tx, ty) {
            return Some(self.plan.bioma_de(tx, ty));
        }
        match cuenca::cuenca().letra(tx, ty) {
            b'^' => Some(Bioma::Pinar),
            b'A' => Some(Bioma::Altos),
            b':' => None,
            b'#' => Some(self.plan.bioma_de(tx, ty)),
            _ => Some(Bioma::Cuenca),
        }
    }

    /// Los altares del viento del mundo (070): casilla y el nombre del lugar más cercano.
    pub fn altares(&self) -> Vec<((i32, i32), String)> {
        let cu = cuenca::cuenca();
        let mut lugares: Vec<(String, (i32, i32))> = cu.lugares.iter().map(|l| (l.nombre.clone(), cuenca::Cuenca::en_mundo(l))).collect();
        lugares.extend(self.red.anclas.iter().map(|a| (a.nombre.clone(), (a.tx, a.ty))));
        self.obras
            .dibujos
            .iter()
            .chain(&self.red.dibujos)
            .filter_map(|d| match *d {
                cuenca::Dibujo::Altar { tx, ty, .. } => {
                    let n = lugares.iter().min_by_key(|(_, p)| (p.0 - tx).pow(2) + (p.1 - ty).pow(2)).map(|(n, _)| n.clone()).unwrap_or_default();
                    Some(((tx, ty), n))
                }
                _ => None,
            })
            .collect()
    }

    /// Las bocas de las dimensiones (072): la casilla que se pisa para entrar al Mictlán.
    pub fn bocas(&self) -> Vec<(i32, i32)> {
        self.obras.dibujos.iter().chain(&self.red.dibujos).filter_map(|d| if let cuenca::Dibujo::Boca { tx, ty, .. } = *d { Some((tx, ty)) } else { None }).collect()
    }

    /// ¿Hay algo que estorbe el paso en la casilla (un tronco, un maguey)?
    pub fn obstaculo(&self, tx: i32, ty: i32) -> bool {
        if !(0..LADO).contains(&tx) || !(0..LADO).contains(&ty) {
            return false;
        }
        self.trozo(tx / TROZO, ty / TROZO).estorbo[((ty % TROZO) * TROZO + tx % TROZO) as usize]
    }

    pub fn casilla(&self, tx: i32, ty: i32) -> Casilla {
        if !(0..LADO).contains(&tx) || !(0..LADO).contains(&ty) {
            return BORDE;
        }
        let t = self.trozo(tx / TROZO, ty / TROZO);
        t.casillas[((ty % TROZO) * TROZO + tx % TROZO) as usize]
    }

    /// Un mundo nuevo con la casilla cambiada. Comparte los trozos que no tocan esa casilla.
    /// (Lo usan las obras del 063; mientras, solo las pruebas.)
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn con_cambio(&self, tx: i32, ty: i32, c: Casilla) -> Mundo {
        let mut out = self.clone();
        let mut cambios = (*self.cambios).clone();
        cambios.insert((tx, ty), c);
        out.cambios = Arc::new(cambios);
        // el trozo de la casilla y los vecinos cuyo margen la incluye
        for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
            let (x, y) = (tx + dx, ty + dy);
            if (0..LADO).contains(&x) && (0..LADO).contains(&y) {
                out.slots[((y / TROZO) * TROZOS + x / TROZO) as usize] = OnceLock::new();
            }
        }
        out
    }

    /// Altura del suelo (vóxeles) bajo un punto del mundo en vóxeles: la de su columna.
    pub fn suelo_en(&self, x: f32, y: f32) -> f32 {
        let (vx, vy) = (x.floor() as i32, y.floor() as i32);
        let n = LADO * VOX;
        if !(0..n).contains(&vx) || !(0..n).contains(&vy) {
            return BORDE.alt as f32;
        }
        let t = self.trozo(vx / (TROZO * VOX), vy / (TROZO * VOX));
        let tn = TROZO * VOX;
        t.col[((vy % tn) * tn + vx % tn) as usize] as f32
    }

    /// ¿Se puede ir a pie de la casilla `a` a su vecina `b`? (para el A* de los compañeros, que llegan al mundo
    /// abierto con el 067; mientras, solo las pruebas.)
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn paso(&self, a: (i32, i32), b: (i32, i32)) -> bool {
        let (ca, cb) = (self.casilla(a.0, a.1), self.casilla(b.0, b.1));
        !cb.agua() && (cb.alt as i32) <= ca.alt as i32 + SUBIDA && !self.obstaculo(b.0, b.1)
    }
}

impl Mundo {
    /// Vista cenital del mundo, un píxel por casilla (revisión del mapa; base del minimapa del 066).
    pub fn vista_cenital(&self) -> Vec<[u8; 3]> {
        (0..LADO * LADO).map(|i| self.color_cenital(i % LADO, i / LADO)).collect()
    }

    /// Color de una casilla vista desde arriba (mapas y minimapa).
    pub fn color_cenital(&self, tx: i32, ty: i32) -> [u8; 3] {
        let c = self.casilla(tx, ty);
        if self.obras.ocupadas.contains(&(tx, ty)) || self.red.ocupadas.contains(&(tx, ty)) {
            return [190, 60, 40];
        }
        if c.agua() {
            let k = (c.alt as f32 / NIVEL_AGUA as f32).min(1.0);
            return [(30.0 + 60.0 * k) as u8, (90.0 + 80.0 * k) as u8, (140.0 + 50.0 * k) as u8];
        }
        let b: [f32; 3] = match c.suelo {
            Suelo::Pasto => [100.0, 160.0, 60.0],
            Suelo::Seco => [190.0, 170.0, 110.0],
            Suelo::Hojarasca => [70.0, 110.0, 50.0],
            Suelo::Selva => [40.0, 130.0, 50.0],
            Suelo::Roca => [140.0, 135.0, 125.0],
            Suelo::Arena => [220.0, 200.0, 150.0],
            Suelo::Lodo => [120.0, 100.0, 80.0],
            Suelo::Nieve => [245.0, 248.0, 255.0],
            Suelo::Chinampa => [90.0, 70.0, 40.0],
            Suelo::Calzada | Suelo::Camino => [210.0, 190.0, 160.0],
            Suelo::Puente => [120.0, 80.0, 40.0],
            Suelo::Rio => [70.0, 140.0, 190.0],
        };
        let k = 0.7 + (c.alt as f32 / 90.0) * 0.6;
        [(b[0] * k).min(255.0) as u8, (b[1] * k).min(255.0) as u8, (b[2] * k).min(255.0) as u8]
    }
}

/// El mundo visto por quien camina desde una altura: lo más alto que un escalón y el agua son sólidos.
pub struct Pisada<'a> {
    pub mundo: &'a Mundo,
    pub desde: i32,
}

impl Grid for Pisada<'_> {
    fn solid(&self, tx: i32, ty: i32) -> bool {
        let c = self.mundo.casilla(tx, ty);
        c.agua() || c.alt as i32 > self.desde + SUBIDA || self.mundo.obstaculo(tx, ty)
    }
    fn pit(&self, _: i32, _: i32) -> bool {
        false
    }
}

fn material(s: Suelo) -> u8 {
    match s {
        Suelo::Pasto => mat::GRASS,
        Suelo::Seco => mat::DRY,
        Suelo::Hojarasca => mat::NEEDLES,
        Suelo::Selva => mat::JUNGLE,
        Suelo::Roca => mat::ROCK,
        Suelo::Arena => mat::SAND,
        Suelo::Lodo => mat::MUD,
        Suelo::Nieve => mat::SNOW,
        Suelo::Chinampa => mat::SOIL,
        Suelo::Calzada => mat::PATH,
        Suelo::Camino => mat::PATH,
        Suelo::Puente => mat::WOOD,
        Suelo::Rio => mat::SAND,
    }
}

impl Voxels for Mundo {
    fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        let n = LADO * VOX;
        if x < 0 || y < 0 || z < 0 || x >= n || y >= n || z >= iso::ZMAX {
            return mat::AIR;
        }
        let tn = TROZO * VOX;
        let t = self.trozo(x / tn, y / tn);
        let ci = ((y % tn) * tn + x % tn) as usize;
        let r = t.obj_ref[ci];
        if r != 0 {
            let m = t.obj_pool[(r as usize - 1) * iso::ZMAX as usize + z as usize];
            if m != mat::AIR {
                return m;
            }
        }
        let h = t.col[ci] as i32;
        let c = t.casillas[(((y % tn) / VOX) * TROZO + (x % tn) / VOX) as usize];
        if c.suelo == Suelo::Rio && z >= h && z < h + 2 {
            return mat::WATER;
        }
        if z < h {
            return if z == h - 1 {
                material(c.suelo)
            } else if c.suelo == Suelo::Calzada {
                mat::STONE
            } else if z >= h - 4 && !matches!(c.suelo, Suelo::Roca | Suelo::Nieve) {
                mat::DIRT
            } else {
                mat::ROCK
            };
        }
        if z < NIVEL_AGUA {
            mat::WATER
        } else {
            mat::AIR
        }
    }

    fn to_land(&self, x: i32, y: i32) -> i32 {
        let (tx, ty) = (x.div_euclid(VOX), y.div_euclid(VOX));
        if !self.casilla(tx, ty).agua() {
            return 0;
        }
        let mut best = 99;
        for dy in -2..=2 {
            for dx in -2..=2 {
                let (cx, cy) = (tx + dx, ty + dy);
                if self.casilla(cx, cy).agua() {
                    continue;
                }
                // distancia Chebyshev del vóxel al rectángulo de esa casilla
                let ex = (cx * VOX - x).max(x - (cx * VOX + VOX - 1)).max(0);
                let ey = (cy * VOX - y).max(y - (cy * VOX + VOX - 1)).max(0);
                best = best.min(ex.max(ey));
            }
        }
        best
    }

    fn top(&self, x: i32, y: i32) -> i32 {
        let n = LADO * VOX;
        let base = (self.suelo_en(x as f32, y as f32) as i32).max(NIVEL_AGUA);
        if !(0..n).contains(&x) || !(0..n).contains(&y) {
            return base;
        }
        let tn = TROZO * VOX;
        let t = self.trozo(x / tn, y / tn);
        let r = t.obj_ref[((y % tn) * tn + x % tn) as usize];
        if r == 0 {
            return base;
        }
        let col = &t.obj_pool[(r as usize - 1) * iso::ZMAX as usize..r as usize * iso::ZMAX as usize];
        base.max(col.iter().rposition(|&m| m != mat::AIR).map_or(0, |z| z as i32 + 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpg::motion::{move_and_slide, TS};
    use crate::rpg::path::astar_steps;
    use macroquad::prelude::vec2;

    fn digest(t: &Trozo) -> u64 {
        let mut h: u64 = 1469598103934665603;
        for c in &t.casillas {
            for b in [c.alt, c.suelo as u8] {
                h = (h ^ b as u64).wrapping_mul(1099511628211);
            }
        }
        for b in &t.col {
            h = (h ^ *b as u64).wrapping_mul(1099511628211);
        }
        h
    }

    #[test]
    fn a_chunk_is_the_same_whatever_order_the_chunks_are_visited_in() {
        let a = Mundo::new(21);
        let (a1, a2) = (digest(a.trozo(3, 4)), digest(a.trozo(5, 6)));
        let b = Mundo::new(21);
        let (b2, b1) = (digest(b.trozo(5, 6)), digest(b.trozo(3, 4)));
        assert_eq!((a1, a2), (b1, b2));
    }

    #[test]
    fn two_seeds_give_different_regions() {
        let (a, b) = (Mundo::new(1), Mundo::new(2));
        // un trozo lejos del centro (fuera de la cuenca)
        assert_ne!(digest(a.trozo(3, 3)), digest(b.trozo(3, 3)));
        assert_ne!(a.plan.bioma, b.plan.bioma, "los límites de las regiones cambian con la semilla");
    }

    #[test]
    fn the_plan_puts_each_region_in_its_direction() {
        let m = Mundo::new(5);
        let c = LADO / 2;
        assert_eq!(m.plan.bioma_de(c, c), Bioma::Cuenca);
        assert_eq!(m.plan.bioma_de(c, 40), Bioma::Chichimeca, "norte");
        assert_eq!(m.plan.bioma_de(c, LADO - 40), Bioma::Caliente, "sur");
        assert_eq!(m.plan.bioma_de(40, c), Bioma::Pinar, "poniente");
        assert_eq!(m.plan.bioma_de(LADO - 40, c), Bioma::Altos, "oriente");
        assert!(m.casilla(c, c).agua(), "el lago de la cuenca");
    }

    #[test]
    fn chunk_borders_join_without_a_seam() {
        let m = Mundo::new(9);
        // la casilla vista desde su trozo es la pura, en ambos lados del borde
        for ty in 100..140 {
            for tx in [TROZO * 5 - 1, TROZO * 5] {
                assert_eq!(m.casilla(tx, ty), m.casilla_pura(tx, ty));
            }
        }
        // y las columnas no dan saltos en el borde donde las casillas no los dan
        let x = (TROZO * 5 * VOX) as f32;
        for vy in (100 * VOX)..(140 * VOX) {
            let (l, r) = (m.suelo_en(x - 1.0, vy as f32), m.suelo_en(x, vy as f32));
            let (cl, cr) = (m.casilla(TROZO * 5 - 1, vy / VOX), m.casilla(TROZO * 5, vy / VOX));
            if (cl.alt as i32 - cr.alt as i32).abs() <= SUBIDA {
                assert!((l - r).abs() <= SUBIDA as f32, "salto de {l} a {r} en el borde");
            }
        }
    }

    /// Un mundo con una franja llana que cruza el borde entre dos trozos y un risco al final.
    fn franja() -> Mundo {
        let mut m = Mundo::new(3);
        for tx in 24..44 {
            for ty in 8..12 {
                m = m.con_cambio(tx, ty, Casilla { alt: 20, suelo: Suelo::Pasto });
            }
        }
        for ty in 8..12 {
            m = m.con_cambio(44, ty, Casilla { alt: 40, suelo: Suelo::Roca });
        }
        // bordes de la franja: agua, para que no haya atajos
        for tx in 24..45 {
            m = m.con_cambio(tx, 7, Casilla { alt: 5, suelo: Suelo::Lodo });
            m = m.con_cambio(tx, 12, Casilla { alt: 5, suelo: Suelo::Lodo });
        }
        m
    }

    #[test]
    fn walking_crosses_the_chunk_border_but_not_a_cliff() {
        let m = franja();
        let size = vec2(10.0, 8.0);
        let mut pos = vec2(28.0 * TS, 9.5 * TS);
        for _ in 0..400 {
            let c = pos + size / 2.0;
            let desde = m.casilla((c.x / TS) as i32, (c.y / TS) as i32).alt as i32;
            pos = move_and_slide(&Pisada { mundo: &m, desde }, pos, size, vec2(1.0, 0.0)).0;
        }
        let tx = ((pos.x + size.x - 0.01) / TS) as i32; // casilla del borde derecho de la caja
        assert!(tx >= 40, "cruzó el borde del trozo (casilla 32): llegó a {tx}");
        assert!(tx < 44, "el risco de 20 vóxeles lo detiene: llegó a {tx}");
    }

    #[test]
    fn the_path_finder_crosses_chunks_and_respects_height() {
        let m = franja();
        let p = astar_steps(&|a, b| m.paso(a, b), (26, 9), (42, 10), 4000).expect("hay ruta por la franja");
        assert_eq!(*p.last().unwrap(), (42, 10));
        assert!(p.iter().any(|t| t.0 == 32), "pasa por el trozo vecino");
        assert!(astar_steps(&|a, b| m.paso(a, b), (26, 9), (44, 9), 4000).is_none(), "no sube el risco");
    }

    #[test]
    fn the_world_only_grows_native_flora_in_each_biome() {
        use piezas::Planta::*;
        let nativa = |b: Bioma| -> &'static [piezas::Planta] {
            match b {
                Bioma::Cuenca => &[Ahuehuete, Encino, Ahuejote, Maguey, Nopal, Tule, Flores],
                Bioma::Chichimeca => &[Nopal, Maguey, Mezquite, Flores],
                Bioma::Pinar => &[Pino, Encino, Flores],
                Bioma::Caliente => &[Amate, Pochote, Tule, Flores],
                Bioma::Altos => &[Pino, Encino, Maguey, Nopal, Flores],
            }
        };
        let mut vistos = std::collections::HashSet::new();
        for seed in [1, 2, 3] {
            let m = Mundo::new(seed);
            for ty in (0..LADO).step_by(5) {
                for tx in (0..LADO).step_by(5) {
                    if let Some((p, ..)) = m.planta_en(tx, ty) {
                        let b = m.bioma_flora(tx, ty).expect("si hay planta hay bioma");
                        assert!(nativa(b).contains(&p), "{p:?} en {b:?} ({tx}, {ty})");
                        vistos.insert(b);
                    }
                }
            }
        }
        assert_eq!(vistos.len(), 5, "hay plantas en los cinco biomas");
    }

    #[test]
    fn a_tree_trunk_blocks_its_tile() {
        let m = Mundo::new(8);
        let (tx, ty) = (0..LADO)
            .flat_map(|y| (0..LADO).map(move |x| (x, y)))
            .find(|&(x, y)| m.planta_en(x, y).is_some_and(|(p, ..)| p == piezas::Planta::Pino))
            .expect("algún pino");
        let alt = m.casilla(tx, ty).alt as i32;
        assert!(Pisada { mundo: &m, desde: alt }.solid(tx, ty));
        assert!(!m.paso((tx - 1, ty), (tx, ty)));
        // y el tronco se dibuja sobre el suelo de su casilla
        let (_, ax, ay, z0) = m.planta_en(tx, ty).unwrap();
        assert_eq!(m.get(ax, ay, z0 + 2), mat::TRUNK);
    }

    #[test]
    fn the_basin_is_identical_with_any_seed() {
        use cuenca::{LADO_C, X0, Y0};
        let mundos = [Mundo::new(1), Mundo::new(2), Mundo::new(777)];
        // todo menos el borde que se funde con lo generado y por donde salen los caminos (16 casillas)
        for ty in (Y0 + 16..Y0 + LADO_C - 16).step_by(3) {
            for tx in (X0 + 16..X0 + LADO_C - 16).step_by(3) {
                let a = mundos[0].casilla(tx, ty);
                for m in &mundos[1..] {
                    assert_eq!(a, m.casilla(tx, ty), "({tx}, {ty})");
                }
                assert_eq!(mundos[0].planta_en(tx, ty).map(|p| p.0), mundos[2].planta_en(tx, ty).map(|p| p.0), "planta en ({tx}, {ty})");
            }
        }
        // y fuera de la cuenca las semillas sí cambian el mundo
        assert_ne!(mundos[0].casilla(100, 100), mundos[1].casilla(100, 100));
    }

    #[test]
    fn every_game_starts_on_tenochtitlan_island() {
        for seed in [1, 21, 99] {
            let m = Mundo::new(seed);
            let (tx, ty) = m.inicio();
            assert_eq!(cuenca::cuenca().letra(tx, ty), b'o', "en la isla");
            // junto al templo de 1325 hay tierra pisable
            assert!(!m.casilla(tx + 1, ty + 5).agua());
            assert!(!Pisada { mundo: &m, desde: m.casilla(tx + 1, ty + 5).alt as i32 }.solid(tx + 1, ty + 5));
        }
    }

    #[test]
    fn a_work_tied_to_an_era_flag_changes_the_city_when_the_flag_is_set() {
        let c = cuenca::cuenca();
        let (tx, ty) = cuenca::Cuenca::en_mundo(c.lugar("Tenochtitlan").unwrap());
        let (ix, iy) = cuenca::Cuenca::en_mundo(c.lugar("Iztapalapa").unwrap());
        // a media calzada, en el agua
        let (mx, my) = ((tx + ix) / 2, (ty + iy) / 2);
        let m = Mundo::new(5);
        assert!(m.casilla(mx, my).agua(), "en 1325 no hay calzada");
        let m2 = m.con_banderas(["calzada_iztapalapa".to_string()].into_iter().collect());
        let cal = m2.casilla(mx, my);
        assert!(!cal.agua() && cal.suelo == Suelo::Calzada, "la calzada cruza el lago: {cal:?}");
        // el templo de tule se vuelve de piedra
        let (cx, cy) = (tx * VOX + VOX / 2, ty * VOX + VOX / 2);
        let z0 = m.casilla(tx, ty).alt as i32;
        assert_eq!(m.get(cx - 9, cy - 9, z0 + 2), mat::ADOBE, "plataforma de tierra en 1325");
        let m3 = m.con_banderas(["templo_de_piedra".to_string()].into_iter().collect());
        assert_eq!(m3.get(cx - 20, cy - 20, z0 + 2), mat::STONE, "templo de piedra con la bandera");
        assert_ne!(m.get(cx - 20, cy - 20, z0 + 2), mat::STONE);
    }

    #[test]
    fn a_change_only_regenerates_the_chunks_it_touches() {
        let m = Mundo::new(4);
        let lejos = m.trozo(20, 20).clone();
        let cerca = m.trozo(2, 2).clone();
        let m2 = m.con_cambio(70, 70, Casilla { alt: 30, suelo: Suelo::Roca });
        assert!(Arc::ptr_eq(&lejos, m2.trozo(20, 20)), "el trozo lejano se comparte");
        assert!(!Arc::ptr_eq(&cerca, m2.trozo(2, 2)), "el trozo cambiado se regenera");
        assert_eq!(m2.casilla(70, 70).alt, 30);
        assert_ne!(m.casilla(70, 70), m2.casilla(70, 70), "el mundo original no cambia");
    }
}

#[cfg(test)]
mod medicion {
    #[test]
    #[ignore]
    fn tiempo_de_generar_un_trozo() {
        let m = super::Mundo::new(21);
        for (cx, cy) in [(3, 16), (4, 16), (16, 3), (16, 28), (28, 16)] {
            let t = std::time::Instant::now();
            m.trozo(cx, cy);
            println!("trozo ({cx}, {cy}): {:.1} ms", t.elapsed().as_secs_f32() * 1000.0);
        }
    }
}
