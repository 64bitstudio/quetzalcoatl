//! La cuenca de México fija (ticket 063, `docs/definiciones/mundo-abierto-mexica.md` D2 y P2).
//!
//! `assets/mundo/cuenca.txt` es el relieve, dibujado a mano: 64×64 caracteres de 4×4 casillas cada uno. La cuenca
//! se estampa en el centro del mundo (casillas `X0..X0+LADO_C`) igual con cualquier semilla; solo su borde (`#`) se
//! funde con el terreno generado. `assets/mundo/cuenca.ron` tiene los lugares (con el rumbo y la distancia de la
//! investigación) y las **obras**, que dependen de las banderas de la era.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::OnceLock;

use serde::Deserialize;

use super::piezas::{self, Lienzo};
use super::{Casilla, Suelo, NIVEL_AGUA, VOX};
use crate::iso::mat;

/// Primera casilla de la cuenca en el mundo (x e y).
pub const X0: i32 = 384;
pub const Y0: i32 = 384;
/// Casillas de lado de la cuenca.
pub const LADO_C: i32 = 256;
/// Casillas de lado de un carácter del mapa.
const CELDA: i32 = 4;
const MAPA: i32 = LADO_C / CELDA;
/// Casillas por kilómetro (escala de la cuenca; la usa la prueba de rumbos y distancias).
#[cfg_attr(not(test), allow(dead_code))]
pub const KM: f32 = 2.6;

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum TipoLugar {
    Isla,
    Ciudad,
    Santuario,
    Paso,
    Cerro { alto: i32, radio: i32 },
    Volcan { alto: i32, radio: i32 },
    /// Ruinas antiguas (ancla, 064).
    Ruinas,
    /// Salida de la cuenca de un camino pochteca (064).
    Puerta,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Lugar {
    pub nombre: String,
    pub x: i32,
    pub y: i32,
    pub tipo: TipoLugar,
    /// Rumbo y distancia desde Tenochtitlan según la investigación (los valida una prueba).
    #[serde(default)]
    #[cfg_attr(not(test), allow(dead_code))]
    pub rumbo: Option<String>,
    #[cfg_attr(not(test), allow(dead_code))]
    #[serde(default)]
    pub km: Option<f32>,
}

#[derive(Deserialize, Clone, Debug)]
pub enum PiezaObra {
    /// Templo de tierra y tule sobre una plataforma baja (la Tenochtitlan de 1325).
    TemploTule,
    /// El templo doble de piedra.
    Templo,
    /// El templo doble en una etapa temprana, más chico (Tenochtitlan en 1376, 074).
    TemploEtapa,
    /// Casas alrededor del lugar; `paja` es el porcentaje de jacales.
    Casas { n: u32, radio: i32, paja: u32 },
    /// Chinampas en el agua somera cercana.
    Chinampas { n: u32, radio: i32 },
    /// Calzada sobre el agua hasta otro lugar.
    Calzada { hasta: String },
    /// Teotihuacan en ruinas sobre su explanada, con la Calzada de los Muertos (064).
    Teotihuacan,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Obra {
    pub lugar: String,
    pub pieza: PiezaObra,
    #[serde(default)]
    pub si: Vec<String>,
    #[serde(default)]
    pub no: Vec<String>,
}

#[derive(Deserialize)]
struct Archivo {
    lugares: Vec<Lugar>,
    obras: Vec<Obra>,
    #[serde(default)]
    caminos: Vec<(String, String)>,
}

pub struct Cuenca {
    /// Clase de terreno de cada carácter (fila por fila).
    pub mapa: Vec<u8>,
    pub lugares: Vec<Lugar>,
    pub obras: Vec<Obra>,
    /// Caminos pochtecas dentro de la cuenca: pares de lugares (064).
    pub caminos: Vec<(String, String)>,
}

pub fn cuenca() -> &'static Cuenca {
    static C: OnceLock<Cuenca> = OnceLock::new();
    C.get_or_init(|| {
        let a: Archivo = ron::from_str(include_str!("../../assets/mundo/cuenca.ron")).expect("assets/mundo/cuenca.ron");
        let mapa = include_str!("../../assets/mundo/cuenca.txt").lines().flat_map(|l| l.bytes()).collect();
        Cuenca { mapa, lugares: a.lugares, obras: a.obras, caminos: a.caminos }
    })
}

/// Altura base y suelo de cada clase de terreno; `None` para el borde que se funde con lo generado.
pub fn clase(c: u8) -> Option<(f32, Suelo)> {
    Some(match c {
        b'~' => (3.0, Suelo::Lodo),   // Texcoco, salobre y hondo
        b'-' => (8.0, Suelo::Lodo),   // agua dulce somera (laguna de México, Xochimilco, Chalco)
        b'=' => (9.0, Suelo::Lodo),   // lagos someros del norte (Zumpango, Xaltocan)
        b'o' => (14.0, Suelo::Pasto), // islas
        b'.' => (15.0, Suelo::Pasto), // llano
        b':' => (14.0, Suelo::Seco),  // salitre
        b'n' => (21.0, Suelo::Pasto), // lomeríos y cerros
        b'^' => (34.0, Suelo::Hojarasca), // sierras de pino y encino
        b'A' => (54.0, Suelo::Roca),  // alta montaña
        _ => return None,
    })
}

impl Cuenca {
    pub fn dentro(tx: i32, ty: i32) -> bool {
        (X0..X0 + LADO_C).contains(&tx) && (Y0..Y0 + LADO_C).contains(&ty)
    }

    /// Clase del carácter bajo una casilla de la cuenca.
    pub fn letra(&self, tx: i32, ty: i32) -> u8 {
        let (i, j) = (((tx - X0) / CELDA).clamp(0, MAPA - 1), ((ty - Y0) / CELDA).clamp(0, MAPA - 1));
        self.mapa[(j * MAPA + i) as usize]
    }

    pub fn lugar(&self, nombre: &str) -> Option<&Lugar> {
        self.lugares.iter().find(|l| l.nombre == nombre)
    }

    /// Casilla del mundo de un lugar.
    pub fn en_mundo(l: &Lugar) -> (i32, i32) {
        (X0 + l.x, Y0 + l.y)
    }

    /// La casilla de la cuenca: relieve del mapa (interpolado), cerros y volcanes. `generada` da la casilla del mundo
    /// generado para el borde. `None` fuera de la cuenca.
    pub fn casilla(&self, tx: i32, ty: i32, generada: impl Fn() -> Casilla) -> Option<Casilla> {
        if !Self::dentro(tx, ty) {
            return None;
        }
        let (lx, ly) = (tx - X0, ty - Y0);
        let fx = (lx as f32 + 0.5) / CELDA as f32 - 0.5;
        let fy = (ly as f32 + 0.5) / CELDA as f32 - 0.5;
        let (i, j) = (fx.floor() as i32, fy.floor() as i32);
        let (u, v) = (fx - i as f32, fy - j as f32);
        let (mut alt, mut peso, mut borde) = (0.0f32, 0.0f32, 0.0f32);
        for (di, dj, w) in [(0, 0, (1.0 - u) * (1.0 - v)), (1, 0, u * (1.0 - v)), (0, 1, (1.0 - u) * v), (1, 1, u * v)] {
            let c = self.mapa[((j + dj).clamp(0, MAPA - 1) * MAPA + (i + di).clamp(0, MAPA - 1)) as usize];
            match clase(c) {
                Some((a, _)) => {
                    alt += a * w;
                    peso += w;
                }
                None => borde += w,
            }
        }
        let propia = self.letra(tx, ty);
        let suelo_mapa = clase(propia).map(|(_, s)| s);
        // ruido de semilla fija: orillas y relieve naturales, iguales en toda partida
        let n = crate::iso::fbm(tx as f32 * 0.11 + 1325.0, ty as f32 * 0.11 + 1325.0) - 0.5;
        let mut a = if peso > 0.0 { alt / peso + n * 3.0 } else { 0.0 };
        // cerros y volcanes
        for l in &self.lugares {
            if let TipoLugar::Cerro { alto, radio } | TipoLugar::Volcan { alto, radio } = l.tipo {
                let d = (((lx - l.x).pow(2) + (ly - l.y).pow(2)) as f32).sqrt();
                if d < radio as f32 {
                    let t = d / radio as f32;
                    a = a.max(alto as f32 - (alto as f32 - 20.0) * t.powf(0.8));
                }
            }
        }
        if borde > 0.0 {
            let g = generada();
            a = if peso > 0.0 { a * (1.0 - borde) + g.alt as f32 * borde } else { g.alt as f32 };
            if borde > 0.5 || suelo_mapa.is_none() {
                return Some(Casilla { alt: a.round().clamp(1.0, 88.0) as u8, suelo: g.suelo });
            }
        }
        let alt = a.round().clamp(1.0, 90.0) as i32;
        let suelo = if alt < NIVEL_AGUA - 2 {
            Suelo::Lodo
        } else if alt <= NIVEL_AGUA + 1 {
            Suelo::Arena
        } else if alt >= 72 {
            Suelo::Nieve
        } else {
            suelo_mapa.unwrap_or(Suelo::Pasto)
        };
        Some(Casilla { alt: alt as u8, suelo })
    }
}

/// El relieve de la cuenca sin obras (el borde no se usa: los caminos internos no lo pisan).
fn base(tx: i32, ty: i32) -> Casilla {
    cuenca().casilla(tx, ty, || Casilla { alt: 30, suelo: Suelo::Roca }).unwrap_or(Casilla { alt: 30, suelo: Suelo::Roca })
}

/// Ruta de costo mínimo entre dos casillas por tierra (A* de 8 vecinos sobre una rejilla), dentro de
/// `[x0, x1) × [y0, y1)`. `costo(tx, ty)` es el costo de pisar la casilla (`None`: no se puede). Devuelve la ruta
/// 4-conexa (se agregan las esquinas de los pasos en diagonal).
pub fn ruta(desde: (i32, i32), hasta: (i32, i32), x0: i32, y0: i32, x1: i32, y1: i32, costo: &dyn Fn(i32, i32) -> Option<i32>) -> Option<Vec<(i32, i32)>> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let (w, h) = (x1 - x0, y1 - y0);
    let idx = |x: i32, y: i32| ((y - y0) * w + (x - x0)) as usize;
    let mut g = vec![i32::MAX; (w * h) as usize];
    let mut prev = vec![u32::MAX; (w * h) as usize];
    let heur = |x: i32, y: i32| {
        let (dx, dy) = ((x - hasta.0).abs(), (y - hasta.1).abs());
        10 * dx.max(dy) + 4 * dx.min(dy)
    };
    let mut open = BinaryHeap::new();
    g[idx(desde.0, desde.1)] = 0;
    open.push(Reverse((heur(desde.0, desde.1), desde.0, desde.1)));
    while let Some(Reverse((_, x, y))) = open.pop() {
        if (x, y) == hasta {
            let mut out = vec![(x, y)];
            let mut k = idx(x, y);
            while prev[k] != u32::MAX {
                k = prev[k] as usize;
                out.push((x0 + (k as i32 % w), y0 + (k as i32 / w)));
            }
            out.reverse();
            // 4-conexa: cada paso en diagonal pasa por una esquina
            let mut cuatro = vec![out[0]];
            for p in out.windows(2) {
                let (a, b) = (p[0], p[1]);
                if a.0 != b.0 && a.1 != b.1 {
                    cuatro.push((b.0, a.1));
                }
                cuatro.push(b);
            }
            return Some(super::red::sin_lazos(cuatro));
        }
        let gc = g[idx(x, y)];
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < x0 || ny < y0 || nx >= x1 || ny >= y1 {
                continue;
            }
            let Some(c) = costo(nx, ny) else { continue };
            // la diagonal pide sus dos lados pisables (la ruta será 4-conexa)
            if dx != 0 && dy != 0 && (costo(x + dx, y).is_none() || costo(x, y + dy).is_none()) {
                continue;
            }
            let ng = gc + c * if dx != 0 && dy != 0 { 14 } else { 10 } / 10;
            let k = idx(nx, ny);
            if ng < g[k] {
                g[k] = ng;
                prev[k] = idx(x, y) as u32;
                open.push(Reverse((ng + heur(nx, ny), nx, ny)));
            }
        }
    }
    None
}

