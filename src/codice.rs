//! Identidad visual de códice (ticket 012, HU-12 de `docs/definiciones/roguelite-mictlan.md`): la paleta base
//! de los códices (rojo, ocre, turquesa, negro de humo, blanco hueso y amate), los marcos de la interfaz con greca
//! escalonada y los numerales vigesimales (opcionales en lugar de los arábigos).
//!
//! **Numerales:** sistema vigesimal de los códices del centro de México: bolsa de copal (*xiquipilli*) = 8000,
//! pluma o cabello (*tzontli*) = 400, bandera (*pantli*) = 20. Las unidades (1–19) se escriben con **barras de 5
//! y puntos**, como pide el criterio del ticket (las fuentes mexicas suelen usar solo puntos; ver PENDIENTES).

use macroquad::prelude::*;

use crate::art::{hex, px_rect, with_alpha};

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

/// Cráneo de 5×4 unidades en (x, y) (esquina superior izquierda), para las esquinas de los marcos.
pub fn skull(x: f32, y: f32) {
    let bone = hex(HUESO);
    let dark = hex(NEGRO);
    px_rect(x + 0.5, y, 4.0, 3.0, bone);
    px_rect(x, y + 0.5, 5.0, 2.0, bone);
    px_rect(x + 1.0, y + 3.0, 3.0, 1.0, bone);
    px_rect(x + 1.0, y + 1.0, 1.0, 1.0, dark);
    px_rect(x + 3.0, y + 1.0, 1.0, 1.0, dark);
    px_rect(x + 2.0, y + 2.0, 1.0, 0.5, dark);
    px_rect(x + 1.5, y + 3.5, 0.5, 0.5, dark);
    px_rect(x + 3.0, y + 3.5, 0.5, 0.5, dark);
}

/// Greca escalonada continua (xicalcoliuhqui) en una banda horizontal de 3 unidades de alto.
pub fn greca_band(x: f32, y: f32, w: f32, c: Color) {
    // módulo de 6 unidades: escalón que sube y gancho que baja
    let pattern: [(f32, f32, f32, f32); 5] = [(0.0, 2.0, 1.0, 1.0), (1.0, 1.0, 1.0, 1.0), (2.0, 0.0, 2.0, 1.0), (3.0, 1.0, 1.0, 1.0), (4.0, 2.0, 1.0, 1.0)];
    let mut m = x;
    while m + 6.0 <= x + w {
        for (dx, dy, pw, ph) in pattern {
            px_rect(m + dx, y + dy, pw, ph, c);
        }
        m += 6.0;
    }
}

/// Marco ornamental del rediseño (ticket 025, moodboard): el marco de códice más una greca continua
/// arriba y abajo y cráneos en las esquinas.
pub fn ornate_frame(x: f32, y: f32, w: f32, h: f32, accent: Color) {
    frame(x, y, w, h, accent);
    if w >= 40.0 {
        let gw = ((w - 20.0) / 6.0).floor() * 6.0;
        let gx = x + (w - gw) / 2.0;
        // en los paneles altos (menús) la greca de arriba chocaría con el título del panel
        if h <= 140.0 {
            greca_band(gx, y + 3.0, gw, with_alpha(accent, 0.75));
        }
        if h >= 30.0 {
            greca_band(gx, y + h - 6.0, gw, with_alpha(accent, 0.75));
        }
    }
    for (cx, cy) in [(x - 1.5, y - 1.5), (x + w - 3.5, y - 1.5), (x - 1.5, y + h - 2.5), (x + w - 3.5, y + h - 2.5)] {
        skull(cx, cy);
    }
}

/// Contraste WCAG entre dos colores opacos (1 a 21).
#[cfg(test)]
pub fn contrast(a: Color, b: Color) -> f32 {
    let lin = |c: f32| if c <= 0.039_28 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    let lum = |c: Color| 0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b);
    let (la, lb) = (lum(a), lum(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Color de un velo semitransparente sobre un fondo.
#[cfg(test)]
pub fn over(top: Color, alpha: f32, bg: Color) -> Color {
    Color::new(top.r * alpha + bg.r * (1.0 - alpha), top.g * alpha + bg.g * (1.0 - alpha), top.b * alpha + bg.b * (1.0 - alpha), 1.0)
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
