//! Anclas, caminos pochtecas, ríos y aldeas fuera de la cuenca (ticket 064, `docs/definiciones/mundo-abierto-mexica.md`
//! D3 y HU-1). Todo sale de la semilla y se calcula una vez por mundo, sobre el terreno sin obras.
//!
//! - **Anclas** (`assets/mundo/anclas.ron`): rumbo y distancia de la investigación, movidos por la semilla hasta ±12° y
//!   ±12 %; siempre fuera de la cuenca y sobre una explanada.
//! - **Ríos:** nacen en lo alto y bajan por la máxima pendiente hasta el agua; su altura nunca sube.
//! - **Caminos pochtecas:** de la puerta de la cuenca (o de otra ancla) al ancla, por un A* grueso (rejilla de 4
//!   casillas) que evita los riscos; se tallan para que siempre se puedan caminar y cruzan los ríos por puentes.
//! - **Aldeas:** grupos de jacales junto a los caminos.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use serde::Deserialize;

use super::cuenca::{self, Cuenca, Dibujo};
use super::{h64, Bioma, Casilla, Mundo, Suelo, LADO, NIVEL_AGUA, VOX};

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum TipoAncla {
    Tula,
    Xochicalco,
    Cholula,
    Ciudad { casas: u32 },
}

#[derive(Deserialize, Clone, Debug)]
pub struct DatoAncla {
    pub nombre: String,
    pub rumbo: String,
    pub km: f32,
    pub tipo: TipoAncla,
    pub desde: String,
}

#[derive(Deserialize)]
struct ArchivoAnclas {
    anclas: Vec<DatoAncla>,
}

pub fn datos_anclas() -> &'static Vec<DatoAncla> {
    static A: OnceLock<Vec<DatoAncla>> = OnceLock::new();
    A.get_or_init(|| ron::from_str::<ArchivoAnclas>(include_str!("../../assets/mundo/anclas.ron")).expect("assets/mundo/anclas.ron").anclas)
}

/// Nombre, música y enemigos de una región. El juego los usa cuando el mundo abierto pase a ser la partida (067);
/// mientras, solo los valida su prueba.
#[derive(Deserialize, Clone, Debug)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct Region {
    pub bioma: Bioma,
    pub nombre: String,
    pub musica: String,
    pub enemigos: Vec<String>,
}

#[derive(Deserialize)]
struct ArchivoRegiones {
    regiones: Vec<Region>,
}

pub fn regiones() -> &'static Vec<Region> {
    static R: OnceLock<Vec<Region>> = OnceLock::new();
    R.get_or_init(|| ron::from_str::<ArchivoRegiones>(include_str!("../../assets/mundo/regiones.ron")).expect("assets/mundo/regiones.ron").regiones)
}

/// La región (nombre, música, enemigos) de un bioma.
#[cfg_attr(not(test), allow(dead_code))]
pub fn region(b: Bioma) -> &'static Region {
    regiones().iter().find(|r| r.bioma == b).expect("cada bioma tiene región")
}

/// Grados del rumbo (N = 0, en el sentido del reloj).
pub fn rumbo_grados(r: &str) -> f32 {
    const R: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSO", "SO", "OSO", "O", "ONO", "NO", "NNO"];
    R.iter().position(|x| *x == r).unwrap_or_else(|| panic!("rumbo desconocido {r}")) as f32 * 22.5
}

#[derive(Clone, Debug)]
pub struct Ancla {
    pub nombre: String,
    pub tx: i32,
    pub ty: i32,
    pub tipo: TipoAncla,
}

/// Lo que la red agrega al mundo, igual que las obras de la cuenca.
#[derive(Default)]
pub struct Red {
    semilla: u64,
    pub anclas: Vec<Ancla>,
    pub caminos: Vec<Vec<(i32, i32)>>,
    pub rios: Vec<Vec<(i32, i32)>>,
    /// Centro de cada aldea.
    pub aldeas: Vec<(i32, i32)>,
    pub terreno: HashMap<(i32, i32), Casilla>,
    pub dibujos: Vec<Dibujo>,
    pub ocupadas: HashSet<(i32, i32)>,
    pub sin_plantas: HashSet<(i32, i32)>,
}