/// Talla una ruta en el terreno: la altura se suaviza para que entre casillas seguidas no haya más de un escalón
/// pisable, y el agua se cruza en alto (`sobre_agua` decide el suelo: calzada o puente).
pub fn tallar(ruta: &[(i32, i32)], alt: &dyn Fn(i32, i32) -> Casilla, sobre_agua: &dyn Fn(Casilla) -> Suelo, terreno: &mut HashMap<(i32, i32), Casilla>) {
    // las casillas que ya son camino (de otra ruta) conservan su altura: el suavizado se ajusta a ellas
    let fija = |x: i32, y: i32| terreno.get(&(x, y)).filter(|c| matches!(c.suelo, Suelo::Camino | Suelo::Puente | Suelo::Calzada)).map(|c| c.alt as i32);
    let duras: Vec<Option<i32>> = ruta.iter().map(|&(x, y)| fija(x, y)).collect();
    let mut a: Vec<i32> = ruta
        .iter()
        .zip(&duras)
        .map(|(&(x, y), d)| {
            d.unwrap_or_else(|| {
                let c = alt(x, y);
                if c.agua() {
                    NIVEL_AGUA + 1
                } else {
                    c.alt as i32
                }
            })
        })
        .collect();
    let s = super::SUBIDA - 1;
    for i in 1..a.len() {
        if duras[i].is_none() {
            a[i] = a[i].clamp(a[i - 1] - s, a[i - 1] + s);
        }
    }
    for i in (0..a.len().saturating_sub(1)).rev() {
        if duras[i].is_none() {
            a[i] = a[i].clamp(a[i + 1] - s, a[i + 1] + s);
        }
    }
    for (k, &(x, y)) in ruta.iter().enumerate() {
        if duras[k].is_some() {
            continue;
        }
        let alt_k = a[k].max(NIVEL_AGUA + 1);
        let c = alt(x, y);
        let suelo = if c.agua() { sobre_agua(c) } else { Suelo::Camino };
        terreno.insert((x, y), Casilla { alt: alt_k as u8, suelo });
    }
}

