//! Escenario a resolución doble: tiles con variantes, decoraciones y fondos por capas (parallax),
//! todo generado proceduralmente al arrancar.

use std::f32::consts::{PI, TAU};

use macroquad::prelude::*;

use crate::art::{hash, hex, mix, VH, VW};
use crate::canvas::{bayer, Canvas, Ramp, Spr};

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

pub(crate) fn fbm(x: f32, y: f32, s: i32, period: i32) -> f32 {
    (vnoise(x, y, s, period) * 0.55 + vnoise(x * 2.0, y * 2.0, s + 1, period * 2) * 0.3 + vnoise(x * 4.0, y * 4.0, s + 2, period * 4) * 0.15).clamp(0.0, 1.0)
}

pub(crate) fn pick(r: &Ramp, i: f32, x: i32, y: i32) -> Color {
    let i = i + bayer(x, y) * 0.18;
    r.0[if i > 0.78 { 3 } else if i > 0.5 { 2 } else if i > 0.24 { 1 } else { 0 }]
}

pub struct Layer {
    pub tex: Texture2D,
    pub factor: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub drift: f32,
}

pub struct Scenery {
    /// Probabilidad (de 100) de decoración por zona.
    pub deco_chance: Vec<u32>,
    /// Agua: [río, aguas oscuras].
    pub water: Vec<Spr>,
    pub top: Vec<Vec<Spr>>,
    /// Primer plano por zona (ticket 018).
    pub fg: Vec<Layer>,
    /// Fuentes del terreno horneado por zona (ticket 018).
    pub tile_src: Vec<crate::terrain::TileSrc>,
    pub fill: Vec<Vec<Spr>>,
    pub plat: Vec<Spr>,
    pub spike: Spr,
    pub deco: Vec<Vec<Spr>>,
    pub bg: Vec<Vec<Layer>>,
}

// ---------------------------------------------------------------- tiles

fn earth(cv: &mut Canvas, v: i32, y0: i32) {
    let soil = Ramp::hex4(0x24140c, 0x3e2416, 0x5a3820, 0x7a5030);
    for y in y0..cv.h {
        for x in 0..32 {
            let n = fbm(x as f32 / 8.0, (y + v * 40) as f32 / 5.0, 3, 4);
            cv.set(x, y, pick(&soil, n * 0.9 + 0.08, x, y));
        }
    }
    let stone = Ramp::of(0x8a8478);
    for k in 0..3 {
        let sx = 3.0 + h01(v, k, 5) * 26.0;
        let sy = y0 as f32 + 4.0 + h01(v, k, 6) * (cv.h - y0 - 8) as f32;
        let r = 1.6 + h01(v, k, 7) * 2.4;
        cv.ellipse_shaded(sx, sy, r * 1.3, r, &stone);
    }
    if v % 2 == 1 {
        let mut p = vec2(h01(v, 9, 1) * 32.0, y0 as f32);
        for _ in 0..30 {
            cv.fp(p, hex(0x2a1a10));
            p += vec2((p.y * 0.4).sin() * 0.8, 0.8);
        }
    }
}

fn selva_top(v: i32) -> Canvas {
    let mut cv = Canvas::new(32, 40);
    earth(&mut cv, v, 8);
    // pasto de códice: jade y turquesa, no el verde de siempre (ticket 012)
    let grass = Ramp::hex4(0x0e3a34, 0x1d6a5a, 0x2aa18a, 0x8ae0c8);
    for x in 0..32 {
        let depth = 6 + (h01(x, v, 11) * 4.0) as i32 + if x % 7 == 3 { 3 } else { 0 };
        for y in 8..8 + depth {
            let n = fbm(x as f32 / 5.0, y as f32 / 3.0, 12 + v, 6);
            let i = 0.85 - (y - 8) as f32 / depth as f32 * 0.6 + (n - 0.5) * 0.4;
            cv.set(x, y, pick(&grass, i, x, y));
        }
        cv.set(x, 8 + depth, grass.d());
    }
    for k in 0..26 {
        let x = (k as f32 * 1.25 + h01(k, v, 13) * 1.2) as i32;
        let h = 2 + (h01(k, v, 14) * 7.0) as i32;
        let lean = (h01(k, v, 15) - 0.5) * 2.0;
        for j in 0..h {
            let px = x + (lean * j as f32 / h as f32).round() as i32;
            let c = if j > h - 2 { grass.l() } else if j > h / 2 { grass.m() } else { grass.s() };
            cv.set(px, 8 + 1 - j, c);
        }
    }
    cv
}

pub(crate) fn bricks(cv: &mut Canvas, y0: i32, rows: i32, bh: i32, stone: &Ramp, seed: i32) {
    for r in 0..rows {
        let off = if r % 2 == 0 { 0 } else { 8 };
        let by = y0 + r * bh;
        for bx in [-8i32, 8, 24].iter().map(|b| b + off) {
            let tone = h01(bx.rem_euclid(32), by, seed);
            for ly in 0..bh {
                for lx in 0..16 {
                    let (x, y) = (bx + lx, by + ly);
                    if !(0..32).contains(&x) || y >= cv.h {
                        continue;
                    }
                    let c = if ly == bh - 1 || lx == 15 {
                        stone.d()
                    } else if ly == 0 || lx == 0 {
                        stone.l()
                    } else if ly == bh - 2 || lx == 14 {
                        stone.s()
                    } else {
                        let n = fbm(x as f32 / 4.0, y as f32 / 4.0, seed + 3, 8);
                        pick(stone, 0.3 + tone * 0.3 + (n - 0.5) * 0.55, x, y)
                    };
                    cv.set(x, y, c);
                }
            }
            if h01(bx.rem_euclid(32), by, seed + 9) > 0.7 {
                let mut p = vec2(bx as f32 + 4.0 + h01(bx, by, 2) * 8.0, by as f32 + 1.0);
                for _ in 0..bh - 2 {
                    if (0.0..32.0).contains(&p.x) {
                        cv.set(p.x as i32, p.y as i32, stone.d());
                    }
                    p += vec2((h01(p.y as i32, bx, 4) - 0.5) * 1.6, 1.0);
                }
            }
        }
    }
}

const FRET: [&str; 10] = [
    "................",
    ".#######.######.",
    ".#.....#.#......",
    ".#.###.#.#.####.",
    ".#.#.#.#.#.#..#.",
    ".#.#...#...#..#.",
    ".#.#########..#.",
    ".#............#.",
    ".##############.",
    "................",
];

