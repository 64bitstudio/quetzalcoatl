//! Material de roca continuo (ticket 018): lo usa el terreno 3/4 del RPG (`rpg/ground.rs`) para pintar muros y
//! caras sin que se vea la rejilla. El horneado de salas laterales con autotiling era del juego de plataformas
//! (etiqueta `v-plataformas`).

use macroquad::prelude::*;

use crate::art::{hash, mix};
use crate::canvas::bayer;
use crate::scenery::fbm;

/// Cómo se pinta la roca de una zona.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Natural,
    Labrada,
    Vidrio,
}

/// Material de la roca de una zona.
pub struct TileSrc {
    /// Rampa de la roca: [oscuro, sombra, medio, luz].
    pub ramp: [Color; 4],
    pub style: Style,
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