/// Los caminos pochtecas dentro de la cuenca, ya trazados (fijos: no dependen de la semilla).
pub fn caminos_cuenca() -> &'static Vec<Vec<(i32, i32)>> {
    static C: OnceLock<Vec<Vec<(i32, i32)>>> = OnceLock::new();
    C.get_or_init(|| {
        let c = cuenca();
        let costo = |x: i32, y: i32| -> Option<i32> {
            let b = base(x, y);
            if b.agua() {
                return None;
            }
            let pend = [(1, 0), (0, 1), (-1, 0), (0, -1)].iter().map(|(dx, dy)| (base(x + dx, y + dy).alt as i32 - b.alt as i32).abs()).max().unwrap_or(0);
            let extra = match c.letra(x, y) {
                b'^' => 25,
                b'A' => 120,
                _ => 0,
            };
            Some(10 + pend * 6 + extra)
        };
        c.caminos
            .iter()
            .filter_map(|(a, b)| {
                let (la, lb) = (c.lugar(a)?, c.lugar(b)?);
                ruta(Cuenca::en_mundo(la), Cuenca::en_mundo(lb), X0 + 8, Y0 + 8, X0 + LADO_C - 8, Y0 + LADO_C - 8, &costo)
            })
            .collect()
    })
}

/// Una obra lista para dibujar, en vóxeles del mundo.
#[derive(Clone, Debug)]
pub enum Dibujo {
    Casa { x0: i32, y0: i32, z0: i32, w: i32, d: i32, h: i32, muro: u8, paja: bool },
    Templo { cx: i32, cy: i32, z0: i32 },
    TemploEtapa { cx: i32, cy: i32, z0: i32 },
    TemploTule { cx: i32, cy: i32, z0: i32 },
    Cultivo { x0: i32, y0: i32, z0: i32, w: i32, d: i32, cultivo: i32 },
    Teotihuacan { cx: i32, cy: i32, z0: i32 },
    Tula { cx: i32, cy: i32, z0: i32 },
    Xochicalco { cx: i32, cy: i32, z0: i32 },
    Cholula { cx: i32, cy: i32, z0: i32 },
    /// Altar del viento en la casilla `(tx, ty)` (070).
    Altar { tx: i32, ty: i32, z0: i32 },
    /// Boca de una dimensión en la casilla `(tx, ty)`, que se pisa para entrar (072).
    Boca { tx: i32, ty: i32, z0: i32 },
}