fn templo_top(v: i32) -> Canvas {
    let stone = Ramp::of(0xb8a07a);
    let mut cv = Canvas::new(32, 40);
    bricks(&mut cv, 22, 2, 9, &stone, 20 + v);
    // cornisa
    let cap = Ramp::of(0xe0cca0);
    let mut c = Canvas::new(32, 40);
    c.rect(0, 8, 32, 4, cap.m());
    c.bevel(&cap);
    cv.blit(&c, 0, 0, false);
    // friso rojo con greca en relieve
    let red = Ramp::of(0xa83a2a);
    let relief = Ramp::of(0xe0c890);
    for y in 12..22 {
        for x in 0..32 {
            let raised = FRET[(y - 12) as usize].as_bytes()[(x % 16) as usize] == b'#';
            let c = if raised {
                let up = y > 12 && FRET[(y - 13) as usize].as_bytes()[(x % 16) as usize] == b'#';
                let left = FRET[(y - 12) as usize].as_bytes()[((x + 15) % 16) as usize] == b'#';
                if !up || !left {
                    relief.l()
                } else {
                    relief.m()
                }
            } else {
                let below_raised = y > 12 && FRET[(y - 13) as usize].as_bytes()[(x % 16) as usize] == b'#';
                if below_raised {
                    red.d()
                } else {
                    pick(&red, 0.5 + (fbm(x as f32 / 3.0, y as f32 / 3.0, 31, 10) - 0.5) * 0.6, x, y)
                }
            };
            cv.set(x, y, c);
        }
    }
    cv
}

fn mict_top(v: i32) -> Canvas {
    let stone = Ramp::hex4(0x120a1a, 0x1e1230, 0x2e1c46, 0x48305e);
    let mut cv = Canvas::new(32, 40);
    bricks(&mut cv, 8, 4, 8, &stone, 40 + v);
    let moss = Ramp::hex4(0x4a1040, 0x8a2a6a, 0xc04a8a, 0xff8ad0);
    for x in 0..32 {
        let d = 2 + (h01(x, v, 41) * 4.0) as i32 + if x % 9 == 4 { 4 } else { 0 };
        for y in 8..8 + d {
            cv.set(x, y, pick(&moss, 0.9 - (y - 8) as f32 / d as f32 * 0.7, x, y));
        }
    }
    // hongos luminosos
    for k in 0..2 {
        let x = 4.0 + h01(v, k, 43) * 24.0;
        cv.rect(x as i32, 5, 1, 4, hex(0xd8d0e0));
        cv.ellipse_shaded(x + 0.5, 5.0, 2.6, 1.6, &Ramp::hex4(0x2a6a8a, 0x4aa8c8, 0x7ae0f0, 0xe0ffff));
    }
    cv
}

fn arena_top(v: i32) -> Canvas {
    let mut cv = Canvas::new(32, 40);
    obsidian(&mut cv, 8, v);
    let gold = Ramp::hex4(0x6a3a0c, 0xb07a1a, 0xe8b430, 0xfff28a);
    let mut g = Canvas::new(32, 40);
    for x in 0..32 {
        let step = if (x / 4) % 2 == 0 { 0 } else { 2 };
        g.rect(x, 8 + step, 1, 6 - step, gold.m());
    }
    g.bevel(&gold);
    cv.blit(&g, 0, 0, false);
    cv
}

pub(crate) fn obsidian(cv: &mut Canvas, y0: i32, v: i32) {
    let ob = Ramp::hex4(0x07060c, 0x110e1a, 0x1c1828, 0x4a4468);
    for y in y0..cv.h {
        for x in 0..32 {
            let diag = ((x + y * 2 + v * 5) % 23) as f32;
            let gloss = if diag < 1.0 { 0.9 } else if diag < 2.5 { 0.6 } else { 0.0 };
            let n = fbm(x as f32 / 6.0, y as f32 / 6.0, 60 + v, 5);
            cv.set(x, y, pick(&ob, (n * 0.55 + gloss).min(1.0), x, y));
        }
    }
    if v == 2 {
        for x in 0..32 {
            cv.set(x, y0 + 14 + ((x as f32 * 0.4).sin() * 2.0) as i32, hex(0xb07a1a));
        }
    }
}

fn fill(zone: usize, v: i32) -> Canvas {
    let mut cv = Canvas::new(32, 32);
    match zone {
        0 => earth(&mut cv, v + 7, 0),
        1 => {
            bricks(&mut cv, 0, 4, 8, &Ramp::of(0xb0986e), 50 + v);
            if v == 2 {
                // bloque con glifo solar tallado
                let st = Ramp::of(0xb0986e);
                let mut g = Canvas::new(32, 32);
                g.ellipse(16.0, 16.0, 9.0, 9.0, st.m());
                g.ellipse(16.0, 16.0, 6.0, 6.0, st.s());
                g.ellipse(16.0, 16.0, 3.5, 3.5, st.l());
                for k in 0..8 {
                    let a = k as f32 * TAU / 8.0;
                    g.set((16.0 + a.cos() * 10.5) as i32, (16.0 + a.sin() * 10.5) as i32, st.d());
                }
                g.bevel(&st);
                cv.blit(&g, 0, 0, true);
            }
        }
        2 => {
            let stone = Ramp::hex4(0x120a1a, 0x1e1230, 0x2e1c46, 0x48305e);
            bricks(&mut cv, 0, 4, 8, &stone, 70 + v);
            if v == 2 {
                // cráneo tallado (tzompantli)
                let bone = Ramp::hex4(0x3a3040, 0x5a5068, 0x7a7088, 0xa098b0);
                cv.ellipse_shaded(16.0, 14.0, 6.0, 5.5, &bone);
                cv.ellipse_shaded(16.0, 19.0, 3.8, 2.4, &bone);
                for ex in [13.5, 18.5] {
                    cv.ellipse(ex, 14.5, 1.6, 1.8, hex(0x0a0610));
                }
                cv.set(16, 17, hex(0x0a0610));
            }
        }
        _ => obsidian(&mut cv, 0, v),
    }
    cv
}

