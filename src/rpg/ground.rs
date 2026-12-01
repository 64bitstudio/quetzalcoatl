//! Terreno 3/4 de las zonas cenitales (ticket 029, decisiones D1/D8 de `docs/definiciones/rpg-cenital.md`).
//!
//! Cada zona se "hornea" en trozos de 8×8 tiles (texturas de 256×256 de arte, 2 px por unidad lógica):
//! - **Suelo** continuo (losas o tierra) con detalles por tile que nunca repiten el del vecino izquierdo ni
//!   el de arriba, y sombra de contacto al pie de los muros.
//! - **Muros** en vista 3/4: la **tapa** (vista desde arriba) y, en la fila de muro que tiene suelo debajo,
//!   la **cara frontal** con su labrado, ceja de luz y base oscura. Bordes irregulares y esquinas redondeadas,
//!   contorno con luz y brillo de borde (kit del rediseño).
//! - **Abismos** con su acantilado en el borde de arriba y **agua** con orilla (el brillo animado se pinta
//!   encima al dibujar).
//!
//! El horneado se reparte entre cuadros con un presupuesto de tiempo (`Ground::step`), así que cambiar de
//! zona no congela el juego: el fundido de entrada espera a que estén listos los trozos visibles.

use macroquad::prelude::*;

use super::zone::{Cell, Zone};
use crate::art::{hash, hex, mix};
use crate::canvas::{bayer, Canvas};
use crate::scenery::fbm;
use crate::terrain::{no_repeat, rock_at, Hang, Style, TileSrc};

/// Píxeles de arte por tile.
pub const N: i32 = 32;
/// Alto (en arte) de la tapa que se ve sobre una cara frontal.
pub const CAP: i32 = 10;
/// Tiles por lado de cada trozo horneado.
pub const CHUNK: i32 = 8;
/// Variantes de detalle del suelo.
pub const FLOOR_VARIANTS: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorKind {
    /// Losas de piedra (plazas, templos).
    Losas,
    /// Tierra apisonada con piedras (cuevas, caminos).
    Tierra,
}

/// Paleta y materiales de un bioma en vista cenital.
#[derive(Clone, Debug)]
pub struct Look {
    pub floor: [Color; 4],
    pub floor_kind: FloorKind,
    pub top: [Color; 4],
    pub face: [Color; 4],
    pub face_style: Style,
    pub accent: Color,
    pub water: [Color; 3],
    /// Fondo fuera del mapa.
    pub void: Color,
    /// Luz ambiente del bioma (0.5 = neutra, ver `light.rs`).
    pub ambient: Color,
}

fn ramp(c: [u32; 4]) -> [Color; 4] {
    [hex(c[0]), hex(c[1]), hex(c[2]), hex(c[3])]
}

