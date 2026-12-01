//! Ruido de valor suave para texturas procedurales (lo usa el terreno 3/4 del RPG). El resto del escenario por capas
//! era del juego de plataformas (etiqueta `v-plataformas`).

use crate::art::hash;

pub(crate) fn h01(x: i32, y: i32, s: i32) -> f32 {
    hash(x as i64 + s as i64 * 1013, y as i64 - s as i64 * 7919) as f32 / u32::MAX as f32
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Ruido de valor suave, periódico en x cada `period` celdas.
fn vnoise(x: f32, y: f32, s: i32, period: i32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (smooth(x - xi as f32), smooth(y - yi as f32));
    let g = |ix: i32, iy: i32| h01(ix.rem_euclid(period.max(1)), iy, s);
    let a = g(xi, yi) + (g(xi + 1, yi) - g(xi, yi)) * fx;
    let b = g(xi, yi + 1) + (g(xi + 1, yi + 1) - g(xi, yi + 1)) * fx;
    a + (b - a) * fy
}

/// Ruido fractal (tres octavas) en 0..1.
pub(crate) fn fbm(x: f32, y: f32, s: i32, period: i32) -> f32 {
    (vnoise(x, y, s, period) * 0.55 + vnoise(x * 2.0, y * 2.0, s + 1, period * 2) * 0.3 + vnoise(x * 4.0, y * 4.0, s + 2, period * 4) * 0.15).clamp(0.0, 1.0)
}
