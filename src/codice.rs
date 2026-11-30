//! Identidad visual de códice (ticket 012, HU-12 de `docs/definiciones/roguelite-mictlan.md`): la paleta base
//! de los códices (rojo, ocre, turquesa, negro de humo, blanco hueso y amate), los marcos de la interfaz con greca
//! escalonada y los numerales vigesimales (opcionales en lugar de los arábigos).
//!
//! **Numerales:** sistema vigesimal de los códices del centro de México: bolsa de copal (*xiquipilli*) = 8000,
//! pluma o cabello (*tzontli*) = 400, bandera (*pantli*) = 20. Las unidades (1–19) se escriben con **barras de 5
//! y puntos**, como pide el criterio del ticket (las fuentes mexicas suelen usar solo puntos; ver PENDIENTES).

use macroquad::prelude::*;

use crate::art::{hex, px_rect};

pub const ROJO: u32 = 0xb8322e;
pub const OCRE: u32 = 0xd89a3a;
pub const TURQUESA: u32 = 0x2aa18a;
pub const NEGRO: u32 = 0x1a1410;
pub const HUESO: u32 = 0xf0e4c8;
pub const AMATE: u32 = 0xc8a878;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Glyph {
    /// Xiquipilli: bolsa de copal, 8000.
    Bolsa,
    /// Tzontli: pluma, 400.
    Pluma,
    /// Pantli: bandera, 20.
    Bandera,
    /// Barra: 5.
    Barra,
    /// Punto: 1.
    Punto,
}

impl Glyph {
    pub fn value(self) -> u32 {
        match self {
            Glyph::Bolsa => 8000,
            Glyph::Pluma => 400,
            Glyph::Bandera => 20,
            Glyph::Barra => 5,
            Glyph::Punto => 1,
        }
    }
}

/// Descompone `n` en glifos, del mayor al menor. 0 no tiene glifo (lista vacía).
pub fn to_glyphs(n: u32) -> Vec<Glyph> {
    let mut out = Vec::new();
    let mut r = n;
    for g in [Glyph::Bolsa, Glyph::Pluma, Glyph::Bandera, Glyph::Barra, Glyph::Punto] {
        while r >= g.value() {
            out.push(g);
            r -= g.value();
        }
    }
    out
}

#[cfg(test)]
pub fn from_glyphs(g: &[Glyph]) -> u32 {
    g.iter().map(|x| x.value()).sum()
}

/// Ancho en unidades lógicas que ocupa el número dibujado con glifos.
pub fn glyphs_width(n: u32) -> f32 {
    let g = to_glyphs(n);
    if g.is_empty() {
        return 4.0;
    }
    let mut w = 0.0;
    let mut i = 0;
    while i < g.len() {
        match g[i] {
            Glyph::Punto => {
                // los puntos se agrupan en una fila
                let k = g[i..].iter().take_while(|x| **x == Glyph::Punto).count();
                w += k as f32 * 2.5;
                i += k;
            }
            Glyph::Barra => {
                // las barras se apilan
                let k = g[i..].iter().take_while(|x| **x == Glyph::Barra).count();
                w += 6.0;
                i += k;
            }
            _ => {
                w += 6.0;
                i += 1;
            }
        }
    }
    w
}

/// Dibuja `n` con glifos de códice; (x, y) es la esquina superior izquierda, alto ~7 unidades.
pub fn draw_glyphs(n: u32, x: f32, y: f32) {
    let g = to_glyphs(n);
    let (red, ocher, turq, black, bone) = (hex(ROJO), hex(OCRE), hex(TURQUESA), hex(NEGRO), hex(HUESO));
    if g.is_empty() {
        // cero: una concha
        draw_ellipse(x + 2.0, y + 4.0, 2.0, 1.5, 0.0, bone);
        draw_ellipse_lines(x + 2.0, y + 4.0, 2.0, 1.5, 0.0, 0.5, black);
        return;
    }
    let mut cx = x;
    let mut i = 0;
    while i < g.len() {
        match g[i] {
            Glyph::Bolsa => {
                draw_rectangle(cx, y + 2.0, 5.0, 5.0, ocher);
                px_rect(cx + 1.0, y + 0.5, 3.0, 1.5, black);
                px_rect(cx + 1.5, y + 4.0, 2.0, 1.0, red);
                cx += 6.0;
                i += 1;
            }
            Glyph::Pluma => {
                draw_triangle(vec2(cx + 2.5, y), vec2(cx, y + 6.0), vec2(cx + 5.0, y + 6.0), turq);
                px_rect(cx + 2.0, y + 2.0, 1.0, 5.0, bone);
                cx += 6.0;
                i += 1;
            }
            Glyph::Bandera => {
                px_rect(cx, y, 1.0, 7.0, black);
                draw_rectangle(cx + 1.0, y, 4.0, 3.0, red);
                px_rect(cx + 1.0, y + 1.0, 4.0, 0.5, bone);
                cx += 6.0;
                i += 1;
            }
            Glyph::Barra => {
                let k = g[i..].iter().take_while(|z| **z == Glyph::Barra).count();
                for b in 0..k {
                    let by = y + 6.0 - b as f32 * 2.0;
                    px_rect(cx, by - 1.0, 5.0, 1.5, turq);
                    px_rect(cx, by + 0.5, 5.0, 0.5, black);
                }
                cx += 6.0;
                i += k;
            }
            Glyph::Punto => {
                let k = g[i..].iter().take_while(|z| **z == Glyph::Punto).count();
                for d in 0..k {
                    draw_circle(cx + 1.0 + d as f32 * 2.5, y + 3.5, 1.0, ocher);
                }
                cx += k as f32 * 2.5;
                i += k;
            }
        }
    }
}