/// Biomas cenitales disponibles. El nombre sale de la cabecera `bioma:` de cada zona.
pub fn look(bioma: &str) -> Look {
    match bioma {
        // río de sangre del primer nivel del Mictlán (Apanohuaya): roca rojiza, tierra oscura, cráneos
        "mictlan1" | "mictlan" => Look {
            floor: ramp([0x1a1012, 0x2a1a1a, 0x3a2622, 0x5a3c32]),
            floor_kind: FloorKind::Tierra,
            top: ramp([0x4a2630, 0x6a3a44, 0x8e5660, 0xb87e7e]),
            face: ramp([0x12080c, 0x241016, 0x3a1a20, 0x58282c]),
            face_style: Style::Natural,
            accent: hex(0xd84a50),
            water: [hex(0x3a0610), hex(0x6a0c18), hex(0xb02a30)],
            void: hex(0x080305),
            ambient: Color::new(0.46, 0.4, 0.42, 1.0),
        },
        // los demás niveles toman la paleta de su bioma del rediseño (ticket 041)
        "mictlan2" => mictlan(
            [0x1a1418, 0x2a2026, 0x3e2e34, 0x5a4450],
            [0x3a2412, 0x5e3a1c, 0x8a5a2e, 0xc08a4a],
            [0x100a14, 0x221826, 0x3a2a3a, 0x5c4656],
            Style::Natural,
            0xff7a20,
            [0x2a1206, 0x5a2a0a, 0xff7a20],
            (0.5, 0.42, 0.4),
        ),
        "mictlan3" => mictlan(
            [0x0c0a12, 0x16121e, 0x221c2e, 0x3a3250],
            [0x0a1a16, 0x14402e, 0x22805a, 0x5af0b0],
            [0x07060c, 0x110e1a, 0x1c1828, 0x4a4468],
            Style::Vidrio,
            0x3ef0a0,
            [0x061210, 0x0e2a22, 0x3ef0a0],
            (0.38, 0.37, 0.46),
        ),
        "mictlan4" => mictlan(
            [0x24242c, 0x34343e, 0x46465a, 0x62627a],
            [0x2a2a34, 0x484856, 0x6a6a7c, 0xa8a8bc],
            [0x1e1e26, 0x34343e, 0x4e4e5a, 0x76768a],
            Style::Natural,
            0xd8e0f0,
            [0x101828, 0x223454, 0xa8c4ff],
            (0.44, 0.46, 0.56),
        ),
        "mictlan5" => mictlan(
            [0x2a140c, 0x401e12, 0x5a2c1a, 0x7a4026],
            [0x5a1a10, 0x8a2a18, 0xb84020, 0xe8a040],
            [0x24100a, 0x441c12, 0x6a2e1c, 0x98482c],
            Style::Labrada,
            0xf2c14e,
            [0x3a1008, 0x6a1c10, 0xf2c14e],
            (0.5, 0.42, 0.44),
        ),
        "mictlan6" => mictlan(
            [0x1c2228, 0x2a323c, 0x3c4654, 0x56627a],
            [0x384250, 0x586474, 0x8894a4, 0xc0c8d4],
            [0x14181e, 0x262e38, 0x3e4856, 0x667284],
            Style::Labrada,
            0xe8d8b0,
            [0x0c1420, 0x1c2c40, 0x8aa8c8],
            (0.42, 0.45, 0.5),
        ),
        "mictlan7" => mictlan(
            [0x1a0a0e, 0x2a1016, 0x40181e, 0x5e2a2a],
            [0x3a0c14, 0x6a1420, 0x9a2030, 0xd84a50],
            [0x12060c, 0x260c16, 0x3e1222, 0x60202e],
            Style::Natural,
            0xff6a3a,
            [0x2a0408, 0x5a0a10, 0xff6a3a],
            (0.5, 0.4, 0.4),
        ),
        // aguas oscuras: casi no hay luz (como el nivel 8 del juego anterior)
        "mictlan8" => Look {
            ambient: Color::new(0.06, 0.07, 0.1, 1.0),
            ..mictlan(
                [0x060a12, 0x0c1420, 0x142032, 0x22344a],
                [0x081420, 0x102638, 0x1a3c54, 0x3a7890],
                [0x03060c, 0x08101c, 0x0e1a2c, 0x1e3048],
                Style::Natural,
                0x4ae0d0,
                [0x02060c, 0x061422, 0x4ae0d0],
                (0.1, 0.1, 0.1),
            )
        },
        "mictlan9" => mictlan(
            [0x141a18, 0x202826, 0x323c3a, 0x4a5654],
            [0x2a302c, 0x4a524c, 0x707a72, 0xb0bab0],
            [0x0e1210, 0x1c2220, 0x30383a, 0x4e5a58],
            Style::Labrada,
            0x8affc0,
            [0x081410, 0x10241e, 0x8affc0],
            (0.42, 0.47, 0.45),
        ),
        // Tollan en ruinas (ticket 051): losas ocre agrietadas, piedra labrada gastada, luz de tarde polvosa
        "tollan" => Look {
            floor: ramp([0x3a2c1e, 0x58442e, 0x76603e, 0x9a8054]),
            floor_kind: FloorKind::Losas,
            top: ramp([0x4a4236, 0x6a5e4c, 0x8a7c64, 0xb0a084]),
            face: ramp([0x2a2218, 0x46382a, 0x62503c, 0x806a52]),
            face_style: Style::Labrada,
            accent: hex(0xe0a050),
            water: [hex(0x2a2010), hex(0x4a3a1e), hex(0x8a7444)],
            void: hex(0x0e0a06),
            ambient: Color::new(0.56, 0.5, 0.44, 1.0),
        },
        // borde de Tlalocan (ticket 051): selva húmeda, tierra verde oscura, agua de cenote turquesa
        "tlalocan" => mictlan(
            [0x14200e, 0x22341a, 0x324a24, 0x4a6a34],
            [0x1e3a18, 0x2e5a24, 0x44803a, 0x6aa852],
            [0x101a0c, 0x1c2c16, 0x2c4222, 0x426034],
            Style::Natural,
            0x5ad0c8,
            [0x0c3a3a, 0x14666a, 0x5ad0c8],
            (0.44, 0.52, 0.46),
        ),
        // Teotihuacan (ticket 052): losas de estuco claro de la Calzada, talud y tablero gris, luz de amanecer dorada
        "teotihuacan" => Look {
            floor: ramp([0x4a3e34, 0x6a5a4a, 0x8c7a64, 0xb8a486]),
            floor_kind: FloorKind::Losas,
            top: ramp([0x3a3a3e, 0x56565c, 0x76767e, 0xa0a0a8]),
            face: ramp([0x24242a, 0x3a3a42, 0x56565e, 0x7a7a84]),
            face_style: Style::Labrada,
            accent: hex(0xffb040),
            water: [hex(0x123a52), hex(0x1d5a78), hex(0x6fb3c9)],
            void: hex(0x0a0a10),
            ambient: Color::new(0.58, 0.52, 0.46, 1.0),
        },
        // superficie: plaza de piedra clara con pasto (Tamoanchan y regiones de arriba)
        _ => Look {
            floor: ramp([0x4a4036, 0x62564a, 0x7c6e5e, 0x9a8a74]),
            floor_kind: FloorKind::Losas,
            top: ramp([0x3a5a34, 0x4e7a3e, 0x6a9a4a, 0x9cc46a]),
            face: ramp([0x3a2e2a, 0x564640, 0x766058, 0x9a8072]),
            face_style: Style::Labrada,
            accent: hex(0xf2c14e),
            water: [hex(0x123a52), hex(0x1d5a78), hex(0x6fb3c9)],
            void: hex(0x0b0a10),
            ambient: Color::new(0.5, 0.5, 0.5, 1.0),
        },
    }
}

