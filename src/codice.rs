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
pub const TURQUESA: u32 = 0x2aa18a;
pub const NEGRO: u32 = 0x1a1410;
pub const HUESO: u32 = 0xf0e4c8;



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