/// Quita los lazos de una ruta: si vuelve a una casilla ya pisada, se corta lo que hay en medio (una casilla que se
/// pisa dos veces se tallaría con dos alturas).
pub fn sin_lazos(ruta: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    let mut out: Vec<(i32, i32)> = Vec::with_capacity(ruta.len());
    let mut dónde: HashMap<(i32, i32), usize> = HashMap::new();
    for c in ruta {
        if let Some(&i) = dónde.get(&c) {
            for q in out.drain(i + 1..) {
                dónde.remove(&q);
            }
        } else {
            dónde.insert(c, out.len());
            out.push(c);
        }
    }
    out
}

/// ¿Está en el interior fijo de la cuenca (sin su borde de 16 casillas)?
fn en_cuenca(tx: i32, ty: i32) -> bool {
    (cuenca::X0 + 16..cuenca::X0 + cuenca::LADO_C - 16).contains(&tx) && (cuenca::Y0 + 16..cuenca::Y0 + cuenca::LADO_C - 16).contains(&ty)
}

/// Las anclas de una semilla: solo su posición (es barato; lo usa la prueba de las 200 semillas).
pub fn anclas(m: &Mundo) -> Vec<Ancla> {
    let t = m.inicio();
    datos_anclas()
        .iter()
        .enumerate()
        .map(|(k, a)| {
            let h = h64(m.semilla, 64 + k as i64, 0x0a0c);
            let va = (((h & 0xffff) as f32 / 65535.0) - 0.5) * 24.0;
            let vd = 1.0 + ((((h >> 16) & 0xffff) as f32 / 65535.0) - 0.5) * 0.24;
            let ang = (rumbo_grados(&a.rumbo) + va).to_radians();
            let mut d = a.km * cuenca::KM * vd;
            let pos = |d: f32| ((t.0 as f32 + ang.sin() * d).round() as i32, (t.1 as f32 - ang.cos() * d).round() as i32);
            // siempre fuera de la cuenca (con un margen) y en tierra firme
            while Cuenca::dentro(pos(d).0, pos(d).1) || Cuenca::dentro(pos(d).0 + 6, pos(d).1 + 6) || Cuenca::dentro(pos(d).0 - 6, pos(d).1 - 6) {
                d += 2.0;
            }
            let (mut tx, mut ty) = pos(d);
            'tierra: for r in 0..20 {
                for (dx, dy) in [(0, 0), (r, 0), (-r, 0), (0, r), (0, -r)] {
                    if !m.casilla_pura(tx + dx, ty + dy).agua() {
                        tx += dx;
                        ty += dy;
                        break 'tierra;
                    }
                }
            }
            Ancla { nombre: a.nombre.clone(), tx: tx.clamp(20, LADO - 20), ty: ty.clamp(20, LADO - 20), tipo: a.tipo }
        })
        .collect()
}

/// Casillas del terreno puro muestreadas cada 4 (la rejilla de los ríos y del A* de los caminos).
struct Malla(Vec<Casilla>);

const G: i32 = 4;

impl Malla {
    fn new(m: &Mundo) -> Malla {
        let n = LADO / G;
        Malla((0..n * n).map(|i| m.casilla_pura((i % n) * G, (i / n) * G)).collect())
    }
    fn en(&self, x: i32, y: i32) -> Casilla {
        let n = LADO / G;
        let (gx, gy) = ((x / G).clamp(0, n - 1), (y / G).clamp(0, n - 1));
        self.0[(gy * n + gx) as usize]
    }
}