/// Marco de códice: fondo de negro de humo, borde rojo, filete ocre y grecas escalonadas turquesa en las esquinas.
pub fn frame(x: f32, y: f32, w: f32, h: f32, accent: Color) {
    let black = hex(NEGRO);
    draw_rectangle(x, y, w, h, Color::new(black.r, black.g, black.b, 0.94));
    let red = hex(ROJO);
    // banda roja exterior y filete ocre interior
    for (o, c, t) in [(0.0, red, 1.0), (1.5, accent, 0.5)] {
        px_rect(x + o, y + o, w - 2.0 * o, t, c);
        px_rect(x + o, y + h - o - t, w - 2.0 * o, t, c);
        px_rect(x + o, y + o, t, h - 2.0 * o, c);
        px_rect(x + w - o - t, y + o, t, h - 2.0 * o, c);
    }
    // greca escalonada (xicalcoliuhqui) en las cuatro esquinas
    let turq = hex(TURQUESA);
    for (cx, cy, sx, sy) in [(x, y, 1.0, 1.0), (x + w, y, -1.0, 1.0), (x, y + h, 1.0, -1.0), (x + w, y + h, -1.0, -1.0)] {
        for k in 0..3 {
            let s = k as f32;
            let px = if sx > 0.0 { cx + 2.5 + s } else { cx - 3.5 - s };
            let py = if sy > 0.0 { cy + 2.5 + (2.0 - s) } else { cy - 3.5 - (2.0 - s) };
            px_rect(px, py, 1.0, 1.0, turq);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vigesimal_numerals() {
        assert!(to_glyphs(0).is_empty());
        assert_eq!(to_glyphs(3), vec![Glyph::Punto; 3]);
        assert_eq!(to_glyphs(7), vec![Glyph::Barra, Glyph::Punto, Glyph::Punto]);
        assert_eq!(to_glyphs(19), vec![Glyph::Barra, Glyph::Barra, Glyph::Barra, Glyph::Punto, Glyph::Punto, Glyph::Punto, Glyph::Punto]);
        assert_eq!(to_glyphs(20), vec![Glyph::Bandera]);
        assert_eq!(to_glyphs(400), vec![Glyph::Pluma]);
        assert_eq!(to_glyphs(8000), vec![Glyph::Bolsa]);
        // 427 = 400 + 20 + 5 + 2
        assert_eq!(to_glyphs(427), vec![Glyph::Pluma, Glyph::Bandera, Glyph::Barra, Glyph::Punto, Glyph::Punto]);
    }

    #[test]
    fn round_trip_and_units_never_exceed_19() {
        for n in 0..20_000u32 {
            let g = to_glyphs(n);
            assert_eq!(from_glyphs(&g), n);
            let units: u32 = g.iter().filter(|x| matches!(x, Glyph::Barra | Glyph::Punto)).map(|x| x.value()).sum();
            assert!(units < 20, "{n}: las unidades pasan de 19");
            assert!(g.iter().filter(|x| **x == Glyph::Punto).count() < 5, "{n}: cinco puntos son una barra");
            assert!(glyphs_width(n) > 0.0);
        }
    }

    #[test]
    fn codex_palette_is_warm_not_sky_blue() {
        // ningún color base de la paleta es el azul cielo del esquema viejo
        for c in [ROJO, OCRE, TURQUESA, NEGRO, HUESO, AMATE] {
            let (r, g, b) = ((c >> 16) & 255, (c >> 8) & 255, c & 255);
            assert!(!(b > r + 40 && b > g), "{c:06x} es azul cielo");
        }
    }
}