/// Paleta de un nivel del Mictlán: suelo de tierra, tapa, cara, estilo de la cara, acento, agua y luz ambiente.
fn mictlan(floor: [u32; 4], top: [u32; 4], face: [u32; 4], style: Style, accent: u32, water: [u32; 3], amb: (f32, f32, f32)) -> Look {
    Look {
        floor: ramp(floor),
        floor_kind: FloorKind::Tierra,
        top: ramp(top),
        face: ramp(face),
        face_style: style,
        accent: hex(accent),
        water: [hex(water[0]), hex(water[1]), hex(water[2])],
        void: mix(hex(face[0]), BLACK, 0.6),
        ambient: Color::new(amb.0, amb.1, amb.2, 1.0),
    }
}

/// Qué se ve en un tile.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// Suelo (incluye salidas, disparadores y lo que tiene objetos encima).
    Suelo,
    /// Muro visto desde arriba.
    Tapa,
    /// Muro con suelo debajo: se ve su cara frontal.
    Cara,
    Agua,
    Abismo,
}

fn is_wall(z: &Zone, tx: i32, ty: i32) -> bool {
    matches!(z.at(tx, ty), Cell::Muro | Cell::Casa | Cell::Templo | Cell::Lanzador(_) | Cell::Candado(_))
}

/// Material de los muros que no dependen del bioma.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WallKind {
    Roca,
    /// Casa: techo de paja visto desde arriba y pared de estuco blanco.
    Casa,
    /// Templo: plataforma de estuco rojo con greca escalonada en el frente.
    Templo,
}

fn wall_kind(c: Cell) -> WallKind {
    match c {
        Cell::Casa => WallKind::Casa,
        Cell::Templo => WallKind::Templo,
        _ => WallKind::Roca,
    }
}

const PAJA: [u32; 4] = [0x5a3e1a, 0x8a6428, 0xb8903c, 0xe0c070];
const ESTUCO: [u32; 4] = [0x8a7a6a, 0xb8a894, 0xdcd0bc, 0xf4ecdc];
const TEMPLO_TAPA: [u32; 4] = [0x5a1e16, 0x8a2e20, 0xb04430, 0xd8704a];
const TEMPLO_CARA: [u32; 4] = [0x3e120e, 0x6a1e16, 0x92301e, 0xb84a2e];

/// Color de una tapa de casa o templo en el píxel de mundo (wx, wy).
fn special_top(k: WallKind, wx: i32, wy: i32, seed: i32) -> Color {
    match k {
        WallKind::Casa => {
            // paja en hileras diagonales con fibras sueltas
            let r = ramp(PAJA);
            let stripe = (wx + wy * 2).rem_euclid(6);
            let n = fbm(wx as f32 / 3.0, wy as f32 / 9.0, seed + 41, 4096);
            if stripe == 0 {
                r[0]
            } else {
                pick4(&r, 0.25 + n * 0.55 + if stripe == 1 { 0.2 } else { 0.0 }, wx, wy)
            }
        }
        _ => {
            // estuco rojo con losas grandes
            let r = ramp(TEMPLO_TAPA);
            let (lx, ly) = (wx.rem_euclid(24), wy.rem_euclid(24));
            if lx == 0 || ly == 0 {
                return r[0];
            }
            pick4(&r, 0.4 + fbm(wx as f32 / 8.0, wy as f32 / 8.0, seed + 43, 4096) * 0.35, wx, wy)
        }
    }
}

