//! Terreno sin cuadrícula (ticket 018, HU-3 y D4 de `docs/definiciones/rediseno-visual.md`).
//!
//! Cada sala se "hornea" una vez (al cambiar de sala) en texturas de 16 bloques de ancho:
//! - **Forma:** cada bloque sólido se clasifica en uno de los 47 casos de autotiling (máscara de 8
//!   vecinos) y según su caso se redondean las esquinas exteriores, se rellenan las interiores y los
//!   bordes expuestos se vuelven irregulares.
//! - **Material:** la roca se pinta en coordenadas de mundo (continua de un bloque a otro: no se ve la
//!   rejilla) con el estilo del bioma (natural, labrada u obsidiana).
//! - **Salientes:** estalactitas, raíces, huesos o astillas que cuelgan de los techos, solo visuales.
//! - **Contorno:** `outline_lit` y brillo de borde arriba (kit del ticket 017).
//!
//! La colisión no cambia: todo esto es dibujo. Los muros temporales (emboscadas y la puerta del jefe)
//! no se hornean: se pintan encima con los bloques de siempre.

use macroquad::prelude::*;

use crate::art::{hash, mix};
use crate::canvas::{bayer, luma, Canvas};
use crate::level::{Level, SOLID};
use crate::scenery::fbm;

/// Píxeles de arte por bloque.
pub const N: i32 = 32;
/// Bloques por textura horneada.
pub const CHUNK: i32 = 16;

/// Cómo se pinta la roca de una zona.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Natural,
    Labrada,
    Vidrio,
}

/// Qué cuelga de los techos.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hang {
    Roca,
    Raices,
    Huesos,
    Astillas,
    Goteo,
}

/// Lo que necesita el horno de cada zona.
pub struct TileSrc {
    /// Superficies (32×40, con 8 px de saliente arriba), 3 variantes.
    pub tops: Vec<Canvas>,
    /// Bloque especial raro (glifo, cráneo) incrustado en la roca.
    pub special: Canvas,
    /// Rampa de la roca: [oscuro, sombra, medio, luz].
    pub ramp: [Color; 4],
    pub style: Style,
    pub hang: Hang,
    /// Color de acento del bioma (brillos de borde, goteo).
    pub accent: Color,
}

/// Rampa de 4 tonos tomada de un bloque ya pintado (cuantiles por luminancia).
pub fn ramp_from(cv: &Canvas) -> [Color; 4] {
    let mut cs: Vec<Color> = cv.data.iter().copied().filter(|c| c.a > 0.5).collect();
    if cs.is_empty() {
        return [BLACK, DARKGRAY, GRAY, LIGHTGRAY];
    }
    cs.sort_by(|a, b| luma(*a).total_cmp(&luma(*b)));
    let q = |f: f32| cs[((cs.len() - 1) as f32 * f) as usize];
    [q(0.08), q(0.35), q(0.65), q(0.92)]
}

// ---------------------------------------------------------------- autotiling de 47 casos

/// Bits de la máscara de vecinos.
pub const NN: u8 = 1;
pub const NE: u8 = 2;
pub const EE: u8 = 4;
pub const SE: u8 = 8;
pub const SS: u8 = 16;
pub const SW: u8 = 32;
pub const WW: u8 = 64;
pub const NW: u8 = 128;

/// ¿Cuenta como sólido para la forma? Los costados fuera del mapa son pared; arriba y abajo del mapa
/// también (así el techo y el piso del borde no muestran canto).
pub fn solid_for_shape(l: &Level, tx: i32, ty: i32) -> bool {
    if ty < 0 || ty >= l.h as i32 {
        return true;
    }
    l.get(tx, ty) == SOLID
}

pub fn mask8(l: &Level, tx: i32, ty: i32) -> u8 {
    let s = |dx: i32, dy: i32| solid_for_shape(l, tx + dx, ty + dy);
    let mut m = 0;
    for (bit, dx, dy) in [(NN, 0, -1), (NE, 1, -1), (EE, 1, 0), (SE, 1, 1), (SS, 0, 1), (SW, -1, 1), (WW, -1, 0), (NW, -1, -1)] {
        if s(dx, dy) {
            m |= bit;
        }
    }
    m
}

/// Una esquina solo importa si sus dos lados vecinos son sólidos (regla del "blob" de 47 casos).
pub fn reduce(m: u8) -> u8 {
    let mut r = m & (NN | EE | SS | WW);
    for (corner, a, b) in [(NE, NN, EE), (SE, SS, EE), (SW, SS, WW), (NW, NN, WW)] {
        if m & corner != 0 && m & a != 0 && m & b != 0 {
            r |= corner;
        }
    }
    r
}