impl Dibujo {
    /// Rectángulo de vóxeles que puede tocar (con margen para copas y escalinatas).
    pub fn caja(&self) -> (i32, i32, i32, i32) {
        match *self {
            Dibujo::Casa { x0, y0, w, d, .. } => (x0 - 2, y0 - 2, x0 + w + 2, y0 + d + 2),
            Dibujo::Templo { cx, cy, .. } => (cx - 32, cy - 32, cx + 32, cy + 62),
            Dibujo::TemploEtapa { cx, cy, .. } => (cx - 26, cy - 26, cx + 26, cy + 50),
            Dibujo::TemploTule { cx, cy, .. } => (cx - 14, cy - 14, cx + 14, cy + 22),
            Dibujo::Cultivo { x0, y0, w, d, .. } => (x0 - 3, y0 - 3, x0 + w + 3, y0 + d + 3),
            Dibujo::Teotihuacan { cx, cy, .. } => (cx - 45, cy - 190, cx + 45, cy + 160),
            Dibujo::Tula { cx, cy, .. } => (cx - 32, cy - 32, cx + 32, cy + 50),
            Dibujo::Xochicalco { cx, cy, .. } => (cx - 46, cy - 46, cx + 46, cy + 46),
            Dibujo::Cholula { cx, cy, .. } => (cx + 40, cy - 10, cx + 100, cy + 60),
            Dibujo::Altar { tx, ty, .. } => (tx * VOX - 4, ty * VOX - 4, tx * VOX + 12, ty * VOX + 12),
            Dibujo::Boca { tx, ty, .. } => (tx * VOX - 10, ty * VOX - 10, tx * VOX + 18, ty * VOX + 14),
        }
    }