fn platform(zone: usize) -> Canvas {
    let mut cv = Canvas::new(32, 26);
    match zone {
        0 => {
            let wood = Ramp::hex4(0x3a200e, 0x5e3618, 0x8a5a2b, 0xb8864a);
            let mut p = Canvas::new(32, 26);
            for y in 0..9 {
                for x in 0..32 {
                    let c = if y == 0 {
                        wood.l()
                    } else if y == 8 {
                        wood.d()
                    } else if x % 11 == 0 {
                        wood.s()
                    } else {
                        pick(&wood, 0.5 + ((y as f32 * 1.7 + (x as f32 * 0.15).sin()).sin()) * 0.25, x, y)
                    };
                    p.set(x, y, c);
                }
            }
            for x in [5, 26] {
                p.rect(x, 0, 2, 9, hex(0xc8a868));
                p.rect(x, 3, 2, 1, hex(0x8a6a38));
            }
            cv.blit(&p, 0, 0, false);
            let vine = Ramp::of(0x3a8a3a);
            for (k, x) in [3.0, 13.0, 21.0, 29.0].iter().enumerate() {
                let len = 6.0 + (k % 3) as f32 * 5.0;
                let mut prev = vec2(*x, 8.0);
                for i in 1..=(len as i32) {
                    let q = vec2(x + (i as f32 * 0.6).sin() * 0.8, 8.0 + i as f32);
                    cv.line(prev, q, vine.m());
                    if i % 3 == 0 {
                        cv.ellipse_shaded(q.x + 1.0, q.y, 1.2, 0.8, &vine);
                    }
                    prev = q;
                }
            }
        }
        1 => {
            let st = Ramp::of(0xd0b88a);
            cv.rect(0, 0, 32, 9, st.m());
            cv.bevel(&st);
            for x in (2..30).step_by(4) {
                cv.set(x, 4, st.d());
                cv.set(x + 1, 4, st.d());
            }
        }
        2 => {
            let st = Ramp::hex4(0x120a1a, 0x24163a, 0x3a2656, 0x5a3e7e);
            cv.rect(0, 0, 32, 8, st.m());
            cv.bevel(&st);
            let bone = Ramp::of(0xd8d0c0);
            for x in [4.0, 12.0, 20.0, 28.0] {
                cv.ellipse_shaded(x, 10.0, 2.6, 2.4, &bone);
                cv.set(x as i32 - 1, 10, hex(0x140a10));
                cv.set(x as i32 + 1, 10, hex(0x140a10));
            }
        }
        _ => {
            let ob = Ramp::hex4(0x07060c, 0x15121e, 0x2a2438, 0x5a5078);
            cv.rect(0, 0, 32, 8, ob.m());
            cv.bevel(&ob);
            cv.rect(0, 0, 32, 1, hex(0xf2c94c));
            cv.rect(0, 7, 32, 1, hex(0xb07a1a));
        }
    }
    cv
}

fn spikes() -> Canvas {
    let ob = Ramp::hex4(0x07060c, 0x1a1626, 0x3a3250, 0xb8b0e0);
    let mut cv = Canvas::new(32, 32);
    for (k, (x, h)) in [(3.0, 14.0), (9.0, 22.0), (15.0, 17.0), (21.0, 24.0), (27.0, 15.0)].iter().enumerate() {
        let mut s = Canvas::new(32, 32);
        s.poly(&[vec2(x - 3.2, 32.0), vec2(x + 0.3, 32.0 - h), vec2(x + 3.4, 32.0)], ob.m());
        s.bevel(&ob);
        s.line_on(vec2(x - 0.5, 31.0), vec2(*x, 33.0 - h), ob.l());
        let _ = k;
        cv.blit(&s, 0, 0, true);
    }
    cv.rect(0, 29, 32, 3, hex(0x1a1426));
    cv
}

// ---------------------------------------------------------------- decoraciones

fn leaf(cv: &mut Canvas, base: Vec2, theta: f32, len: f32, droop: f32, w: f32, r: &Ramp) {
    let steps = (len * 1.4) as i32;
    let mut prev = base;
    let mut pw = 0.4;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let p = base + vec2(theta.cos(), theta.sin()) * len * t + vec2(0.0, droop * t * t);
        let wd = w * (PI * t).sin().powf(0.7) + 0.3;
        cv.taper(prev, p, pw, wd, r);
        prev = p;
        pw = wd;
    }
}

fn deco_selva(i: usize) -> Canvas {
    let mut cv = Canvas::new(40, 32);
    let b = vec2(20.0, 31.0);
    let g = Ramp::hex4(0x0e3018, 0x1f5a2a, 0x3f9a4a, 0x8ad86a);
    match i {
        0 => {
            for k in 0..7 {
                let th = -PI / 2.0 + (k as f32 - 3.0) * 0.38;
                leaf(&mut cv, b, th, 12.0 + (k % 2) as f32 * 4.0, 7.0, 2.0, &g);
            }
        }
        1 => {
            for k in 0..6 {
                let th = -PI / 2.0 + (k as f32 - 2.5) * 0.45;
                leaf(&mut cv, b, th, 9.0, 3.0, 1.8, &Ramp::of(0x3a8a3a));
            }
            cv.ellipse_shaded(20.0, 27.0, 2.6, 2.2, &Ramp::of(0xd8343a));
            cv.ellipse(20.0, 26.0, 1.0, 1.0, hex(0xffd23f));
        }
        2 => {
            for k in 0..4 {
                let x = 13.0 + k as f32 * 4.5;
                let h = 6.0 + (k % 3) as f32 * 3.0;
                cv.line(vec2(x, 31.0), vec2(x + 0.5, 31.0 - h), g.s());
                let c = [0xff5a8a, 0xffd23f, 0xff8a1f, 0xd8343a][k];
                cv.ellipse_shaded(x + 0.5, 31.0 - h, 2.0, 1.8, &Ramp::of(c));
                cv.set((x + 0.5) as i32, (31.0 - h) as i32, hex(0xfff4c0));
            }
            leaf(&mut cv, b, -2.6, 8.0, 2.0, 1.5, &g);
            leaf(&mut cv, b, -0.5, 8.0, 2.0, 1.5, &g);
        }
        _ => {
            // ídolo de piedra
            let st = Ramp::of(0x8a8478);
            let mut s = Canvas::new(40, 32);
            s.rect(14, 12, 12, 19, st.m());
            s.bevel(&st);
            s.rect(16, 16, 3, 2, st.d());
            s.rect(21, 16, 3, 2, st.d());
            s.rect(17, 22, 6, 1, st.d());
            cv.blit(&s, 0, 0, false);
            for x in [14, 15, 25] {
                for y in 20..31 {
                    if h01(x, y, 5) > 0.5 {
                        cv.set(x, y, g.m());
                    }
                }
            }
        }
    }
    cv.outline();
    cv
}