/// Las 47 máscaras reducidas distintas, en orden.
#[cfg(test)]
pub fn cases() -> Vec<u8> {
    let mut v: Vec<u8> = (0..=255u8).map(reduce).collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Índice 0..47 del caso de una máscara (el horno usa directamente la máscara reducida).
#[cfg(test)]
pub fn blob47(m: u8) -> usize {
    let r = reduce(m);
    cases().binary_search(&r).expect("toda máscara reducida es uno de los 47 casos")
}

/// Variante que nunca repite la del bloque anterior de la misma superficie.
pub fn no_repeat(h: u32, prev: Option<usize>, n: usize) -> usize {
    match prev {
        Some(p) if n > 1 => {
            let v = h as usize % (n - 1);
            if v >= p {
                v + 1
            } else {
                v
            }
        }
        _ => h as usize % n,
    }
}

// ---------------------------------------------------------------- material continuo

fn h01(x: i32, y: i32, s: i32) -> f32 {
    (hash(x as i64 * 7919 + s as i64, y as i64 * 104_729 - s as i64) % 1000) as f32 / 1000.0
}

fn pick4(r: &[Color; 4], v: f32, x: i32, y: i32) -> Color {
    let i = ((v + bayer(x, y) * 0.18) * 4.0).floor().clamp(0.0, 3.0) as usize;
    r[i]
}

/// Color de la roca en el píxel de mundo (wx, wy), continuo entre bloques.
pub fn rock_at(src: &TileSrc, wx: i32, wy: i32, seed: i32) -> Color {
    let r = &src.ramp;
    match src.style {
        Style::Natural => {
            let n = fbm(wx as f32 / 9.0, wy as f32 / 7.0, seed, 4096);
            let strata = (((wy as f32 + wx as f32 * 0.25) / 7.0).sin() * 0.5 + 0.5) * 0.22;
            // grietas: donde un segundo ruido cruza el medio
            let c = fbm(wx as f32 / 14.0, wy as f32 / 14.0, seed + 31, 4096);
            if (c - 0.5).abs() < 0.018 {
                return mix(r[0], BLACK, 0.25);
            }
            pick4(r, n * 0.72 + strata, wx, wy)
        }
        Style::Labrada => {
            // sillares de 12 px de alto, largos variables y juntas desfasadas por hilada
            let bh = 12;
            let row = wy.div_euclid(bh);
            let off = (hash(row as i64, seed as i64) % 24) as i32;
            let len = 22 + (hash(row as i64 + 7, seed as i64) % 14) as i32;
            let col = (wx + off).div_euclid(len);
            let (lx, ly) = ((wx + off).rem_euclid(len), wy.rem_euclid(bh));
            if lx == 0 || ly == 0 {
                return r[0];
            }
            let tone = h01(col, row, seed) * 0.35 + fbm(wx as f32 / 6.0, wy as f32 / 6.0, seed, 4096) * 0.4;
            let base = if ly == 1 || lx == 1 {
                0.85
            } else if ly == bh - 1 || lx == len - 1 {
                0.15
            } else {
                0.3 + tone
            };
            pick4(r, base, wx, wy)
        }
        Style::Vidrio => {
            // facetas: celdas de 14 px con una inclinación propia
            let (cx, cy) = (wx.div_euclid(14), wy.div_euclid(14));
            let tilt = h01(cx, cy, seed);
            let (lx, ly) = (wx.rem_euclid(14) as f32, wy.rem_euclid(14) as f32);
            let shade = tilt * 0.6 + (lx - ly) / 28.0 * 0.4 + 0.15;
            if (lx + ly - 13.0).abs() < 0.6 && tilt > 0.6 {
                return r[3];
            }
            pick4(r, shade.clamp(0.0, 0.95), wx, wy)
        }
    }
}

// ---------------------------------------------------------------- horneado

/// Desplazamiento irregular del borde (0..amp píxeles hacia dentro).
fn jag(along: i32, edge: i32, amp: f32, seed: i32) -> i32 {
    (fbm(along as f32 / 5.0, edge as f32 * 3.1, seed, 4096) * (amp + 1.0)).floor() as i32
}

/// Hornea los bloques `tx0..tx1` de la sala en un lienzo de arte (32 px por bloque).
/// `src(tx)` da la fuente de la zona de esa columna; `base` indica qué celdas son sólidas "de fábrica".
pub fn bake(l: &Level, tx0: i32, tx1: i32, src: &dyn Fn(i32) -> usize, srcs: &[TileSrc], seed: i32) -> Canvas {
    // margen de un bloque a cada lado para que salientes y contornos crucen bien la costura
    let (m0, m1) = (tx0 - 1, tx1 + 1);
    let w = (m1 - m0) * N;
    let h = l.h as i32 * N;
    let mut cv = Canvas::new(w, h);
    let is_solid = |tx: i32, ty: i32| solid_for_shape(l, tx, ty);
    // 1) cuerpo de la roca con su forma
    for ty in 0..l.h as i32 {
        let mut prev_top: Option<usize> = None;
        for tx in m0..m1 {
            if !is_solid(tx, ty) || tx < 0 || tx >= l.w as i32 {
                prev_top = None;
                continue;
            }
            let s = &srcs[src(tx)];
            let m = reduce(mask8(l, tx, ty));
            let (n_open, e_open, s_open, w_open) = (m & NN == 0, m & EE == 0, m & SS == 0, m & WW == 0);
            let top_v = if n_open {
                let v = no_repeat(hash(tx as i64, ty as i64 * 3 + 1), prev_top, s.tops.len());
                prev_top = Some(v);
                Some(v)
            } else {
                prev_top = None;
                None
            };
            let special = !n_open && hash(tx as i64 * 13, ty as i64 * 29 + 5).is_multiple_of(23) && m == 255;
            let ox = (tx - m0) * N;
            let oy = ty * N;
            for py in 0..N {
                for px in 0..N {
                    let (wx, wy) = (tx * N + px, ty * N + py);
                    // bordes irregulares (arriba casi plano: ahí se camina)
                    if n_open && py < jag(wx, 0, 0.6, seed) {
                        continue;
                    }
                    if s_open && (N - 1 - py) < jag(wx, 1, 2.5, seed) {
                        continue;
                    }
                    if w_open && px < jag(wy, 2, 2.0, seed) {
                        continue;
                    }
                    if e_open && (N - 1 - px) < jag(wy, 3, 2.0, seed) {
                        continue;
                    }
                    // esquinas exteriores redondeadas (más abajo que arriba)
                    let corner = |open_a: bool, open_b: bool, cx: f32, cy: f32, r: f32| -> bool {
                        if !(open_a && open_b) {
                            return false;
                        }
                        let dx = (px as f32 + 0.5 - cx).abs();
                        let dy = (py as f32 + 0.5 - cy).abs();
                        // dentro del cuadrado de la esquina y fuera del cuarto de círculo
                        dx < r && dy < r && vec2(r - dx, r - dy).length() > r
                    };
                    let nf = N as f32;
                    if corner(n_open, w_open, 0.0, 0.0, 5.0)
                        || corner(n_open, e_open, nf, 0.0, 5.0)
                        || corner(s_open, w_open, 0.0, nf, 8.0)
                        || corner(s_open, e_open, nf, nf, 8.0)
                    {
                        continue;
                    }
                    let mut c = rock_at(s, wx, wy, seed + src(tx) as i32 * 101);
                    if let Some(v) = top_v {
                        // costra de superficie del bioma en la franja de arriba
                        let t = &s.tops[v];
                        let tc = t.get(px, py + 8);
                        if py < 12 && tc.a > 0.5 {
                            c = tc;
                        }
                    }
                    if special {
                        let sc = s.special.get(px, py);
                        if sc.a > 0.5 {
                            c = sc;
                        }
                    }
                    cv.set(ox + px, oy + py, c);
                }
            }
            // salientes de la superficie hacia arriba (pasto, costra): la parte alta del bloque de superficie
            if let Some(v) = top_v {
                let t = &s.tops[v];
                for py in 0..8 {
                    for px in 0..N {
                        let c = t.get(px, py);
                        if c.a > 0.5 && !cv.opaque(ox + px, oy - 8 + py) {
                            cv.set(ox + px, oy - 8 + py, c);
                        }
                    }
                }
            }
        }
    }
    // 2) rincones: relleno en las esquinas interiores (pared con piso o techo)
    for ty in 0..l.h as i32 {
        for tx in m0..m1 {
            if is_solid(tx, ty) {
                continue;
            }
            let s = &srcs[src(tx.clamp(0, l.w as i32 - 1))];
            let ox = (tx - m0) * N;
            let oy = ty * N;
            for (wall_dx, floor_dy, r) in [(-1, 1, 6.0), (1, 1, 6.0), (-1, -1, 4.0), (1, -1, 4.0)] {
                if !(is_solid(tx + wall_dx, ty) && is_solid(tx, ty + floor_dy)) {
                    continue;
                }
                let cx = if wall_dx < 0 { 0.0 } else { N as f32 };
                let cy = if floor_dy > 0 { N as f32 } else { 0.0 };
                for py in 0..N {
                    for px in 0..N {
                        let dx = (px as f32 + 0.5 - cx).abs();
                        let dy = (py as f32 + 0.5 - cy).abs();
                        if dx < r && dy < r && vec2(r - dx, r - dy).length() > r {
                            let (wx, wy) = (tx * N + px, ty * N + py);
                            cv.set(ox + px, oy + py, rock_at(s, wx, wy, seed + src(tx.clamp(0, l.w as i32 - 1)) as i32 * 101));
                        }
                    }
                }
            }
        }
    }
    // 3) salientes que cuelgan de los techos
    for ty in 0..l.h as i32 - 1 {
        for tx in m0.max(0)..m1.min(l.w as i32) {
            if !is_solid(tx, ty) || is_solid(tx, ty + 1) {
                continue;
            }
            let s = &srcs[src(tx)];
            let ox = (tx - m0) * N;
            let base_y = (ty + 1) * N - 2;
            let count = 1 + (hash(tx as i64, ty as i64 * 11) % 3) as i32;
            for k in 0..count {
                let hk = hash(tx as i64 * 5 + k as i64, ty as i64 * 17 + 3);
                if hk % 100 > 62 {
                    continue;
                }
                let x = ox + 4 + (hk % 24) as i32;
                let len = 5 + ((hk / 24) % 12) as i32;
                hang(&mut cv, s, x, base_y, len, hk);
            }
        }
    }
    // 4) contorno con luz y brillo en los bordes de arriba
    cv.outline_lit();
    let accent = srcs[src(tx0.clamp(0, l.w as i32 - 1))].accent;
    cv.rim(vec2(0.0, -1.0), mix(accent, WHITE, 0.4), 0.28);
    // recorta el margen
    let mut out = Canvas::new((tx1 - tx0) * N, h);
    for y in 0..h {
        for x in 0..out.w {
            out.set(x, y, cv.get(x + N, y));
        }
    }
    out
}

/// Dibuja un saliente colgante de `len` píxeles con el estilo de la zona.
fn hang(cv: &mut Canvas, s: &TileSrc, x: i32, y: i32, len: i32, hk: u32) {
    let r = &s.ramp;
    match s.hang {
        Hang::Roca | Hang::Astillas => {
            let wid = if s.hang == Hang::Astillas { 2 + (hk % 2) as i32 } else { 3 + (hk % 3) as i32 };
            for d in 0..len {
                let half = ((wid as f32) * (1.0 - d as f32 / len as f32)).ceil() as i32;
                for dx in -half..=half {
                    let c = if dx < 0 { r[2] } else if dx == 0 { r[1] } else { r[0] };
                    let c = if s.hang == Hang::Astillas && dx == -half { mix(s.accent, WHITE, 0.3) } else { c };
                    cv.set(x + dx, y + d, c);
                }
            }
        }
        Hang::Raices => {
            let mut px = x as f32;
            for d in 0..len + 4 {
                px += ((hk >> (d % 16)) & 1) as f32 * 0.6 - 0.3;
                cv.set(px as i32, y + d, if d % 3 == 0 { r[1] } else { r[0] });
            }
        }
        Hang::Huesos => {
            // hueso largo colgado con nudos en las puntas
            let bone = Color::new(0.86, 0.82, 0.7, 1.0);
            let shade = Color::new(0.6, 0.55, 0.45, 1.0);
            for d in 0..len {
                cv.set(x, y + d, bone);
                cv.set(x + 1, y + d, shade);
            }
            for (dx, dy) in [(-1, len), (2, len), (-1, len + 1), (0, len + 1), (1, len + 1), (2, len + 1)] {
                cv.set(x + dx, y + dy, bone);
            }
        }
        Hang::Goteo => {
            for d in 0..len / 2 {
                cv.set(x, y + d, s.accent);
            }
            cv.set(x, y + len / 2 + 2, s.accent);
            cv.set(x, y + len / 2 + 3, mix(s.accent, WHITE, 0.4));
        }
    }
}

/// Terreno horneado de la sala actual.
pub struct Terrain {
    /// Número de serie del nivel horneado.
    pub serial: u64,
    /// Sólidos de fábrica (para distinguir los muros temporales).
    pub base: Vec<bool>,
    pub w: usize,
    pub h: usize,
    /// (bloque inicial, textura).
    pub chunks: Vec<(i32, Texture2D)>,
}

impl Terrain {
    /// ¿Sigue valiendo para este nivel? Solo si es el mismo nivel: los muros temporales (emboscadas,
    /// puerta del jefe) cambian celdas pero no el número de serie.
    pub fn matches(&self, l: &Level) -> bool {
        self.serial == l.serial
    }
    /// ¿La celda es un sólido horneado (no hace falta dibujarla bloque a bloque)?
    pub fn baked(&self, tx: i32, ty: i32) -> bool {
        tx >= 0 && ty >= 0 && (tx as usize) < self.w && (ty as usize) < self.h && self.base[ty as usize * self.w + tx as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level_from(rows: &[&str]) -> Level {
        let mut l = crate::level::build_prologue();
        l.serial = crate::level::next_serial();
        l.w = rows[0].len();
        l.h = rows.len();
        l.tiles = rows.iter().flat_map(|r| r.bytes().map(|b| if b == b'#' { SOLID } else { crate::level::EMPTY })).collect();
        l
    }

    fn src() -> Vec<TileSrc> {
        let mut top = Canvas::new(32, 40);
        top.rect(0, 6, 32, 34, Color::new(0.3, 0.6, 0.3, 1.0));
        vec![TileSrc {
            tops: vec![top.clone(), top.clone(), top],
            special: Canvas::new(32, 32),
            ramp: [Color::new(0.1, 0.1, 0.12, 1.0), Color::new(0.25, 0.22, 0.25, 1.0), Color::new(0.4, 0.36, 0.38, 1.0), Color::new(0.6, 0.55, 0.5, 1.0)],
            style: Style::Natural,
            hang: Hang::Roca,
            accent: Color::new(0.4, 0.9, 0.8, 1.0),
        }]
    }

    #[test]
    fn every_neighbourhood_is_one_of_47_cases() {
        let c = cases();
        assert_eq!(c.len(), 47);
        for m in 0..=255u8 {
            assert!(blob47(m) < 47);
        }
        assert_ne!(blob47(0), blob47(255), "bloque aislado y bloque rodeado son casos distintos");
        // una esquina sin sus dos lados no cambia el caso
        assert_eq!(blob47(NE), blob47(0));
        assert_ne!(blob47(NN | EE | NE), blob47(NN | EE));
    }

    #[test]
    fn a_long_surface_never_repeats_a_variant_twice_in_a_row() {
        let mut prev = None;
        for tx in 0..500 {
            let v = no_repeat(hash(tx, 99), prev, 3);
            assert!(v < 3);
            assert_ne!(Some(v), prev, "variante repetida en {tx}");
            prev = Some(v);
        }
    }

    #[test]
    fn baking_rounds_outer_corners_and_keeps_collision() {
        let l = level_from(&["......", "......", "..##..", "..##..", "......", "######"]);
        let tiles_before = l.tiles.clone();
        let cv = bake(&l, 0, l.w as i32, &|_| 0, &src(), 7);
        assert_eq!(l.tiles, tiles_before, "hornear no toca la colisión");
        // centro del bloque flotante: roca
        assert!(cv.opaque(2 * N + 20, 3 * N + 10));
        // esquina inferior izquierda exterior del bloque flotante (fila 3, columna 2): recortada
        assert!(!cv.opaque(2 * N, 4 * N - 1), "la esquina de abajo debe estar redondeada");
        // lejos de todo: vacío
        assert!(!cv.opaque(N / 2, N / 2));
        // el contorno sale del lado de la sombra: bajo el bloque flotante hay un borde oscuro
        // (el borde de abajo es irregular, así que se busca en las últimas filas)
        let x = 2 * N + 16;
        assert!((4 * N - 5..=4 * N + 1).any(|y| { let c = cv.get(x, y); c.a > 0.5 && luma(c) < 0.2 }), "falta contorno oscuro bajo el bloque");
    }

    #[test]
    fn temporary_walls_do_not_force_a_rebake() {
        let mut l = level_from(&["......", "......", "......", "######"]);
        let t = Terrain { serial: l.serial, base: l.tiles.iter().map(|&t| t == SOLID).collect(), w: l.w, h: l.h, chunks: vec![] };
        // muro de emboscada: una columna completa
        for y in 0..3 {
            l.set(1, y, SOLID);
        }
        assert!(t.matches(&l));
        assert!(!t.baked(1, 0), "el muro temporal se dibuja aparte");
        // otra sala (aunque mida igual) es otro nivel
        let other = level_from(&["......", "......", "######", "......"]);
        assert_ne!(other.serial, l.serial);
        assert!(!t.matches(&other));
    }
}