impl Red {
    pub fn new(m: &Mundo) -> Red {
        let mut red = Red { semilla: m.semilla, anclas: anclas(m), ..Default::default() };
        let malla = Malla::new(m);
        let pura = |x: i32, y: i32| m.casilla_pura(x, y);
        // 1. explanadas de las anclas
        for a in red.anclas.clone().iter() {
            let z = pura(a.tx, a.ty).alt.max((NIVEL_AGUA + 2) as u8);
            let r = 9;
            for ty in a.ty - r - 4..a.ty + r + 4 {
                for tx in a.tx - r - 4..a.tx + r + 4 {
                    let d = (((tx - a.tx).pow(2) + (ty - a.ty).pow(2)) as f32).sqrt();
                    if d > (r + 4) as f32 {
                        continue;
                    }
                    let p = pura(tx, ty);
                    // borde suave de 4 casillas hacia el terreno
                    let t = ((d - r as f32) / 4.0).clamp(0.0, 1.0);
                    let alt = (z as f32 * (1.0 - t) + p.alt as f32 * t).round().max((NIVEL_AGUA + 1) as f32) as u8;
                    red.terreno.insert((tx, ty), Casilla { alt, suelo: if d <= r as f32 { Suelo::Pasto } else { p.suelo } });
                    red.sin_plantas.insert((tx, ty));
                }
            }
            let (cx, cy, z0) = (a.tx * VOX + VOX / 2, a.ty * VOX + VOX / 2, z as i32);
            match a.tipo {
                TipoAncla::Tula => red.dibujos.push(Dibujo::Tula { cx, cy, z0 }),
                TipoAncla::Xochicalco => red.dibujos.push(Dibujo::Xochicalco { cx, cy, z0 }),
                TipoAncla::Cholula => {
                    // el Tlachihualtépetl: un cerro de 10 casillas de radio, cubierto de pasto
                    for ty in a.ty - 10..a.ty + 10 {
                        for tx in a.tx - 10..a.tx + 10 {
                            let d = (((tx - a.tx).pow(2) + (ty - a.ty).pow(2)) as f32).sqrt();
                            if d < 9.5 {
                                let h = z as f32 + 22.0 * (1.0 - (d / 9.5).powi(2));
                                red.terreno.insert((tx, ty), Casilla { alt: h.round() as u8, suelo: Suelo::Pasto });
                                red.ocupadas.insert((tx, ty));
                            }
                        }
                    }
                    red.dibujos.push(Dibujo::Cholula { cx, cy, z0 });
                }
                TipoAncla::Ciudad { .. } => {
                    // las casas se ponen después de los caminos, para no pisarlos
                    red.dibujos.push(Dibujo::TemploTule { cx, cy, z0 });
                }
            }
            for ty in a.ty - 2..a.ty + 2 {
                for tx in a.tx - 2..a.tx + 2 {
                    red.ocupadas.insert((tx, ty));
                }
            }
        }
        // 2. ríos
        red.trazar_rios(&malla);
        // 3. caminos pochtecas
        let c = cuenca::cuenca();
        for a in datos_anclas() {
            let origen = c.lugar(&a.desde).map(Cuenca::en_mundo).or_else(|| red.anclas.iter().find(|x| x.nombre == a.desde).map(|x| (x.tx, x.ty)));
            let destino = red.anclas.iter().find(|x| x.nombre == a.nombre).map(|x| (x.tx, x.ty + 4));
            let (Some(o), Some(d)) = (origen, destino) else { continue };
            let o = if c.lugar(&a.desde).is_some() { o } else { (o.0, o.1 + 4) };
            if let Some(r) = red.ruta_gruesa(&malla, o, d) {
                red.caminos.push(r);
            }
        }
        for r in red.caminos.clone() {
            let antes = red.terreno.clone();
            let alt = |x: i32, y: i32| antes.get(&(x, y)).copied().unwrap_or_else(|| pura(x, y));
            cuenca::tallar(&r, &alt, &|c: Casilla| if c.suelo == Suelo::Rio { Suelo::Puente } else { Suelo::Calzada }, &mut red.terreno);
            for &cel in &r {
                red.sin_plantas.insert(cel);
                red.ocupadas.remove(&cel);
            }
        }
        // 4. casas de las ciudades ancla y aldeas junto a los caminos; ninguna casa pisa un camino
        let camino: HashSet<(i32, i32)> = red.caminos.iter().flatten().copied().collect();
        for (k, a) in red.anclas.clone().iter().enumerate() {
            if let TipoAncla::Ciudad { casas } = a.tipo {
                let terr = red.terreno.clone();
                let base = |x: i32, y: i32| terr.get(&(x, y)).copied().unwrap_or_else(|| pura(x, y));
                let mut o = cuenca::Obras::default();
                o.ocupadas.extend(red.ocupadas.iter().copied());
                cuenca::poner_casas(&mut o, 500 + k as i32, (a.tx, a.ty), casas, 7, 50, &base, &|cel| camino.contains(&cel));
                red.dibujos.extend(o.dibujos);
                red.ocupadas.extend(o.ocupadas);
                red.sin_plantas.extend(o.sin_plantas);
            }
        }
        // altares del viento en las anclas (070)
        for a in red.anclas.clone() {
            let terr = red.terreno.clone();
            let base = |x: i32, y: i32| terr.get(&(x, y)).copied().unwrap_or_else(|| pura(x, y));
            let mut o = cuenca::Obras::default();
            o.ocupadas.extend(red.ocupadas.iter().copied());
            o.ocupadas.extend(camino.iter().copied());
            if let Some(p) = cuenca::libre_cerca(&o, &base, (a.tx + 4, a.ty + 6)) {
                let mut nuevo = cuenca::Obras::default();
                nuevo.poner_altar(p, base(p.0, p.1).alt as i32);
                red.dibujos.extend(nuevo.dibujos);
                red.ocupadas.extend(nuevo.ocupadas);
                red.sin_plantas.extend(nuevo.sin_plantas);
            }
        }
        for (ci, r) in red.caminos.clone().iter().enumerate() {
            let mut i = 30;
            while i + 30 < r.len() {
                let (x, y) = r[i];
                for (ox, oy) in [(6, 0), (-6, 0), (0, 6), (0, -6)] {
                    let c0 = (x + ox, y + oy);
                    let suelo = red.terreno.get(&c0).copied().unwrap_or_else(|| pura(c0.0, c0.1));
                    if suelo.agua() || en_cuenca(c0.0, c0.1) {
                        continue;
                    }
                    let terr = red.terreno.clone();
                    let base = |x: i32, y: i32| terr.get(&(x, y)).copied().unwrap_or_else(|| pura(x, y));
                    let mut o = cuenca::Obras::default();
                    o.ocupadas.extend(red.ocupadas.iter().copied());
                    let n = 4 + (h64(m.semilla, ci as i64, i as i64) % 3) as u32;
                    cuenca::poner_casas(&mut o, 900 + ci as i32 * 100 + i as i32, c0, n, 4, 75, &base, &|cel| camino.contains(&cel));
                    if o.dibujos.len() >= 3 {
                        red.dibujos.extend(o.dibujos);
                        o.ocupadas.retain(|c| !red.ocupadas.contains(c));
                        red.ocupadas.extend(o.ocupadas);
                        red.sin_plantas.extend(o.sin_plantas);
                        red.aldeas.push(c0);
                        break;
                    }
                }
                i += 60;
            }
        }
        red
    }

