//! Utilidades de color y constantes de pantalla compartidas por todo el arte.
//! Los sprites viven en `sprites.rs`, el escenario en `scenery.rs` y el rasterizador en `canvas.rs`.

use macroquad::prelude::*;

/// Tamaño lógico de la pantalla (unidades de mundo/UI). Se renderiza al doble: 768x432.
pub const VW: f32 = 384.0;
pub const VH: f32 = 216.0;
/// Resolución real del render target (cada unidad lógica = 2 píxeles de arte).
pub const RW: u32 = 768;
pub const RH: u32 = 432;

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

/// Escala del render target a la ventana: entera si casi llena la ventana (píxeles parejos);
/// si la entera dejaría mucho borde negro (p. ej. 768x432 en 1280x720), fraccionaria (ticket 015).
pub fn fit_scale(sw: f32, sh: f32) -> f32 {
    let fit = (sw / RW as f32).min(sh / RH as f32);
    let whole = fit.floor();
    if whole >= 1.0 && whole / fit >= 0.8 {
        whole
    } else {
        fit
    }
}

#[cfg(test)]
mod fit_tests {
    use super::*;

    #[test]
    fn the_game_fills_the_window() {
        // ventana por defecto: la escala entera (1x) dejaría 40% de borde, se usa la fraccionaria
        assert!((fit_scale(1280.0, 720.0) - 1280.0 / RW as f32).abs() < 1e-4);
        // pantalla completa 1920x1080 (2.5x): se usa 2x, píxeles parejos
        assert_eq!(fit_scale(1920.0, 1080.0), 2.0);
        // 1536x864 es exactamente 2x
        assert_eq!(fit_scale(1536.0, 864.0), 2.0);
        // ventana más chica que el render target: se reduce
        assert!(fit_scale(640.0, 360.0) < 1.0);
    }
}