/// Distancia en arte desde el píxel (px, py) del tile (tx, ty) hasta el borde de la mole del templo en cada
/// dirección: (arriba, abajo, izquierda, derecha). Mira hasta 6 tiles.
fn temple_dist(z: &Zone, tx: i32, ty: i32, px: i32, py: i32) -> [i32; 4] {
    let run = |dx: i32, dy: i32| (1..=6).take_while(|k| z.at(tx + dx * k, ty + dy * k) == Cell::Templo).count() as i32;
    [run(0, -1) * N + py, run(0, 1) * N + (N - 1 - py), run(-1, 0) * N + px, run(1, 0) * N + (N - 1 - px)]
}

/// Tapa del templo vista desde arriba: gradas concéntricas. Cada grada sube un tono y muestra su peralte
/// (el escalón visto de frente) del lado de abajo.
#[allow(clippy::too_many_arguments)]
fn temple_top(z: &Zone, tx: i32, ty: i32, px: i32, py: i32, wx: i32, wy: i32, seed: i32) -> Color {
    const STEP: i32 = 14;
    let d = temple_dist(z, tx, ty, px, py);
    let min = *d.iter().min().unwrap_or(&0);
    let tier = (min / STEP).min(4);
    let within = min % STEP;
    let south = d[1] == min;
    let top = ramp(TEMPLO_TAPA);
    let face = ramp(TEMPLO_CARA);
    if south && within < 5 && tier > 0 {
        // peralte de la grada: cara roja con línea de luz arriba
        return if within == 4 { mix(top[3], WHITE, 0.2) } else { face[1 + (within as usize % 2)] };
    }
    if within == 0 && tier > 0 {
        return mix(top[3], WHITE, 0.1);
    }
    let base = special_top(WallKind::Templo, wx, wy, seed);
    // las gradas altas, más claras
    mix(base, top[3], tier as f32 * 0.09)
}

/// Color de una cara de casa o templo; `fy` es la altura dentro de la cara (0 arriba).
fn special_face(k: WallKind, wx: i32, wy: i32, fy: i32, seed: i32) -> Color {
    match k {
        WallKind::Casa => {
            let r = ramp(ESTUCO);
            pick4(&r, 0.45 + fbm(wx as f32 / 6.0, wy as f32 / 6.0, seed + 47, 4096) * 0.3, wx, wy)
        }
        _ => {
            let r = ramp(TEMPLO_CARA);
            // greca escalonada (xicalcoliuhqui) en una banda clara
            if (5..13).contains(&fy) {
                let band = ramp(ESTUCO);
                let (lx, ly) = (wx.rem_euclid(16), fy - 5);
                let step = if lx < 8 { lx / 2 } else { (15 - lx) / 2 };
                let on = ly == 0 || ly == 7 || (ly == step.min(6) + 1 && lx % 8 != 0);
                return if on { r[0] } else { band[2] };
            }
            pick4(&r, 0.35 + fbm(wx as f32 / 7.0, wy as f32 / 5.0, seed + 53, 4096) * 0.4, wx, wy)
        }
    }
}

pub fn part(z: &Zone, tx: i32, ty: i32) -> Part {
    match z.at(tx, ty) {
        Cell::Muro | Cell::Casa | Cell::Templo | Cell::Lanzador(_) | Cell::Candado(_) => {
            if ty + 1 >= z.h as i32 || is_wall(z, tx, ty + 1) {
                Part::Tapa
            } else {
                Part::Cara
            }
        }
        Cell::Agua => Part::Agua,
        Cell::Abismo => Part::Abismo,
        _ => Part::Suelo,
    }
}

/// Variante de detalle de un tile de suelo: distinta de la del vecino izquierdo y de la de arriba.
pub fn floor_variant(tx: i32, ty: i32, left: Option<usize>, up: Option<usize>) -> usize {
    let h = hash(tx as i64 * 31 + 7, ty as i64 * 17 + 3);
    let v = no_repeat(h, left, FLOOR_VARIANTS);
    if Some(v) == up {
        // la siguiente que tampoco choque con la izquierda
        (1..FLOOR_VARIANTS).map(|k| (v + k) % FLOOR_VARIANTS).find(|c| Some(*c) != left && Some(*c) != up).unwrap_or(v)
    } else {
        v
    }
}

/// Variantes de todo el mapa (las de muros y agua quedan en `None`).
pub fn floor_variants(z: &Zone) -> Vec<Option<usize>> {
    let mut v: Vec<Option<usize>> = vec![None; z.w * z.h];
    for ty in 0..z.h {
        for tx in 0..z.w {
            if part(z, tx as i32, ty as i32) != Part::Suelo {
                continue;
            }
            let left = if tx > 0 { v[ty * z.w + tx - 1] } else { None };
            let up = if ty > 0 { v[(ty - 1) * z.w + tx] } else { None };
            v[ty * z.w + tx] = Some(floor_variant(tx as i32, ty as i32, left, up));
        }
    }
    v
}