fn deco_templo(i: usize) -> Canvas {
    let mut cv = Canvas::new(40, 40);
    let st = Ramp::of(0xb8a07a);
    match i {
        0 => {
            // cabeza de serpiente emplumada (Templo de Quetzalcóatl, Teotihuacan)
            for k in 0..9 {
                let a = PI * 0.55 + k as f32 * 0.25;
                let p = vec2(16.0, 24.0) + vec2(a.cos(), a.sin()) * 9.0;
                leaf(&mut cv, vec2(16.0, 24.0), a, 12.0, 0.0, 2.4, &st.dim(0.92));
                let _ = p;
            }
            let mut h = Canvas::new(40, 40);
            h.poly(&[vec2(10.0, 18.0), vec2(20.0, 14.0), vec2(34.0, 20.0), vec2(36.0, 26.0), vec2(30.0, 30.0), vec2(22.0, 32.0), vec2(12.0, 31.0)], st.m());
            h.bevel(&st);
            h.line_on(vec2(22.0, 26.0), vec2(36.0, 26.0), st.d());
            h.ellipse(25.0, 20.5, 2.0, 1.6, st.d());
            h.set(25, 20, hex(0x3ec9a0));
            for x in [29, 32] {
                h.line(vec2(x as f32, 26.0), vec2(x as f32, 29.0), hex(0xf0e8d0));
            }
            cv.blit(&h, 0, 0, true);
            cv.rect(10, 32, 22, 8, st.s());
        }
        1 => {
            // brasero
            let mut b = Canvas::new(40, 40);
            b.poly(&[vec2(12.0, 22.0), vec2(28.0, 22.0), vec2(25.0, 30.0), vec2(15.0, 30.0)], st.m());
            b.rect(17, 30, 6, 10, st.m());
            b.rect(13, 38, 14, 2, st.m());
            b.bevel(&st);
            b.rect(14, 21, 12, 2, hex(0x3a2418));
            cv.blit(&b, 0, 0, false);
        }
        _ => {
            // estandarte de papel amate
            cv.rect(19, 4, 2, 36, hex(0x5e3618));
            let mut f = Canvas::new(40, 40);
            f.poly(&[vec2(21.0, 6.0), vec2(33.0, 7.0), vec2(31.0, 22.0), vec2(27.0, 19.0), vec2(22.0, 23.0)], hex(0xe8dcc0));
            f.bevel(&Ramp::of(0xe8dcc0));
            f.ellipse(27.0, 13.0, 2.5, 2.5, hex(0xa83a2a));
            cv.blit(&f, 0, 0, true);
            cv.ellipse_shaded(20.0, 4.0, 2.0, 2.0, &Ramp::of(0x22c77a));
        }
    }
    cv.outline();
    cv
}

fn deco_mict(i: usize) -> Canvas {
    let mut cv = Canvas::new(40, 32);
    let bone = Ramp::of(0xd8d0c0);
    match i {
        0 => {
            // cempasúchil
            for k in 0..4 {
                let x = 12.0 + k as f32 * 5.0;
                let h = 7.0 + (k % 2) as f32 * 5.0;
                cv.line(vec2(x, 31.0), vec2(x, 31.0 - h), hex(0x2e5a2a));
                let fl = Ramp::hex4(0xa04008, 0xe07a10, 0xff9a10, 0xffd860);
                for p in 0..6 {
                    let a = p as f32 * TAU / 6.0;
                    cv.ellipse_shaded(x + a.cos() * 1.6, 31.0 - h + a.sin() * 1.4, 1.6, 1.6, &fl);
                }
                cv.ellipse(x, 31.0 - h, 1.0, 1.0, hex(0xffe080));
            }
        }
        1 => {
            // montón de cráneos
            for (x, y) in [(14.0, 27.0), (22.0, 27.0), (18.0, 21.0), (27.0, 28.0)] {
                cv.ellipse_shaded(x, y, 4.0, 3.6, &bone);
                for ex in [-1.5, 1.5] {
                    cv.ellipse(x + ex, y + 0.3, 1.0, 1.2, hex(0x140a10));
                }
                cv.set(x as i32, y as i32 + 2, hex(0x140a10));
            }
        }
        _ => {
            // veladoras
            for (x, h) in [(14.0, 8.0), (19.0, 12.0), (24.0, 6.0), (28.0, 9.0)] {
                let mut c = Canvas::new(40, 32);
                c.rect(x as i32, 31 - h as i32, 3, h as i32, hex(0xf0e8d0));
                c.bevel(&Ramp::of(0xf0e8d0));
                cv.blit(&c, 0, 0, false);
                cv.set(x as i32 + 1, 30 - h as i32, hex(0x2a1a10));
            }
        }
    }
    cv.outline();
    cv
}

fn deco_arena(i: usize) -> Canvas {
    let mut cv = Canvas::new(40, 40);
    let ob = Ramp::hex4(0x07060c, 0x1a1626, 0x3a3250, 0xb8b0e0);
    if i.is_multiple_of(2) {
        for (x, h) in [(16.0, 18.0), (22.0, 26.0), (27.0, 14.0)] {
            let mut s = Canvas::new(40, 40);
            s.poly(&[vec2(x - 3.0, 40.0), vec2(x, 40.0 - h), vec2(x + 3.0, 40.0)], ob.m());
            s.bevel(&ob);
            cv.blit(&s, 0, 0, true);
        }
    } else {
        let gold = Ramp::hex4(0x6a3a0c, 0xb07a1a, 0xe8b430, 0xfff28a);
        let mut b = Canvas::new(40, 40);
        b.poly(&[vec2(11.0, 24.0), vec2(29.0, 24.0), vec2(26.0, 31.0), vec2(14.0, 31.0)], gold.m());
        b.rect(18, 31, 4, 9, ob.m());
        b.bevel(&gold);
        cv.blit(&b, 0, 0, false);
    }
    cv.outline();
    cv
}

// ---------------------------------------------------------------- fondos

pub(crate) fn sky(cv: &mut Canvas, stops: &[(f32, u32)]) {
    for y in 0..cv.h {
        let t = y as f32 / cv.h as f32;
        let mut k = 0;
        while k + 1 < stops.len() - 1 && t > stops[k + 1].0 {
            k += 1;
        }
        let (t0, c0) = stops[k];
        let (t1, c1) = stops[k + 1];
        let f = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
        for x in 0..cv.w {
            // bandas con dithering: degradado en escalones al estilo pixel art
            let q = ((f + bayer(x, y) * 0.12) * 6.0).floor().clamp(0.0, 6.0) / 6.0;
            cv.set(x, y, mix(hex(c0), hex(c1), q));
        }
    }
}

fn cloud(cv: &mut Canvas, cx: f32, cy: f32, w: f32, r: &Ramp) {
    let n = (w / 10.0) as i32 + 2;
    for k in 0..n {
        let f = k as f32 / (n - 1) as f32;
        let x = cx - w / 2.0 + f * w;
        let rr = (w * 0.22) * (PI * f).sin().max(0.35);
        cv.ellipse_shaded(x, cy - rr * 0.3, rr * 1.2, rr, r);
    }
    for x in (cx - w / 2.0) as i32..=(cx + w / 2.0) as i32 {
        cv.set_on(x, cy as i32 + 1, r.s());
    }
}