    /// A* sobre una rejilla de 4 casillas que evita el agua honda, los riscos y el interior de la cuenca; cruza ríos.
    fn ruta_gruesa(&self, malla: &Malla, o: (i32, i32), d: (i32, i32)) -> Option<Vec<(i32, i32)>> {
        let alt = |x: i32, y: i32| self.terreno.get(&(x, y)).copied().unwrap_or_else(|| malla.en(x, y));
        let costo = |gx: i32, gy: i32| -> Option<i32> {
            let (x, y) = (gx * G, gy * G);
            // el interior de la cuenca es fijo: los caminos de fuera no lo pisan (salen de su borde)
            if en_cuenca(x, y) {
                return None;
            }
            let c = alt(x, y);
            if c.agua() && c.suelo != Suelo::Rio {
                return None;
            }
            let pend = [(G, 0), (0, G), (-G, 0), (0, -G)].iter().map(|(dx, dy)| (alt(x + dx, y + dy).alt as i32 - c.alt as i32).abs()).max().unwrap_or(0);
            let rio = if c.suelo == Suelo::Rio { 15 } else { 0 };
            Some(10 + pend * 4 + rio)
        };
        let (go, gd) = ((o.0 / G, o.1 / G), (d.0 / G, d.1 / G));
        let gruesa = cuenca::ruta(go, gd, 1, 1, LADO / G - 1, LADO / G - 1, &costo)?;
        // de la rejilla gruesa a casillas: tramos rectos 4-conexos entre nodos, con el origen y el destino exactos
        let mut puntos: Vec<(i32, i32)> = gruesa.iter().map(|&(gx, gy)| (gx * G, gy * G)).collect();
        puntos.insert(0, o);
        puntos.push(d);
        let mut out = vec![o];
        for w in puntos.windows(2) {
            let (mut x, mut y) = w[0];
            let (bx, by) = w[1];
            while (x, y) != (bx, by) {
                if x != bx {
                    x += (bx - x).signum();
                } else {
                    y += (by - y).signum();
                }
                if out.last() != Some(&(x, y)) {
                    out.push((x, y));
                }
            }
        }
        Some(sin_lazos(out))
    }