fn pick4(r: &[Color; 4], v: f32, x: i32, y: i32) -> Color {
    r[((v + bayer(x, y) * 0.18) * 4.0).floor().clamp(0.0, 3.0) as usize]
}

fn src_of(r: [Color; 4], style: Style, accent: Color) -> TileSrc {
    TileSrc { tops: Vec::new(), special: Canvas::new(1, 1), ramp: r, style, hang: Hang::Roca, accent }
}

/// Color del suelo en el píxel de mundo (wx, wy) de arte.
fn floor_at(l: &Look, wx: i32, wy: i32, seed: i32) -> Color {
    let r = &l.floor;
    match l.floor_kind {
        FloorKind::Losas => {
            // losas de 16×16 de arte (medio tile) con juntas y tono propio, filas desfasadas
            let row = wy.div_euclid(16);
            let off = if row % 2 == 0 { 0 } else { 8 };
            let col = (wx + off).div_euclid(16);
            let (lx, ly) = ((wx + off).rem_euclid(16), wy.rem_euclid(16));
            if lx == 0 || ly == 0 {
                return r[0];
            }
            let tone = (hash(col as i64, row as i64 + seed as i64) % 100) as f32 / 100.0;
            let n = fbm(wx as f32 / 5.0, wy as f32 / 5.0, seed, 4096);
            let base = if ly == 1 || lx == 1 { 0.8 } else { 0.25 + tone * 0.3 + n * 0.25 };
            pick4(r, base, wx, wy)
        }
        FloorKind::Tierra => {
            // manchas grandes y tranquilas (dos tonos casi siempre) con alguna piedrita clara
            let n = fbm(wx as f32 / 16.0, wy as f32 / 12.0, seed, 4096);
            let speck = hash(wx as i64, wy as i64 + seed as i64).is_multiple_of(211);
            if speck {
                return r[3];
            }
            pick4(r, 0.28 + n * 0.42, wx, wy)
        }
    }
}

/// Detalles por variante dentro de un tile de suelo (coordenadas locales 0..N).
fn floor_detail(l: &Look, v: usize, px: i32, py: i32, h: u32) -> Option<Color> {
    let r = &l.floor;
    let (cx, cy) = (6 + (h % 18) as i32, 6 + ((h / 18) % 18) as i32);
    match v {
        // grieta en zigzag
        1 => {
            let t = px - cx;
            (t.abs() < 10 && py == cy + (t / 3) % 2).then_some(r[0])
        }
        // piedritas
        2 => {
            for k in 0..3 {
                let (sx, sy) = (cx + (k * 5) % 9 - 4, cy + (k * 7) % 7 - 3);
                if (px - sx).abs() <= 1 && (py - sy).abs() <= 1 {
                    return Some(if px - sx < 0 || py - sy < 0 { r[3] } else { r[1] });
                }
            }
            None
        }
        // mata de pasto o musgo del color de acento del bioma
        3 => {
            let dx = px - cx;
            let dy = cy - py;
            ((0..6).contains(&dy) && dx.abs() <= 3 && (dx.abs() * 2 <= 6 - dy) && (px + py) % 2 == 0).then(|| mix(l.top[2], l.accent, 0.15))
        }
        _ => None,
    }
}

/// Desplazamiento irregular del borde (0..amp píxeles hacia dentro).
fn jag(along: i32, edge: i32, amp: f32, seed: i32) -> i32 {
    (fbm(along as f32 / 5.0, edge as f32 * 3.1, seed, 4096) * (amp + 1.0)).floor() as i32
}

fn rounded_out(px: i32, py: i32, cx: f32, cy: f32, r: f32) -> bool {
    let dx = (px as f32 + 0.5 - cx).abs();
    let dy = (py as f32 + 0.5 - cy).abs();
    dx < r && dy < r && vec2(r - dx, r - dy).length() > r
}