/// Cordillera con ladera iluminada a la izquierda, sombra a la derecha y nieve opcional.
#[allow(clippy::too_many_arguments)]
pub(crate) fn mountain(cv: &mut Canvas, px: f32, py: f32, half: f32, base: f32, lit: Color, dark: Color, snow: Option<f32>, seed: i32) {
    for x in (px - half) as i32..=(px + half) as i32 {
        let d = (x as f32 - px) / half;
        let jag = (fbm(x as f32 / 14.0, 0.5, seed, 1000) - 0.5) * 18.0 * (1.0 - d.abs());
        let top = py + d.abs().powf(0.9) * (base - py) + jag;
        for y in top.max(0.0) as i32..base as i32 {
            let streak = fbm(x as f32 / 3.0, y as f32 / 18.0, seed + 5, 1000);
            let side = if (x as f32) < px + jag * 0.3 { 1.0 } else { 0.0 };
            let i = side * 0.65 + streak * 0.35 + bayer(x, y) * 0.1;
            let mut c = mix(dark, lit, if i > 0.62 { 1.0 } else if i > 0.38 { 0.55 } else { 0.0 });
            if let Some(sl) = snow {
                let edge = py + (base - py) * sl + (fbm(x as f32 / 5.0, 1.0, seed + 9, 1000) - 0.5) * 14.0;
                if (y as f32) < edge {
                    c = mix(hex(0xb8c8e0), hex(0xf4f8ff), if side > 0.5 { 1.0 } else { 0.3 });
                }
            }
            cv.set(x, y, c);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn pyramid(cv: &mut Canvas, cx: f32, base: f32, w: f32, tiers: i32, th: f32, lit: Color, dark: Color, rim: Option<Color>) {
    let inset = w / (tiers as f32 * 2.0 + 3.0);
    for s in 0..tiers {
        let ww = w - 2.0 * inset * s as f32;
        let y1 = base - s as f32 * th;
        let y0 = y1 - th;
        for y in y0 as i32..y1 as i32 {
            let slope = (y1 - y as f32) / th * 2.0;
            let l = cx - ww / 2.0 + slope;
            let r = cx + ww / 2.0 - slope;
            for x in l as i32..=r as i32 {
                let lit_side = (x as f32) < cx;
                let mut c = if lit_side { lit } else { dark };
                if (y as f32) < y0 + 1.5 {
                    c = mix(c, lit, 0.5);
                }
                if let Some(rc) = rim {
                    if x == l as i32 {
                        c = rc;
                    }
                }
                cv.set(x, y, c);
            }
        }
    }
    // escalinata y templo superior
    let top = base - tiers as f32 * th;
    for y in top as i32..base as i32 {
        for x in (cx - 5.0) as i32..=(cx + 5.0) as i32 {
            let c = if (y % 3) == 0 { dark } else { mix(lit, dark, 0.4) };
            cv.set(x, y, c);
        }
    }
    let tw = (w - 2.0 * inset * tiers as f32) * 0.6;
    cv.rect((cx - tw / 2.0) as i32, (top - 14.0) as i32, tw as i32, 14, dark);
    cv.rect((cx - tw / 2.0) as i32, (top - 14.0) as i32, (tw / 2.0) as i32, 14, lit);
    cv.rect((cx - tw / 2.0 - 2.0) as i32, (top - 18.0) as i32, (tw + 4.0) as i32, 4, mix(hex(0xa83a2a), dark, 0.4));
    cv.rect((cx - 3.0) as i32, (top - 8.0) as i32, 6, 8, mix(dark, hex(0x000000), 0.5));
}

fn tree(cv: &mut Canvas, x: f32, base: f32, h: f32, leaf_r: &Ramp, trunk: &Ramp, seed: i32) {
    cv.taper(vec2(x, base), vec2(x + 2.0, base - h), 4.0, 2.5, trunk);
    let top = vec2(x + 2.0, base - h);
    for k in 0..7 {
        let a = h01(k, seed, 1) * TAU;
        let d = h01(k, seed, 2) * 16.0;
        let r = 10.0 + h01(k, seed, 3) * 9.0;
        let c = top + vec2(a.cos() * d * 1.4, a.sin() * d * 0.7 - 6.0);
        cv.ellipse_shaded(c.x, c.y, r * 1.2, r, leaf_r);
    }
    // textura de hojas
    let (x0, x1) = ((top.x - 50.0) as i32, (top.x + 50.0) as i32);
    for y in (top.y - 40.0) as i32..(top.y + 30.0) as i32 {
        for xx in x0..x1 {
            if h01(xx, y, seed + 7) > 0.86 {
                let c = cv.get(xx, y);
                if c.a > 0.5 {
                    cv.set(xx, y, Color::new(c.r * 0.72, c.g * 0.75, c.b * 0.8, 1.0));
                    cv.set(xx, y - 1, Color::new((c.r * 1.2).min(1.0), (c.g * 1.18).min(1.0), c.b, 1.0));
                }
            }
        }
    }
}

fn palm(cv: &mut Canvas, x: f32, base: f32, h: f32, lr: &Ramp, trunk: &Ramp) {
    let top = vec2(x + 8.0, base - h);
    let mut prev = vec2(x, base);
    for i in 1..=10 {
        let t = i as f32 / 10.0;
        let p = vec2(x + 8.0 * t * t, base - h * t);
        cv.taper(prev, p, 2.6, 2.2, trunk);
        prev = p;
    }
    for k in 0..8 {
        let th = -PI + k as f32 * PI / 7.0 + 0.1;
        leaf(cv, top, th, 22.0, 9.0, 3.0, lr);
    }
}

pub(crate) fn layer(cv: Canvas, factor: f32, y: f32, drift: f32) -> Layer {
    Layer { tex: cv.to_texture(), factor, y, w: cv.w as f32 / 2.0, h: cv.h as f32 / 2.0, drift }
}

fn bg_selva() -> Vec<Layer> {
    let mut s = Canvas::new(640, 360);
    // atardecer dramático de Tamoanchan (moodboard 6, ticket 021): violeta arriba, brasa en el horizonte
    sky(&mut s, &[(0.0, 0x1a0a2a), (0.3, 0x4a1a3e), (0.55, 0x9a3a3e), (0.78, 0xe0784a), (1.0, 0xf4b070)]);
    for k in 0..40 {
        let (x, y) = (h01(k, 1, 36) * 640.0, h01(k, 2, 36) * 110.0);
        s.set(x as i32, y as i32, Color::new(1.0, 0.9, 0.95, 0.3 + h01(k, 3, 36) * 0.5));
    }
    s.ellipse(470.0, 118.0, 52.0, 52.0, Color::new(1.0, 0.6, 0.35, 0.16));
    s.ellipse(470.0, 118.0, 38.0, 38.0, Color::new(1.0, 0.7, 0.45, 0.26));
    s.ellipse_shaded(470.0, 118.0, 26.0, 26.0, &Ramp::hex4(0xff8a4a, 0xffa860, 0xffc880, 0xffe8b0));
    let mut cl = Canvas::wrapped(640, 200);
    let cr = Ramp::hex4(0x9a5a3a, 0xd89a6a, 0xf0d0a0, 0xfff0d0);
    for (x, y, w) in [(80.0, 60.0, 120.0), (300.0, 40.0, 90.0), (420.0, 110.0, 150.0), (590.0, 70.0, 100.0)] {
        cloud(&mut cl, x, y, w, &cr);
    }
    let mut m = Canvas::wrapped(640, 220);
    let haze = hex(0xe8b88a);
    mountain(&mut m, 200.0, 40.0, 210.0, 220.0, mix(hex(0xa8604a), haze, 0.3), mix(hex(0x6a3a3a), haze, 0.3), Some(0.28), 3);
    mountain(&mut m, 500.0, 90.0, 240.0, 220.0, mix(hex(0xb8704e), haze, 0.35), mix(hex(0x7a4440), haze, 0.35), Some(0.22), 7);
    for k in 0..9 {
        let f = k as f32;
        let a = 0.55 - f * 0.05;
        m.ellipse(203.0 + f * f * 0.9, 34.0 - f * 4.5, 4.0 + f * 1.6, 3.0 + f * 0.9, Color::new(0.82, 0.84, 0.9, a));
        m.ellipse(201.0 + f * f * 0.9, 33.0 - f * 4.5, 2.5 + f, 2.0 + f * 0.5, Color::new(0.95, 0.95, 0.98, a));
    }
    let mut p = Canvas::wrapped(640, 180);
    for x in 0..640 {
        let top = 110.0 + (fbm(x as f32 / 60.0, 0.0, 21, 640 / 60) - 0.5) * 50.0;
        for y in top as i32..180 {
            p.set(x, y, mix(hex(0x2a8a7a), hex(0x1a5a52), ((y as f32 - top) / 40.0).min(1.0)));
        }
    }
    // la gran pirámide con el santuario encendido y una menor (moodboard 6)
    pyramid(&mut p, 150.0, 140.0, 190.0, 7, 15.0, hex(0x8a5a5a), hex(0x4a2a3a), Some(hex(0xffa060)));
    p.rect(144, 26, 12, 9, hex(0x3a1a24));
    p.rect(147, 28, 6, 7, hex(0xffd080));
    p.ellipse(150.0, 30.0, 14.0, 8.0, Color::new(1.0, 0.7, 0.3, 0.25));
    pyramid(&mut p, 450.0, 140.0, 110.0, 4, 13.0, hex(0x7a5a5e), hex(0x4a2a3a), Some(hex(0xffa060)));
    let mut j = Canvas::wrapped(640, 200);
    // follaje turquesa-jade de códice
    let lr = Ramp::hex4(0x0c2a2a, 0x135048, 0x1e7a68, 0x3aa890);
    let tr = Ramp::of(0x5a2a1a);
    for k in 0..9 {
        let x = k as f32 * 71.0 + h01(k, 1, 33) * 30.0;
        if k % 3 == 1 {
            palm(&mut j, x, 200.0, 110.0 + h01(k, 2, 33) * 40.0, &lr, &tr);
        } else {
            tree(&mut j, x, 200.0, 70.0 + h01(k, 3, 33) * 50.0, &lr, &tr, k);
        }
    }
    let mut f = Canvas::wrapped(640, 90);
    let fr = Ramp::hex4(0x061414, 0x0a2424, 0x123a36, 0x1e5a50);
    for k in 0..22 {
        let x = k as f32 * 30.0 + h01(k, 4, 34) * 14.0;
        for l in 0..5 {
            leaf(&mut f, vec2(x, 92.0), -PI / 2.0 + (l as f32 - 2.0) * 0.5, 30.0 + h01(k, l, 35) * 20.0, 14.0, 4.0, &fr);
        }
    }
    vec![
        layer(s, 0.0, 0.0, 0.0),
        layer(cl, 0.03, 0.0, 3.0),
        layer(m, 0.06, VH - 110.0 - 20.0, 0.0),
        layer(p, 0.18, VH - 90.0 - 10.0, 0.0),
        layer(j, 0.4, VH - 100.0, 0.0),
        layer(f, 0.65, VH - 45.0, 0.0),
    ]
}

fn bg_templo() -> Vec<Layer> {
    let mut s = Canvas::new(640, 360);
    sky(&mut s, &[(0.0, 0x1a0e3a), (0.3, 0x4a1e5a), (0.55, 0xb04a5a), (0.75, 0xf08a4a), (1.0, 0xffc070)]);
    s.ellipse(180.0, 270.0, 90.0, 90.0, Color::new(1.0, 0.75, 0.4, 0.2));
    s.ellipse_shaded(180.0, 270.0, 56.0, 56.0, &Ramp::hex4(0xff8a3a, 0xffa050, 0xffc070, 0xfff0b0));
    for k in 0..5 {
        let y = 252 + k * 8;
        s.rect(110, y, 140, 2, Color::new(0.75, 0.35, 0.35, 0.55));
    }
    let mut cl = Canvas::wrapped(640, 200);
    let cr = Ramp::hex4(0x5a2a5a, 0x9a4a6a, 0xe08a7a, 0xffc8a0);
    for (x, y, w) in [(60.0, 70.0, 160.0), (330.0, 50.0, 120.0), (520.0, 90.0, 180.0)] {
        for k in 0..3 {
            cl.ellipse_shaded(x + k as f32 * w / 3.0, y, w / 3.0, 6.0, &cr);
        }
    }
    let mut m = Canvas::wrapped(640, 220);
    mountain(&mut m, 120.0, 90.0, 200.0, 220.0, hex(0x5a2a4a), hex(0x3a1a3a), None, 41);
    mountain(&mut m, 470.0, 110.0, 230.0, 220.0, hex(0x5a2a4a), hex(0x3a1a3a), None, 43);
    pyramid(&mut m, 260.0, 220.0, 300.0, 5, 30.0, hex(0x8a4a4a), hex(0x4a2240), Some(hex(0xffa060)));
    pyramid(&mut m, 540.0, 220.0, 170.0, 4, 26.0, hex(0x7a4048), hex(0x42203c), Some(hex(0xffa060)));
    let mut c = Canvas::wrapped(640, 220);
    let dark = hex(0x2e1430);
    let rim = hex(0xff9a5a);
    for k in 0..4 {
        let x = k as f32 * 160.0 + 30.0;
        let h = 110.0 + h01(k, 1, 50) * 60.0;
        c.rect(x as i32, (220.0 - h) as i32, 26, h as i32, dark);
        c.rect(x as i32, (220.0 - h) as i32, 2, h as i32, rim);
        c.rect(x as i32 - 6, (220.0 - h) as i32, 38, 8, mix(dark, rim, 0.25));
        // cabeza de serpiente que sobresale del talud-tablero
        let hy = 220.0 - h + 30.0;
        c.poly(&[vec2(x + 26.0, hy), vec2(x + 48.0, hy + 6.0), vec2(x + 46.0, hy + 16.0), vec2(x + 26.0, hy + 18.0)], dark);
        c.line(vec2(x + 26.0, hy), vec2(x + 48.0, hy + 6.0), rim);
        c.set((x + 40.0) as i32, (hy + 6.0) as i32, hex(0xffd23f));
    }
    vec![
        layer(s, 0.0, 0.0, 0.0),
        layer(cl, 0.03, 0.0, 2.0),
        layer(m, 0.1, VH - 110.0 - 15.0, 0.0),
        layer(c, 0.35, VH - 110.0, 0.0),
    ]
}

fn bg_mict() -> Vec<Layer> {
    let mut s = Canvas::new(640, 360);
    sky(&mut s, &[(0.0, 0x05030c), (0.4, 0x140828), (0.75, 0x2a0e3a), (1.0, 0x4a1040)]);
    for y in 0..360 {
        for x in 0..640 {
            let n = fbm(x as f32 / 70.0, y as f32 / 40.0, 77, 1000);
            if n > 0.62 {
                s.set(x, y, Color::new(0.45, 0.15, 0.55, (n - 0.62) * 0.9));
            }
            if h01(x, y, 78) > 0.9993 {
                s.set(x, y, hex(0xc8fff0));
            }
        }
    }
    let mut st = Canvas::wrapped(640, 140);
    let rock = Ramp::hex4(0x05030a, 0x0c0616, 0x160c26, 0x3a1a4a);
    for k in 0..20 {
        let x = k as f32 * 32.0 + h01(k, 1, 80) * 16.0;
        let len = 30.0 + h01(k, 2, 80) * 100.0;
        st.taper(vec2(x, 0.0), vec2(x + 2.0, len), 10.0 + h01(k, 3, 80) * 8.0, 1.0, &rock);
    }
    let mut m = Canvas::wrapped(640, 200);
    mountain(&mut m, 160.0, 60.0, 220.0, 200.0, hex(0x3a1a4a), hex(0x140a22), None, 81);
    mountain(&mut m, 480.0, 80.0, 220.0, 200.0, hex(0x3a1a4a), hex(0x140a22), None, 83);
    // río de las almas
    for y in 170..186 {
        for x in 0..640 {
            let n = fbm(x as f32 / 20.0, y as f32 / 3.0, 85, 32);
            let c = if n > 0.6 { hex(0x7ae0f0) } else if n > 0.45 { hex(0x3a8aa8) } else { hex(0x1a3a5a) };
            m.set(x, y, c);
        }
    }
    let mut t = Canvas::wrapped(640, 200);
    let wood = hex(0x1a0c20);
    let rim = hex(0xc04a8a);
    for k in 0..3 {
        let x = k as f32 * 213.0 + 40.0;
        // tzompantli: estructura con filas de cráneos
        for px in [x, x + 90.0] {
            t.rect(px as i32, 60, 6, 140, wood);
            t.rect(px as i32, 60, 1, 140, rim);
        }
        for r in 0..4 {
            let y = 80.0 + r as f32 * 26.0;
            t.rect(x as i32, y as i32, 96, 3, wood);
            for s in 0..8 {
                let sx = x + 8.0 + s as f32 * 11.0;
                t.ellipse(sx, y + 7.0, 4.2, 4.0, hex(0x5a4a68));
                t.ellipse(sx - 1.0, y + 6.0, 3.0, 2.8, hex(0x8a7a98));
                t.rect(sx as i32 - 2, y as i32 + 6, 1, 2, hex(0x0a0610));
                t.rect(sx as i32 + 1, y as i32 + 6, 1, 2, hex(0x0a0610));
            }
        }
        // árbol muerto
        let bx = x + 150.0;
        let mut stack = vec![(vec2(bx, 200.0), -PI / 2.0, 46.0, 4.0, 0)];
        while let Some((p, a, l, w, d)) = stack.pop() {
            let q = p + vec2(a.cos(), a.sin()) * l;
            t.taper(p, q, w, w * 0.65, &Ramp::hex4(0x0a0610, 0x140a1e, 0x1e1028, 0x4a1a4a));
            if d < 4 {
                stack.push((q, a - 0.5, l * 0.68, w * 0.65, d + 1));
                stack.push((q, a + 0.45, l * 0.7, w * 0.65, d + 1));
            }
        }
    }
    vec![
        layer(s, 0.0, 0.0, 0.0),
        layer(st, 0.15, 0.0, 0.0),
        layer(m, 0.12, VH - 100.0 - 5.0, 0.0),
        layer(t, 0.4, VH - 100.0, 0.0),
    ]
}

fn bg_arena() -> Vec<Layer> {
    let mut s = Canvas::new(640, 360);
    sky(&mut s, &[(0.0, 0x0a0406), (0.4, 0x2a080a), (0.75, 0x6a1410), (1.0, 0xb03a10)]);
    let mut sp = Canvas::wrapped(640, 240);
    let ob = Ramp::hex4(0x030205, 0x0a0810, 0x16121e, 0x4a4060);
    for k in 0..14 {
        let x = k as f32 * 46.0 + h01(k, 1, 90) * 20.0;
        let h = 80.0 + h01(k, 2, 90) * 140.0;
        let w = 10.0 + h01(k, 3, 90) * 14.0;
        let mut c = Canvas::wrapped(640, 240);
        c.poly(&[vec2(x - w, 240.0), vec2(x - 2.0, 240.0 - h), vec2(x + 3.0, 240.0 - h + 10.0), vec2(x + w, 240.0)], ob.m());
        c.recolor(|px, py, _| {
            let side = (px as f32) < x;
            let streak = ((px + py) % 17) < 2;
            if streak && side {
                ob.l()
            } else if side {
                ob.s()
            } else {
                ob.d()
            }
        });
        sp.blit(&c, 0, 0, false);
    }
    for y in 200..240 {
        for x in 0..640 {
            let f = (y - 200) as f32 / 40.0;
            if !sp.opaque(x, y) || f > 0.6 {
                sp.set(x, y, Color::new(1.0, 0.35, 0.05, f * 0.7));
            }
        }
    }
    vec![layer(s, 0.0, 0.0, 0.0), layer(sp, 0.25, VH - 120.0, 0.0)]
}

impl Scenery {
    pub fn new() -> Scenery {
        use crate::terrain::{ramp_from, Hang, Style, TileSrc};
        let mut top = Vec::new();
        let mut fills = Vec::new();
        let mut tile_src = Vec::new();
        let mut fg: Vec<Layer> = [(0x0a1a0c, 3u8), (0x140c08, 0), (0x0c0614, 1), (0x1a1008, 0)]
            .iter()
            .enumerate()
            .map(|(z, (c, k))| layer(crate::biomes::foreground(hex(*c), *k, 600 + z as i32), 1.3, VH - 30.0, 0.0))
            .collect();
        for z in 0..4 {
            let top_cv: Vec<Canvas> = (0..3)
                .map(|v| match z {
                    0 => selva_top(v),
                    1 => templo_top(v),
                    2 => mict_top(v),
                    _ => arena_top(v),
                })
                .collect();
            let fill_cv: Vec<Canvas> = (0..3).map(|v| fill(z, v)).collect();
            top.push(top_cv.iter().map(|cv| Spr::new(cv, 0.0, 8.0)).collect());
            fills.push(fill_cv.iter().map(|cv| Spr::new(cv, 0.0, 0.0)).collect());
            let (style, hang, accent) = match z {
                0 => (Style::Natural, Hang::Raices, 0x9be07a),
                1 => (Style::Labrada, Hang::Roca, 0xffd23f),
                2 => (Style::Natural, Hang::Huesos, 0xb08aff),
                _ => (Style::Natural, Hang::Roca, 0xf0c070),
            };
            tile_src.push(TileSrc { ramp: ramp_from(&fill_cv[0]), special: fill_cv[2].clone(), tops: top_cv, style, hang, accent: hex(accent) });
        }
        let deco = vec![
            (0..4).map(|i| Spr::new(&deco_selva(i), 20.0, 32.0)).collect(),
            (0..3).map(|i| Spr::new(&deco_templo(i), 20.0, 40.0)).collect(),
            (0..3).map(|i| Spr::new(&deco_mict(i), 20.0, 32.0)).collect(),
            (0..2).map(|i| Spr::new(&deco_arena(i), 20.0, 40.0)).collect(),
        ];
        let mut deco = deco;
        let mut plat: Vec<Spr> = (0..4).map(|z| Spr::new(&platform(z), 0.0, 0.0)).collect();
        let mut bg = vec![bg_selva(), bg_templo(), bg_mict(), bg_arena()];
        let mut deco_chance = vec![45, 22, 38, 18];
        // zonas 4..=12: los 9 biomas del Mictlán (ticket 009)
        for li in 0..crate::biomes::BIOMES.len() {
            let a = crate::biomes::art(li);
            let (style, hang, accent) = crate::biomes::terrain_style(li);
            fg.push(layer(crate::biomes::foreground_for(li), 1.3, VH - 30.0, 0.0));
            tile_src.push(crate::terrain::TileSrc { ramp: crate::terrain::ramp_from(&a.fills[0]), special: a.fills[2].clone(), tops: a.tops.clone(), style, hang, accent });
            top.push(a.tops.iter().map(|c| Spr::new(c, 0.0, 8.0)).collect());
            fills.push(a.fills.iter().map(|c| Spr::new(c, 0.0, 0.0)).collect());
            plat.push(Spr::new(&a.plat, 0.0, 0.0));
            deco.push(a.decos.iter().map(|c| Spr::new(c, 20.0, 32.0)).collect());
            bg.push(a.bg);
            deco_chance.push(crate::biomes::BIOMES[li].deco_chance);
        }
        Scenery {
            fg,
            tile_src,
            deco_chance,
            water: [1, 7, 0].iter().map(|li| Spr::new(&crate::biomes::water_tile(*li), 0.0, 0.0)).collect(),
            top,
            fill: fills,
            plat,
            spike: Spr::new(&spikes(), 0.0, 0.0),
            deco,
            bg,
        }
    }

    /// Dibuja las capas de fondo de una zona en coordenadas de pantalla lógicas (320x180).
    pub fn draw_bg(&self, zone: usize, cam_x: f32, time: f32, alpha: f32) {
        let tint = Color::new(1.0, 1.0, 1.0, alpha);
        for l in &self.bg[zone] {
            let off = cam_x * l.factor + time * l.drift;
            if l.factor == 0.0 && l.drift == 0.0 {
                draw_texture_ex(&l.tex, 0.0, l.y, tint, DrawTextureParams { dest_size: Some(static_size(l)), ..Default::default() });
                continue;
            }
            let start = -(off.rem_euclid(l.w));
            let mut x = (start * 2.0).round() / 2.0;
            while x < VW {
                draw_texture_ex(&l.tex, x, l.y, tint, DrawTextureParams { dest_size: Some(vec2(l.w, l.h)), ..Default::default() });
                x += l.w;
            }
        }
    }
}

impl Scenery {
    /// Dibuja el primer plano de la zona (coordenadas de pantalla).
    pub fn draw_fg(&self, zone: usize, cam_x: f32) {
        let Some(l) = self.fg.get(zone) else { return };
        let off = cam_x * l.factor;
        let mut x = (-(off.rem_euclid(l.w)) * 2.0).round() / 2.0;
        while x < VW {
            draw_texture_ex(&l.tex, x, l.y, WHITE, DrawTextureParams { dest_size: Some(vec2(l.w, l.h)), ..Default::default() });
            x += l.w;
        }
    }
}

/// Las capas fijas (cielo) se pintaron para 320x180: se estiran a la vista para que no quede hueco.
pub fn static_size(l: &Layer) -> Vec2 {
    vec2(l.w.max(VW), if l.y <= 0.0 { l.h.max(VH) } else { l.h })
}

/// Elige variante determinista por tile.
pub fn variant(tx: i32, ty: i32, n: usize) -> usize {
    (hash(tx as i64 * 31, ty as i64 * 17 + 5) % n as u32) as usize
}