    pub fn dibujar(&self, lz: &mut dyn Lienzo) {
        match *self {
            Dibujo::Casa { x0, y0, z0, w, d, h, muro, paja } => piezas::casa(lz, x0, y0, z0, w, d, h, muro, paja),
            Dibujo::Templo { cx, cy, z0 } => piezas::templo(lz, cx, cy, z0),
            Dibujo::TemploEtapa { cx, cy, z0 } => piezas::templo_etapa(lz, cx, cy, z0),
            Dibujo::TemploTule { cx, cy, z0 } => piezas::templo_tule(lz, cx, cy, z0),
            Dibujo::Cultivo { x0, y0, z0, w, d, cultivo } => piezas::cultivo(lz, x0, y0, z0, w, d, cultivo),
            Dibujo::Teotihuacan { cx, cy, z0 } => piezas::teotihuacan(lz, cx, cy, z0),
            Dibujo::Tula { cx, cy, z0 } => piezas::tula(lz, cx, cy, z0),
            Dibujo::Xochicalco { cx, cy, z0 } => piezas::xochicalco(lz, cx, cy, z0),
            Dibujo::Cholula { cx, cy, z0 } => piezas::cholula(lz, cx, cy, z0),
            Dibujo::Altar { tx, ty, z0 } => piezas::altar_viento(lz, tx * VOX + VOX / 2, ty * VOX + VOX / 2, z0),
            Dibujo::Boca { tx, ty, z0 } => piezas::boca_mictlan(lz, tx * VOX + VOX / 2, ty * VOX + VOX / 2, z0),
        }
    }
}

/// Las obras activas con un juego de banderas: lo que cambian del terreno, lo que dibujan y lo que ocupan.
#[derive(Default)]
pub struct Obras {
    pub terreno: HashMap<(i32, i32), Casilla>,
    pub dibujos: Vec<Dibujo>,
    /// Casillas donde no se pisa (muros) ni crecen plantas.
    pub ocupadas: HashSet<(i32, i32)>,
    /// Casillas donde no crecen plantas (patios, plazas, chinampas, calzadas).
    pub sin_plantas: HashSet<(i32, i32)>,
}

/// Pone hasta `n` casas (2×2 casillas cada una) alrededor de `centro`, en tierra pareja, sin pisar lo ocupado ni lo
/// `bloqueado`; `paja` es el porcentaje de jacales. `k` varía la disposición.
#[allow(clippy::too_many_arguments)]
pub fn poner_casas(o: &mut Obras, k: i32, centro: (i32, i32), n: u32, radio: i32, paja: u32, base: &dyn Fn(i32, i32) -> Casilla, bloqueado: &dyn Fn((i32, i32)) -> bool) {
    let (lx, ly) = centro;
    let mut puestas = 0;
    for intento in 0..(n as i32 * 12) {
        if puestas >= n {
            break;
        }
        let a = h32(k, intento, 1) as f32 / 65535.0 * std::f32::consts::TAU;
        let rr = 2.5 + (h32(k, intento, 2) as f32 / 65535.0) * radio as f32;
        let (tx, ty) = (lx + (a.cos() * rr).round() as i32, ly + (a.sin() * rr).round() as i32);
        let celdas: Vec<(i32, i32)> = (0..2).flat_map(|dy| (0..2).map(move |dx| (tx + dx, ty + dy))).collect();
        let z0 = base(tx, ty).alt as i32;
        let ok = celdas.iter().all(|&(x, y)| {
            let b = base(x, y);
            !b.agua() && (b.alt as i32 - z0).abs() <= 1 && b.alt as i32 > NIVEL_AGUA + 1
        }) && (tx - 1..tx + 3).all(|x| (ty - 1..ty + 3).all(|y| !o.ocupadas.contains(&(x, y)) && !bloqueado((x, y))));
        if !ok {
            continue;
        }
        let jacal = h32(k, intento, 3) % 100 < paja;
        let muro = if jacal || h32(k, intento, 4).is_multiple_of(2) { mat::ADOBE } else { mat::STUCCO };
        let (w, d) = (12 + (h32(k, intento, 5) % 5) as i32, 12 + (h32(k, intento, 6) % 5) as i32);
        o.dibujos.push(Dibujo::Casa { x0: tx * VOX + 1, y0: ty * VOX + 1, z0, w, d, h: if jacal { 10 } else { 12 }, muro, paja: jacal });
        for &cel in &celdas {
            o.ocupadas.insert(cel);
        }
        for y in ty - 1..ty + 3 {
            for x in tx - 1..tx + 3 {
                o.sin_plantas.insert((x, y));
            }
        }
        puestas += 1;
    }
}

fn h32(a: i32, b: i32, c: i32) -> u32 {
    (crate::iso::hash3(a, b, c) * 65535.0) as u32
}