/// Hornea el rectángulo de tiles `area = (tx0, ty0, tw, th)` en un lienzo de arte.
pub fn bake_canvas(z: &Zone, l: &Look, variants: &[Option<usize>], area: (i32, i32, i32, i32), seed: i32) -> Canvas {
    let (tx0, ty0, tw, th) = area;
    // un tile de margen para que contornos y bordes crucen bien las costuras
    let (m0x, m0y) = (tx0 - 1, ty0 - 1);
    let (w, h) = ((tw + 2) * N, (th + 2) * N);
    let mut floor = Canvas::new(w, h);
    let mut walls = Canvas::new(w, h);
    let top_src = src_of(l.top, Style::Natural, l.accent);
    let face_src = src_of(l.face, l.face_style, l.accent);
    let inside = |tx: i32, ty: i32| tx >= 0 && ty >= 0 && tx < z.w as i32 && ty < z.h as i32;
    for ty in m0y..m0y + th + 2 {
        for tx in m0x..m0x + tw + 2 {
            if !inside(tx, ty) {
                continue;
            }
            let (ox, oy) = ((tx - m0x) * N, (ty - m0y) * N);
            let p = part(z, tx, ty);
            let hk = hash(tx as i64 * 7 + 1, ty as i64 * 13 + 5);
            // --- suelo (también debajo de muros, por si un borde irregular lo deja ver)
            let var = variants.get(ty as usize * z.w + tx as usize).copied().flatten();
            for py in 0..N {
                for px in 0..N {
                    let (wx, wy) = (tx * N + px, ty * N + py);
                    let mut c = floor_at(l, wx, wy, seed);
                    if let Some(v) = var {
                        if let Some(d) = floor_detail(l, v, px, py, hk) {
                            c = d;
                        }
                    }
                    // sombra de contacto: al pie de una cara frontal y junto a muros laterales
                    if p == Part::Suelo {
                        let mut shade = 0.0f32;
                        if part(z, tx, ty - 1) == Part::Cara && py < 8 {
                            shade = shade.max((8 - py) as f32 / 8.0 * 0.55);
                        }
                        if is_wall(z, tx - 1, ty) && px < 4 {
                            shade = shade.max((4 - px) as f32 / 4.0 * 0.3);
                        }
                        if is_wall(z, tx + 1, ty) && px >= N - 4 {
                            shade = shade.max((px - (N - 5)) as f32 / 4.0 * 0.3);
                        }
                        if shade > 0.0 && bayer(wx, wy) < shade * 1.6 {
                            c = mix(c, Color::new(0.02, 0.01, 0.04, 1.0), shade);
                        }
                    }
                    floor.set(ox + px, oy + py, c);
                }
            }
            match p {
                Part::Agua => {
                    for py in 0..N {
                        for px in 0..N {
                            let (wx, wy) = (tx * N + px, ty * N + py);
                            let shore_n = z.at(tx, ty - 1) != Cell::Agua && py < 4;
                            let shore_s = z.at(tx, ty + 1) != Cell::Agua && py >= N - 2;
                            let shore_w = z.at(tx - 1, ty) != Cell::Agua && px < 2;
                            let shore_e = z.at(tx + 1, ty) != Cell::Agua && px >= N - 2;
                            let c = if shore_n {
                                // orilla de arriba: el borde del suelo que cae al agua
                                if py < 2 { l.face[2] } else { l.face[0] }
                            } else if shore_s || shore_w || shore_e {
                                mix(l.water[2], WHITE, 0.25)
                            } else {
                                let n = fbm(wx as f32 / 11.0, wy as f32 / 6.0, seed + 9, 4096);
                                if n + bayer(wx, wy) * 0.15 > 0.62 { l.water[1] } else { l.water[0] }
                            };
                            floor.set(ox + px, oy + py, c);
                        }
                    }
                }
                Part::Abismo => {
                    let lip = z.at(tx, ty - 1) != Cell::Abismo;
                    for py in 0..N {
                        for px in 0..N {
                            let (wx, wy) = (tx * N + px, ty * N + py);
                            let c = if lip && py < 12 {
                                // acantilado: la cara del suelo que cae al vacío
                                let k = py as f32 / 12.0;
                                let rc = rock_at(&face_src, wx, wy, seed + 3);
                                mix(rc, BLACK, k * 0.85)
                            } else {
                                let n = bayer(wx, wy);
                                if n > 0.97 { Color::new(0.12, 0.08, 0.14, 1.0) } else { Color::new(0.02, 0.015, 0.03, 1.0) }
                            };
                            floor.set(ox + px, oy + py, c);
                        }
                    }
                }
                Part::Tapa | Part::Cara => {
                    let n_open = !is_wall(z, tx, ty - 1) && ty > 0;
                    let w_open = !is_wall(z, tx - 1, ty) && tx > 0;
                    let e_open = !is_wall(z, tx + 1, ty) && tx + 1 < z.w as i32;
                    let face = p == Part::Cara;
                    let kind = wall_kind(z.at(tx, ty));
                    let portal = face && matches!(z.at(tx, ty + 1), Cell::Salida(_));
                    for py in 0..N {
                        for px in 0..N {
                            let (wx, wy) = (tx * N + px, ty * N + py);
                            if n_open && py < jag(wx, 0, 2.0, seed) {
                                continue;
                            }
                            if w_open && px < jag(wy, 2, 2.0, seed) {
                                continue;
                            }
                            if e_open && (N - 1 - px) < jag(wy, 3, 2.0, seed) {
                                continue;
                            }
                            let nf = N as f32;
                            if (n_open && w_open && rounded_out(px, py, 0.0, 0.0, 6.0))
                                || (n_open && e_open && rounded_out(px, py, nf, 0.0, 6.0))
                                || (face && w_open && rounded_out(px, py, 0.0, nf, 3.0))
                                || (face && e_open && rounded_out(px, py, nf, nf, 3.0))
                            {
                                continue;
                            }
                            let c = if face && py >= CAP {
                                let fy = py - CAP;
                                if fy == 0 {
                                    // ceja: el canto de la tapa recibe luz
                                    mix(if kind == WallKind::Roca { l.top[3] } else { WHITE }, WHITE, 0.15)
                                } else if fy == 1 || py >= N - 2 {
                                    // sombra bajo la ceja y base oscura donde la cara toca el suelo
                                    if kind == WallKind::Roca { l.face[0] } else { mix(special_face(kind, wx, wy, 99, seed), BLACK, 0.45) }
                                } else if portal && (3..N - 3).contains(&px) && fy >= 3 {
                                    // entrada del portal: oscuridad con brillo del bioma al fondo
                                    let k = (fy - 3) as f32 / (N - CAP - 5) as f32;
                                    mix(Color::new(0.02, 0.01, 0.03, 1.0), l.accent, (k * 0.5).min(0.45) * if bayer(wx, wy) < k { 1.0 } else { 0.4 })
                                } else if kind == WallKind::Roca {
                                    rock_at(&face_src, wx, wy, seed + 17)
                                } else {
                                    special_face(kind, wx, wy, fy, seed)
                                }
                            } else if kind == WallKind::Roca {
                                rock_at(&top_src, wx, wy, seed + 29)
                            } else if kind == WallKind::Templo {
                                temple_top(z, tx, ty, px, py, wx, wy, seed)
                            } else {
                                special_top(kind, wx, wy, seed)
                            };
                            walls.set(ox + px, oy + py, c);
                        }
                    }
                }
                Part::Suelo => {}
            }
        }
    }
    walls.outline_lit();
    walls.rim(vec2(0.0, -1.0), mix(l.top[3], WHITE, 0.35), 0.35);
    floor.blit(&walls, 0, 0, false);
    // recorta el margen
    let mut out = Canvas::new(tw * N, th * N);
    for y in 0..out.h {
        for x in 0..out.w {
            out.set(x, y, floor.get(x + N, y + N));
        }
    }
    out
}