    fn trazar_rios(&mut self, malla: &Malla) {
        let alt = |x: i32, y: i32| malla.en(x, y);
        let mut usadas: HashSet<(i32, i32)> = HashSet::new();
        // fuentes: nodos altos fuera de la cuenca, elegidos por la semilla
        let mut fuentes = vec![];
        for gy in (8..LADO - 8).step_by(48) {
            for gx in (8..LADO - 8).step_by(48) {
                let h = h64(self.semilla, gx as i64, gy as i64 ^ 0x2105);
                let (x, y) = ((gx + (h % 40) as i32) / G * G, (gy + ((h >> 8) % 40) as i32) / G * G);
                if !Cuenca::dentro(x, y) && alt(x, y).alt as i32 >= 28 && (h >> 20).is_multiple_of(2) {
                    fuentes.push((x, y));
                }
            }
        }
        for f in fuentes {
            let mut nodos = vec![f];
            let mut cur = f;
            let mut llano = 0;
            for _ in 0..250 {
                let ca = alt(cur.0, cur.1).alt;
                // el vecino más bajo que no se haya visitado (en llano, el que más se aleja de la fuente)
                let sig = [(G, 0), (-G, 0), (0, G), (0, -G), (G, G), (G, -G), (-G, G), (-G, -G)]
                    .iter()
                    .map(|(dx, dy)| (cur.0 + dx, cur.1 + dy))
                    .filter(|&(x, y)| (4..LADO - 4).contains(&x) && (4..LADO - 4).contains(&y) && !nodos.contains(&(x, y)))
                    .min_by_key(|&(x, y)| (alt(x, y).alt, -((x - f.0).abs() + (y - f.1).abs())));
                let Some(n) = sig else { break };
                let an = alt(n.0, n.1).alt;
                // nunca sube; por llano avanza hasta 6 pasos
                if an > ca || Cuenca::dentro(n.0, n.1) {
                    break;
                }
                if an == ca {
                    llano += 1;
                    if llano > 6 {
                        break;
                    }
                } else {
                    llano = 0;
                }
                nodos.push(n);
                cur = n;
                if alt(n.0, n.1).agua() {
                    break;
                }
            }
            if nodos.len() < 8 {
                continue;
            }
            // a casillas, 4-conexo, y con la altura que nunca sube
            let mut celdas = vec![nodos[0]];
            for w in nodos.windows(2) {
                let (mut x, mut y) = w[0];
                while (x, y) != w[1] {
                    if x != w[1].0 {
                        x += (w[1].0 - x).signum();
                    } else {
                        y += (w[1].1 - y).signum();
                    }
                    celdas.push((x, y));
                }
            }
            if celdas.iter().any(|c| usadas.contains(c)) {
                continue;
            }
            let mut nivel = i32::MAX;
            let mut rio = vec![];
            for &(x, y) in &celdas {
                let c = alt(x, y);
                if c.agua() {
                    break;
                }
                nivel = nivel.min(c.alt as i32 - 2).max(NIVEL_AGUA);
                self.terreno.insert((x, y), Casilla { alt: nivel as u8, suelo: Suelo::Rio });
                self.sin_plantas.insert((x, y));
                usadas.insert((x, y));
                rio.push((x, y));
            }
            if rio.len() >= 12 {
                self.rios.push(rio);
            } else {
                for c in rio {
                    self.terreno.remove(&c);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_region_has_known_music_and_enemies() {
        use crate::rpg::foe::ENEMY_KINDS;
        use crate::rpg::music::THEMES;
        for b in [Bioma::Cuenca, Bioma::Chichimeca, Bioma::Pinar, Bioma::Caliente, Bioma::Altos] {
            let r = region(b);
            assert!(THEMES.iter().any(|t| format!("{t:?}") == r.musica), "{}: tema {}", r.nombre, r.musica);
            assert!(!r.enemigos.is_empty());
            for e in &r.enemigos {
                assert!(ENEMY_KINDS.iter().any(|k| format!("{k:?}") == *e), "{}: enemigo {e}", r.nombre);
            }
        }
    }

    fn revisar_anclas(seeds: std::ops::Range<u64>) {
        let t = Mundo::sin_red(0).inicio();
        for seed in seeds {
            let m = Mundo::sin_red(seed);
            for (a, dato) in anclas(&m).iter().zip(datos_anclas()) {
                let (dx, dy) = ((a.tx - t.0) as f32, (a.ty - t.1) as f32);
                let ang = dx.atan2(-dy).to_degrees().rem_euclid(360.0);
                let diff = (ang - rumbo_grados(&dato.rumbo) + 540.0).rem_euclid(360.0) - 180.0;
                assert!(diff.abs() <= 20.0, "semilla {seed}: {} a {ang:.0}° (debe ser {})", a.nombre, dato.rumbo);
                let km = (dx * dx + dy * dy).sqrt() / cuenca::KM;
                assert!((km - dato.km).abs() <= dato.km * 0.15, "semilla {seed}: {} a {km:.0} km (debe ser {})", a.nombre, dato.km);
                assert!(!Cuenca::dentro(a.tx, a.ty), "{} fuera de la cuenca", a.nombre);
                assert!(!m.casilla_pura(a.tx, a.ty).agua(), "{} en tierra", a.nombre);
            }
        }
    }

    #[test]
    fn anchors_keep_their_bearing_and_distance_with_200_seeds() {
        revisar_anclas(0..200);
    }

    /// Cada camino se puede caminar de punta a punta (en ambos sentidos) y une su origen con su ancla.
    fn revisar_caminos(m: &Mundo) {
        let red = &m.red;
        assert_eq!(red.caminos.len(), datos_anclas().len(), "semilla {}: un camino por ancla", m.semilla);
        for (r, a) in red.caminos.iter().zip(datos_anclas()) {
            for w in r.windows(2) {
                assert!((w[0].0 - w[1].0).abs() + (w[0].1 - w[1].1).abs() == 1, "4-conexo");
                assert!(m.paso(w[0], w[1]) && m.paso(w[1], w[0]), "semilla {}: camino a {} roto entre {:?} y {:?} ({:?}, {:?})", m.semilla, a.nombre, w[0], w[1], m.casilla(w[0].0, w[0].1), m.casilla(w[1].0, w[1].1));
            }
            let fin = *r.last().unwrap();
            let anc = red.anclas.iter().find(|x| x.nombre == a.nombre).unwrap();
            assert!((fin.0 - anc.tx).abs() + (fin.1 - anc.ty).abs() <= 6, "el camino llega a {}", a.nombre);
        }
    }

    #[test]
    fn roads_are_walkable_end_to_end_and_reach_their_anchor() {
        // pocas semillas en el perfil de pruebas (pisar los caminos genera sus trozos); las 200 van en la prueba
        // ignorada, que se corre en release
        for seed in 0..3 {
            revisar_caminos(&Mundo::new(seed));
        }
    }

    #[test]
    #[ignore]
    fn medicion_de_la_red() {
        for seed in 0..6 {
            let m = Mundo::new(seed);
            let largos: Vec<usize> = m.red.rios.iter().map(|r| r.len()).collect();
            let cruces: usize = m.red.caminos.iter().map(|r| r.iter().filter(|c| m.red.rios.iter().any(|rr| rr.contains(c))).count()).sum();
            let rio: HashSet<(i32, i32)> = m.red.rios.iter().flatten().copied().collect();
            let cerca: usize = m.red.caminos.iter().flatten().filter(|&&(x, y)| (-3..=3).any(|d| rio.contains(&(x + d, y)) || rio.contains(&(x, y + d)))).count();
            let nodos_rio = rio.iter().filter(|c| c.0 % G == 0 && c.1 % G == 0).count();
            println!("semilla {seed}: {} ríos, celdas de camino sobre río {cruces}, a 3 o menos {cerca}, nodos de río en la malla {nodos_rio}, aldeas {}", largos.len(), m.red.aldeas.len());
        }
    }

    #[test]
    #[ignore]
    fn roads_are_walkable_with_200_seeds() {
        // cargo test --release roads_are_walkable_with_200_seeds -- --ignored
        for seed in 0..200 {
            revisar_caminos(&Mundo::new(seed));
        }
    }

    #[test]
    fn rivers_never_climb_and_roads_cross_them_by_bridges() {
        let (mut rios, mut puentes) = (0, 0);
        for seed in 0..6 {
            let m = Mundo::new(seed);
            rios += m.red.rios.len();
            puentes += m.red.caminos.iter().flatten().filter(|&&(x, y)| m.red.terreno.get(&(x, y)).is_some_and(|c| c.suelo == Suelo::Puente)).count();
            for rio in &m.red.rios {
                let mut prev = i32::MAX;
                for &(x, y) in rio {
                    let c = m.casilla(x, y);
                    if c.suelo == Suelo::Puente {
                        continue;
                    }
                    assert_eq!(c.suelo, Suelo::Rio);
                    assert!((c.alt as i32) <= prev, "semilla {seed}: el río sube en ({x}, {y})");
                    prev = c.alt as i32;
                }
            }
            for r in &m.red.caminos {
                assert!(r.iter().all(|&(x, y)| !m.red.terreno.get(&(x, y)).is_some_and(|c| c.agua())), "semilla {seed}: ningún camino pisa agua");
            }
        }
        assert!(rios > 0, "hay ríos");
        // los caminos que cruzan ríos lo hacen por puentes (en estas semillas casi no se cruzan: los ríos nacen en
        // lo alto y los caminos van por los llanos); el mecanismo se prueba en `a_road_over_a_river_becomes_a_bridge`
        let _ = puentes;
    }

    #[test]
    fn a_route_that_comes_back_to_a_tile_loses_the_loop() {
        let r = sin_lazos(vec![(0, 0), (1, 0), (2, 0), (2, 1), (1, 1), (1, 0), (1, -1)]);
        assert_eq!(r, vec![(0, 0), (1, 0), (1, -1)]);
    }

    #[test]
    fn a_road_over_a_river_becomes_a_bridge() {
        // una ruta recta que cruza un río de 3 casillas entre dos orillas de altura 20
        let ruta: Vec<(i32, i32)> = (0..10).map(|x| (x, 0)).collect();
        let alt = |x: i32, _y: i32| if (4..7).contains(&x) { Casilla { alt: 18, suelo: Suelo::Rio } } else { Casilla { alt: 20, suelo: Suelo::Pasto } };
        let mut t = HashMap::new();
        cuenca::tallar(&ruta, &alt, &|c: Casilla| if c.suelo == Suelo::Rio { Suelo::Puente } else { Suelo::Calzada }, &mut t);
        for x in 4..7 {
            let c = t[&(x, 0)];
            assert_eq!(c.suelo, Suelo::Puente);
            assert!(!c.agua());
        }
        for w in ruta.windows(2) {
            assert!((t[&w[0]].alt as i32 - t[&w[1]].alt as i32).abs() < crate::mundo::SUBIDA, "sin escalones");
        }
    }

    #[test]
    fn the_basin_network_reaches_every_road_from_tenochtitlan_by_causeway_and_on_foot() {
        // con las calzadas de la era, desde la isla se llega a pie al arranque de cada camino de la cuenca y a cada
        // puerta (búsqueda por anchura en el interior de la cuenca)
        let banderas = ["calzada_tepeyac", "calzada_iztapalapa", "calzada_tlacopan"].iter().map(|s| s.to_string()).collect();
        let m = Mundo::new(3).con_banderas(banderas);
        let inicio = m.inicio();
        let mut visto = HashSet::from([inicio]);
        let mut cola = std::collections::VecDeque::from([inicio]);
        while let Some(c) = cola.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (c.0 + dx, c.1 + dy);
                if Cuenca::dentro(n.0, n.1) && !visto.contains(&n) && m.paso(c, n) {
                    visto.insert(n);
                    cola.push_back(n);
                }
            }
        }
        let cu = cuenca::cuenca();
        for (a, b) in &cu.caminos {
            for nombre in [a, b] {
                let l = Cuenca::en_mundo(cu.lugar(nombre).unwrap());
                // la llegada: el lugar o su alrededor (en Teotihuacan el centro es la Pirámide del Sol)
                let cerca = (-8..=8).any(|dy| (-8..=8).any(|dx| visto.contains(&(l.0 + dx, l.1 + dy))));
                assert!(cerca, "desde Tenochtitlan no se llega a {nombre}");
            }
        }
    }
}