impl Obras {
    pub fn new(banderas: &BTreeSet<String>) -> Obras {
        let c = cuenca();
        let mut o = Obras::default();
        // los caminos pochtecas (fijos): las casas no los ocupan y no crecen plantas en ellos
        let mut caminos = HashSet::new();
        for r in caminos_cuenca() {
            tallar(r, &base, &|_| Suelo::Calzada, &mut o.terreno);
            for &cel in r {
                caminos.insert(cel);
                o.sin_plantas.insert(cel);
            }
        }
        for (k, ob) in c.obras.iter().enumerate() {
            if !ob.si.iter().all(|b| banderas.contains(b)) || ob.no.iter().any(|b| banderas.contains(b)) {
                continue;
            }
            let Some(l) = c.lugar(&ob.lugar) else { continue };
            let (lx, ly) = Cuenca::en_mundo(l);
            match &ob.pieza {
                PiezaObra::Templo | PiezaObra::TemploEtapa | PiezaObra::TemploTule => {
                    let r = match ob.pieza {
                        PiezaObra::Templo => 4,
                        PiezaObra::TemploEtapa => 3,
                        _ => 2,
                    };
                    let z0 = base(lx, ly).alt as i32;
                    let (cx, cy) = (lx * VOX + VOX / 2, ly * VOX + VOX / 2);
                    o.dibujos.push(match ob.pieza {
                        PiezaObra::Templo => Dibujo::Templo { cx, cy, z0 },
                        PiezaObra::TemploEtapa => Dibujo::TemploEtapa { cx, cy, z0 },
                        _ => Dibujo::TemploTule { cx, cy, z0 },
                    });
                    for ty in ly - r..ly + r {
                        for tx in lx - r..lx + r {
                            o.ocupadas.insert((tx, ty));
                        }
                    }
                    // plaza alrededor y el frente de la escalinata
                    for ty in ly - r - 2..ly + r + 5 {
                        for tx in lx - r - 2..lx + r + 2 {
                            o.sin_plantas.insert((tx, ty));
                        }
                    }
                }
                PiezaObra::Casas { n, radio, paja } => {
                    poner_casas(&mut o, k as i32, (lx, ly), *n, *radio, *paja, &base, &|cel| caminos.contains(&cel));
                }
                PiezaObra::Chinampas { n, radio } => {
                    // parcelas de 2×5 casillas en agua somera, separadas por canales de una casilla
                    let mut puestas = 0;
                    let r = *radio;
                    'busca: for ty in (ly - r..ly + r).step_by(6) {
                        for tx in (lx - r..lx + r).step_by(3) {
                            if puestas >= *n {
                                break 'busca;
                            }
                            let celdas: Vec<(i32, i32)> = (0..5).flat_map(|dy| (0..2).map(move |dx| (tx + dx, ty + dy))).collect();
                            let somera = celdas.iter().all(|&(x, y)| {
                                let b = base(x, y);
                                b.agua() && b.alt >= 5 && !o.terreno.contains_key(&(x, y))
                            });
                            if !somera {
                                continue;
                            }
                            let z = NIVEL_AGUA + 1;
                            for &cel in &celdas {
                                o.terreno.insert(cel, Casilla { alt: z as u8, suelo: Suelo::Chinampa });
                                o.sin_plantas.insert(cel);
                            }
                            o.dibujos.push(Dibujo::Cultivo { x0: tx * VOX, y0: ty * VOX, z0: z, w: 2 * VOX, d: 5 * VOX, cultivo: (h32(tx, ty, 7) % 3) as i32 });
                            puestas += 1;
                        }
                    }
                }
                PiezaObra::Teotihuacan => {
                    // explanada a la altura del centro, la Calzada de los Muertos de la Luna a la Ciudadela
                    let z0 = base(lx, ly).alt as i32;
                    for ty in ly - 26..ly + 22 {
                        for tx in lx - 7..lx + 7 {
                            o.terreno.insert((tx, ty), Casilla { alt: z0 as u8, suelo: if (lx - 1..lx + 1).contains(&tx) { Suelo::Camino } else { Suelo::Pasto } });
                            o.sin_plantas.insert((tx, ty));
                        }
                    }
                    for (cy, r) in [(ly, 5), (ly - 19, 4)] {
                        for ty in cy - r..cy + r {
                            for tx in lx - r..lx + r {
                                o.ocupadas.insert((tx, ty));
                            }
                        }
                    }
                    o.dibujos.push(Dibujo::Teotihuacan { cx: lx * VOX + VOX / 2, cy: ly * VOX + VOX / 2, z0 });
                }
                PiezaObra::Calzada { hasta } => {
                    // dos líneas paralelas de la isla al destino, talladas como los caminos (el agua se cruza en alto
                    // y la llegada a tierra no deja escalones de más)
                    let Some(dest) = c.lugar(hasta) else { continue };
                    let (dx, dy) = Cuenca::en_mundo(dest);
                    let pasos = (dx - lx).abs().max((dy - ly).abs());
                    for (ox, oy) in [(0, 0), (1, 1)] {
                        let mut linea: Vec<(i32, i32)> = vec![];
                        for s in 0..=pasos {
                            let t = s as f32 / pasos.max(1) as f32;
                            let p = ((lx as f32 + (dx - lx) as f32 * t).round() as i32 + ox, (ly as f32 + (dy - ly) as f32 * t).round() as i32 + oy);
                            if let Some(&u) = linea.last() {
                                if u.0 != p.0 && u.1 != p.1 {
                                    linea.push((p.0, u.1));
                                }
                            }
                            if linea.last() != Some(&p) {
                                linea.push(p);
                            }
                        }
                        let antes = o.terreno.clone();
                        let alt = |x: i32, y: i32| antes.get(&(x, y)).copied().unwrap_or_else(|| base(x, y));
                        tallar(&linea, &alt, &|_| Suelo::Calzada, &mut o.terreno);
                        for cel in linea {
                            o.sin_plantas.insert(cel);
                            o.ocupadas.remove(&cel);
                        }
                    }
                }
            }
        }
        // los altares del viento (070): junto a cada ciudad, isla y santuario, en tierra libre cercana
        for l in &c.lugares {
            if !matches!(l.tipo, TipoLugar::Ciudad | TipoLugar::Isla | TipoLugar::Santuario | TipoLugar::Ruinas) {
                continue;
            }
            let (lx, ly) = Cuenca::en_mundo(l);
            if let Some(p) = libre_cerca(&o, &base, (lx + 3, ly + 3)) {
                o.poner_altar(p, base(p.0, p.1).alt as i32);
            }
        }
        // la boca del Mictlán (072): la cueva de Cincalco, al pie de Chapultepec, que se tenía por entrada al
        // inframundo (Durán; CREATIVO en su forma). Se pisa: no ocupa su casilla, sí las de los lados.
        if let Some(l) = c.lugares.iter().find(|l| l.nombre == "Chapultepec") {
            let (lx, ly) = Cuenca::en_mundo(l);
            if let Some(p) = llano_cerca(&o, &base, (lx, ly + 7)) {
                o.dibujos.push(Dibujo::Boca { tx: p.0, ty: p.1, z0: base(p.0, p.1).alt as i32 });
                for d in [(-1, 0), (1, 0), (-1, -1), (0, -1), (1, -1)] {
                    o.ocupadas.insert((p.0 + d.0, p.1 + d.1));
                }
                for y in p.1 - 2..=p.1 + 2 {
                    for x in p.0 - 2..=p.0 + 2 {
                        o.sin_plantas.insert((x, y));
                    }
                }
            }
        }
        o
    }

    /// Pone un altar del viento en la casilla (sólido; sin plantas alrededor).
    pub fn poner_altar(&mut self, p: (i32, i32), z0: i32) {
        self.dibujos.push(Dibujo::Altar { tx: p.0, ty: p.1, z0 });
        self.ocupadas.insert(p);
        for y in p.1 - 1..=p.1 + 1 {
            for x in p.0 - 1..=p.0 + 1 {
                self.sin_plantas.insert((x, y));
            }
        }
    }
}

