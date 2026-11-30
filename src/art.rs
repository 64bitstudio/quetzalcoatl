//! Utilidades de color y constantes de pantalla compartidas por todo el arte.
//! Los sprites viven en `sprites.rs`, el escenario en `scenery.rs` y el rasterizador en `canvas.rs`.

use macroquad::prelude::*;

/// Tamaño lógico de la pantalla (unidades de mundo/UI). Se renderiza al doble: 640x360.
pub const VW: f32 = 320.0;
pub const VH: f32 = 180.0;
/// Resolución real del render target (cada unidad lógica = 2 píxeles de arte).
pub const RW: u32 = 640;
pub const RH: u32 = 360;

pub fn hex(c: u32) -> Color {
    Color::from_rgba(((c >> 16) & 255) as u8, ((c >> 8) & 255) as u8, (c & 255) as u8, 255)
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, c.a * a)
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

pub fn hash(a: i64, b: i64) -> u32 {
    let mut h = (a as u32).wrapping_mul(374_761_393) ^ (b as u32).wrapping_mul(668_265_263) ^ 0x9e37_79b9;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

/// Rectángulo alineado a la rejilla de medio píxel lógico (= 1 píxel real).
pub fn px_rect(x: f32, y: f32, w: f32, h: f32, c: Color) {
    let s = |v: f32| (v * 2.0).round() / 2.0;
    draw_rectangle(s(x), s(y), w, h, c);
}