/// Terreno horneado de una zona, por trozos.
pub struct Ground {
    pub look: Look,
    variants: Vec<Option<usize>>,
    cw: i32,
    ch: i32,
    chunks: Vec<Option<Texture2D>>,
    seed: i32,
    /// Peor tiempo de horneado de un cuadro, en ms (para la línea de depuración).
    pub worst_ms: f32,
}

impl Ground {
    pub fn new(z: &Zone) -> Ground {
        let cw = (z.w as i32 + CHUNK - 1) / CHUNK;
        let ch = (z.h as i32 + CHUNK - 1) / CHUNK;
        let seed = (z.id.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)) % 997) as i32;
        Ground { look: look(&z.biome), variants: floor_variants(z), cw, ch, chunks: (0..cw * ch).map(|_| None).collect(), seed, worst_ms: 0.0 }
    }

    fn chunk_range(&self, cam: Vec2, view: Vec2) -> (i32, i32, i32, i32) {
        let span = CHUNK as f32 * 16.0;
        let x0 = ((cam.x / span).floor() as i32).clamp(0, self.cw - 1);
        let x1 = (((cam.x + view.x) / span).floor() as i32).clamp(0, self.cw - 1);
        let y0 = ((cam.y / span).floor() as i32).clamp(0, self.ch - 1);
        let y1 = (((cam.y + view.y) / span).floor() as i32).clamp(0, self.ch - 1);
        (x0, x1, y0, y1)
    }

    /// ¿Están horneados todos los trozos que se ven desde `cam`?
    pub fn visible_ready(&self, cam: Vec2, view: Vec2) -> bool {
        let (x0, x1, y0, y1) = self.chunk_range(cam, view);
        (y0..=y1).all(|cy| (x0..=x1).all(|cx| self.chunks[(cy * self.cw + cx) as usize].is_some()))
    }

    /// Hornea trozos pendientes durante a lo más `budget_ms`, primero los visibles y luego los más cercanos.
    pub fn step(&mut self, z: &Zone, cam: Vec2, view: Vec2, budget_ms: f32) {
        let start = std::time::Instant::now();
        let center = cam + view / 2.0;
        let span = CHUNK as f32 * 16.0;
        let mut order: Vec<(f32, i32)> = (0..self.cw * self.ch)
            .filter(|&i| self.chunks[i as usize].is_none())
            .map(|i| {
                let c = vec2(((i % self.cw) as f32 + 0.5) * span, ((i / self.cw) as f32 + 0.5) * span);
                ((c - center).length(), i)
            })
            .collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, i) in order {
            if start.elapsed().as_secs_f32() * 1000.0 >= budget_ms {
                break;
            }
            let (cx, cy) = (i % self.cw, i / self.cw);
            let tw = CHUNK.min(z.w as i32 - cx * CHUNK);
            let th = CHUNK.min(z.h as i32 - cy * CHUNK);
            let cv = bake_canvas(z, &self.look, &self.variants, (cx * CHUNK, cy * CHUNK, tw, th), self.seed);
            self.chunks[i as usize] = Some(cv.to_texture());
        }
        self.worst_ms = self.worst_ms.max(start.elapsed().as_secs_f32() * 1000.0);
    }

    /// Dibuja los trozos horneados que se ven (cámara de mundo activa).
    pub fn draw(&self, cam: Vec2, view: Vec2) {
        let (x0, x1, y0, y1) = self.chunk_range(cam, view);
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                if let Some(t) = &self.chunks[(cy * self.cw + cx) as usize] {
                    let (w, h) = (t.width() / 2.0, t.height() / 2.0);
                    draw_texture_ex(t, cx as f32 * CHUNK as f32 * 16.0, cy as f32 * CHUNK as f32 * 16.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpg::zone;

    fn test_zone() -> Zone {
        zone::parse("t", "bioma: superficie\n---\n#######\n#.....#\n#.###.#\n#.###.#\n#.....#\n#######\n").unwrap()
    }

    #[test]
    fn walls_with_floor_below_show_their_face() {
        let z = test_zone();
        assert_eq!(part(&z, 2, 3), Part::Cara, "muro con suelo debajo: cara");
        assert_eq!(part(&z, 2, 2), Part::Tapa, "muro con muro debajo: solo tapa");
        assert_eq!(part(&z, 0, 5), Part::Tapa, "la última fila no muestra cara");
        assert_eq!(part(&z, 1, 1), Part::Suelo);
        // en el horneado, la parte baja de una cara es del labrado de la cara y la de una tapa no
        let l = look("superficie");
        let v = floor_variants(&z);
        let cv = bake_canvas(&z, &l, &v, (0, 0, z.w as i32, z.h as i32), 5);
        let in_face = |tx: i32, ty: i32| {
            let c = cv.get(tx * N + 16, ty * N + 22);
            l.face.contains(&c)
        };
        assert!(in_face(3, 3), "la cara frontal se pinta con la rampa de cara");
        assert!(!in_face(3, 2), "la tapa no lleva cara");
        let top_px = cv.get(3 * N + 16, 3 * N + 4);
        assert!(!l.face.contains(&top_px), "arriba de la cara se ve la tapa");
    }

    #[test]
    fn floor_details_never_repeat_their_left_or_upper_neighbor() {
        let z = zone::load("prueba").unwrap();
        let v = floor_variants(&z);
        let mut used = [0usize; FLOOR_VARIANTS];
        for ty in 0..z.h {
            for tx in 0..z.w {
                let Some(a) = v[ty * z.w + tx] else { continue };
                used[a] += 1;
                if tx > 0 {
                    assert_ne!(Some(a), v[ty * z.w + tx - 1], "repite a la izquierda en ({tx},{ty})");
                }
                if ty > 0 {
                    assert_ne!(Some(a), v[(ty - 1) * z.w + tx], "repite arriba en ({tx},{ty})");
                }
            }
        }
        assert!(used.iter().all(|&n| n > 0), "se usan todas las variantes: {used:?}");
    }

    #[test]
    fn baking_a_chunk_fits_the_frame_budget() {
        // un trozo de 8×8 tiles; en el perfil de pruebas (optimizado) debe tardar bastante menos que un cuadro
        let z = zone::load("prueba").unwrap();
        let l = look("mictlan1");
        let v = floor_variants(&z);
        let t = std::time::Instant::now();
        let cv = bake_canvas(&z, &l, &v, (8, 8, CHUNK, CHUNK), 3);
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        assert_eq!((cv.w, cv.h), (CHUNK * N, CHUNK * N));
        assert!(ms < 60.0, "hornear un trozo tardó {ms:.1} ms");
    }
}