/// La casilla más cercana a `t` con tierra llana y libre en ella y en las dos de abajo, sin desniveles que las hagan
/// muro: por donde se llega a pie a una boca (072).
pub fn llano_cerca(o: &Obras, base: &dyn Fn(i32, i32) -> Casilla, t: (i32, i32)) -> Option<(i32, i32)> {
    use super::SUBIDA;
    let cas = |x: i32, y: i32| o.terreno.get(&(x, y)).copied().unwrap_or_else(|| base(x, y));
    let bueno = |x: i32, y: i32| {
        let c = cas(x, y);
        !c.agua() && !o.ocupadas.contains(&(x, y)) && c.alt as i32 > NIVEL_AGUA && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(dx, dy)| c.alt as i32 - cas(x + dx, y + dy).alt as i32 <= SUBIDA)
    };
    for r in 0i32..16 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                let (x, y) = (t.0 + dx, t.1 + dy);
                if (0..3).all(|k| bueno(x, y + k)) && (0..3).all(|k| (cas(x, y + k).alt as i32 - cas(x, y).alt as i32).abs() <= 2) {
                    return Some((x, y));
                }
            }
        }
    }
    None
}

/// La casilla de tierra libre más cercana a `t` (con su vecina de abajo libre, para orar), en espiral.
pub fn libre_cerca(o: &Obras, base: &dyn Fn(i32, i32) -> Casilla, t: (i32, i32)) -> Option<(i32, i32)> {
    let libre = |x: i32, y: i32| {
        let b = o.terreno.get(&(x, y)).copied().unwrap_or_else(|| base(x, y));
        !b.agua() && !o.ocupadas.contains(&(x, y)) && b.alt as i32 > NIVEL_AGUA
    };
    for r in 0i32..10 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                let (x, y) = (t.0 + dx, t.1 + dy);
                if libre(x, y) && libre(x, y + 1) && (base(x, y).alt as i32 - base(x, y + 1).alt as i32).abs() <= 2 {
                    return Some((x, y));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_is_64_by_64_with_known_classes_and_a_blending_border() {
        let c = cuenca();
        assert_eq!(c.mapa.len(), (MAPA * MAPA) as usize, "64 líneas de 64 caracteres");
        for (k, &ch) in c.mapa.iter().enumerate() {
            let (i, j) = (k as i32 % MAPA, k as i32 / MAPA);
            assert!(ch == b'#' || clase(ch).is_some(), "carácter desconocido {:?} en ({i}, {j})", ch as char);
            let borde = i < 2 || j < 2 || i >= MAPA - 2 || j >= MAPA - 2;
            assert_eq!(borde, ch == b'#', "el borde (2 caracteres) es `#` y solo el borde, ({i}, {j})");
        }
    }

    fn rumbo_grados(r: &str) -> f32 {
        const R: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSO", "SO", "OSO", "O", "ONO", "NO", "NNO"];
        R.iter().position(|x| *x == r).unwrap_or_else(|| panic!("rumbo desconocido {r}")) as f32 * 22.5
    }

    #[test]
    fn places_keep_the_bearing_and_distance_of_the_research() {
        let c = cuenca();
        let t = c.lugar("Tenochtitlan").expect("Tenochtitlan");
        let mut nombres = HashSet::new();
        for l in &c.lugares {
            assert!(nombres.insert(&l.nombre), "nombre repetido {}", l.nombre);
            assert!((8..LADO_C - 8).contains(&l.x) && (8..LADO_C - 8).contains(&l.y), "{} fuera del mapa útil", l.nombre);
            let (Some(r), Some(km)) = (&l.rumbo, l.km) else { continue };
            let (dx, dy) = ((l.x - t.x) as f32, (l.y - t.y) as f32);
            let ang = dx.atan2(-dy).to_degrees().rem_euclid(360.0);
            let diff = (ang - rumbo_grados(r) + 540.0).rem_euclid(360.0) - 180.0;
            assert!(diff.abs() <= 22.5, "{}: rumbo {ang:.0}° y la investigación dice {r}", l.nombre);
            let d = (dx * dx + dy * dy).sqrt() / KM;
            let tol = if matches!(l.tipo, TipoLugar::Volcan { .. } | TipoLugar::Paso) { 0.37 } else { 0.25 };
            assert!((d - km).abs() <= km * tol, "{}: {d:.1} km y la investigación dice {km}", l.nombre);
        }
    }

    #[test]
    fn places_sit_on_the_right_ground() {
        let c = cuenca();
        for l in &c.lugares {
            let (tx, ty) = Cuenca::en_mundo(l);
            let cas = c.casilla(tx, ty, || panic!("{} cae en el borde", l.nombre)).unwrap();
            match l.tipo {
                TipoLugar::Isla => {
                    assert_eq!(c.letra(tx, ty), b'o', "{} va en una isla", l.nombre);
                    assert!(!cas.agua(), "{} no queda bajo el agua", l.nombre);
                }
                TipoLugar::Ciudad | TipoLugar::Santuario => assert!(!cas.agua(), "{} en tierra", l.nombre),
                _ => {}
            }
        }
        // las obras nombran lugares que existen y sus banderas son identificadores
        for o in &c.obras {
            assert!(c.lugar(&o.lugar).is_some(), "obra en lugar desconocido {}", o.lugar);
            if let PiezaObra::Calzada { hasta } = &o.pieza {
                assert!(c.lugar(hasta).is_some(), "calzada hacia lugar desconocido {hasta}");
            }
            for b in o.si.iter().chain(&o.no) {
                assert!(!b.is_empty() && b.chars().all(|ch| ch.is_ascii_lowercase() || ch == '_'), "bandera {b:?}");
            }
        }
    }

    #[test]
    fn the_lakes_are_where_the_research_puts_them() {
        let c = cuenca();
        let agua = |x: i32, y: i32| c.casilla(X0 + x, Y0 + y, || unreachable!()).unwrap().agua();
        // Texcoco al este de la isla, la laguna dulce alrededor, Xochimilco y Chalco al sur, Xaltocan al norte
        assert!(agua(150, 110), "Texcoco");
        assert!(agua(104, 120) || agua(102, 120), "la laguna al poniente de la isla");
        assert!(agua(110, 160), "Xochimilco");
        assert!(agua(158, 168), "Chalco");
        assert!(agua(150, 46), "Xaltocan");
        assert!(!agua(110, 120), "la isla de Tenochtitlan");
        let cima = c.casilla(X0 + 232, Y0 + 228, || unreachable!()).unwrap();
        assert!(cima.alt >= 80 && cima.suelo == Suelo::Nieve, "el Popocatépetl, nevado: {cima:?}");
    }
}
