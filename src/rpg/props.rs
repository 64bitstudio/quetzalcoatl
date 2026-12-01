//! Objetos de las zonas cenitales (ticket 031): árbol, estela y vasija, con el kit de estilo del rediseño.
//! Son sólidos en el tile de su base y se dibujan con y-sort junto a los personajes.

use macroquad::prelude::*;

use crate::art::{hash, hex, mix};
use crate::canvas::{bayer, Canvas, Ramp, Spr};
use crate::sprites::{pal, volume};

/// Árbol de la selva (ahuehuete): tronco grueso con raíces y copa de varios racimos de hojas. 64×80 de arte,
/// ancla en la base del tronco.
pub fn tree_canvas(variant: u32) -> (Canvas, Vec2) {
    let (w, h) = (64, 80);
    let mut cv = Canvas::new(w, h);
    let base = vec2(32.0, 74.0);
    let bark = Ramp::hex4(0x2a1a12, 0x4a3020, 0x6e4a30, 0x96704a);
    // raíces y tronco
    for dx in [-7.0, 6.0, -2.0] {
        cv.taper(base + vec2(dx * 0.4, -4.0), base + vec2(dx, 0.0), 2.4, 1.0, &bark);
    }
    cv.taper(base + vec2(0.0, -1.0), base + vec2(1.0, -26.0), 4.6, 3.4, &bark);
    cv.recolor(|x, y, c| if (x + y / 3) % 4 == 0 { mix(c, bark.d(), 0.6) } else { c });
    // copa: racimos de hojas con luz arriba a la izquierda
    let leaf = Ramp::hex4(0x0e2a1a, 0x1d4a2a, 0x2f6e38, 0x5a9a4a);
    let mut crown = Canvas::new(w, h);
    let blobs = [(0.0, -40.0, 17.0), (-12.0, -32.0, 12.0), (12.0, -33.0, 12.0), (-6.0, -50.0, 11.0), (8.0, -49.0, 11.0), (0.0, -27.0, 10.0)];
    for (k, (dx, dy, r)) in blobs.iter().enumerate() {
        let jitter = (hash(variant as i64, k as i64) % 5) as f32 - 2.0;
        crown.ellipse(base.x + dx + jitter, base.y + dy, *r, r * 0.82, leaf.m());
    }
    let c0 = base + vec2(-6.0, -46.0);
    crown.recolor(|x, y, _| {
        let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
        let light = 1.0 - ((p - c0).length() / 30.0).min(1.0);
        let clump = ((x as f32 * 0.55).sin() + (y as f32 * 0.7).cos()) * 0.12;
        let v = light * 0.8 + clump + bayer(x, y) * 0.22;
        leaf.0[if v > 0.72 { 3 } else if v > 0.45 { 2 } else if v > 0.2 { 1 } else { 0 }]
    });
    cv.blit(&crown, 0, 0, true);
    // flores rojas sueltas (colorín) en algunos árboles
    if variant.is_multiple_of(3) {
        for k in 0..6 {
            let hk = hash(variant as i64 * 7 + k, 11);
            let p = base + vec2((hk % 30) as f32 - 15.0, -30.0 - ((hk / 30) % 24) as f32);
            if crown.opaque(p.x as i32, p.y as i32) {
                cv.set(p.x as i32, p.y as i32, hex(0xd8343a));
                cv.set(p.x as i32 + 1, p.y as i32, hex(0xff6a4e));
            }
        }
    }
    cv.outline_lit();
    cv.rim(vec2(0.0, -1.0), hex(0xd8f0a0), 0.3);
    (cv, base)
}

/// Estela de piedra labrada con un glifo de día (calendario). 32×64, ancla en la base.
pub fn stela_canvas() -> (Canvas, Vec2) {
    let mut cv = Canvas::new(32, 64);
    let base = vec2(16.0, 60.0);
    let stone = Ramp::hex4(0x4a4038, 0x786a5a, 0xa69478, 0xd0c0a0);
    let mut s = Canvas::new(32, 64);
    s.poly(&[base + vec2(-8.0, 0.0), base + vec2(8.0, 0.0), base + vec2(7.0, -40.0), base + vec2(0.0, -46.0), base + vec2(-7.0, -40.0)], stone.m());
    volume(&mut s, base.x - 3.0, base.y - 24.0, 12.0, 30.0, &stone);
    cv.blit(&s, 0, 0, false);
    // glifo: marco cuadrado con un círculo y cuatro puntos (signo del día)
    let g = base + vec2(0.0, -28.0);
    for d in -5..=5 {
        for (x, y) in [(d, -5), (d, 5), (-5, d), (5, d)] {
            cv.set((g.x + x as f32) as i32, (g.y + y as f32) as i32, stone.d());
        }
    }
    cv.ellipse(g.x, g.y, 2.6, 2.6, stone.s());
    for (x, y) in [(-3, -3), (3, -3), (-3, 3), (3, 3)] {
        cv.set((g.x + x as f32) as i32, (g.y + y as f32) as i32, stone.d());
    }
    // líneas de texto glífico debajo
    for k in 0..3 {
        let y = base.y - 16.0 + k as f32 * 4.0;
        for x in -5..=5 {
            if (x + k) % 3 != 0 {
                cv.set((base.x + x as f32) as i32, y as i32, stone.s());
            }
        }
    }
    // base
    cv.poly(&[base + vec2(-9.0, -2.0), base + vec2(9.0, -2.0), base + vec2(9.0, 2.0), base + vec2(-9.0, 2.0)], stone.s());
    cv.outline_lit();
    cv.rim(vec2(0.0, -1.0), hex(0xf0e0b0), 0.3);
    (cv, base)
}

/// Vasija de barro con franjas rojas y negras. 32×32, ancla en la base.
pub fn pot_canvas() -> (Canvas, Vec2) {
    let pl = pal();
    let mut cv = Canvas::new(32, 32);
    let base = vec2(16.0, 29.0);
    let clay = Ramp::hex4(0x4a2010, 0x7a3a1e, 0xa85a2e, 0xd8884a);
    let mut s = Canvas::new(32, 32);
    s.ellipse(base.x, base.y - 9.0, 9.0, 9.0, clay.m());
    s.poly(&[base + vec2(-4.5, -20.0), base + vec2(4.5, -20.0), base + vec2(5.5, -16.0), base + vec2(-5.5, -16.0)], clay.m());
    volume(&mut s, base.x - 3.0, base.y - 12.0, 11.0, 11.0, &clay);
    cv.blit(&s, 0, 0, false);
    for (dy, c) in [(-12.0, pl.red.s()), (-11.0, hex(0x1a1010)), (-6.0, hex(0x1a1010))] {
        for x in -8..=8 {
            let p = vec2(base.x + x as f32, base.y + dy);
            if cv.opaque(p.x as i32, p.y as i32) {
                cv.set(p.x as i32, p.y as i32, c);
            }
        }
    }
    cv.ellipse(base.x, base.y - 20.0, 4.0, 1.2, hex(0x1a0c08));
    cv.outline_lit();
    cv.rim(vec2(0.0, -1.0), hex(0xffd0a0), 0.3);
    (cv, base)
}

/// Muñeco de práctica: poste de madera con cuerpo de paja atado y un escudo con diana. 32×48, ancla en la base.
pub fn dummy_canvas() -> (Canvas, Vec2) {
    let pl = pal();
    let mut cv = Canvas::new(32, 48);
    let base = vec2(16.0, 45.0);
    cv.taper(base, base + vec2(0.0, -30.0), 1.6, 1.4, &pl.wood);
    cv.taper(base + vec2(-10.0, -24.0), base + vec2(10.0, -24.0), 1.3, 1.3, &pl.wood);
    let straw = Ramp::hex4(0x6a4a1a, 0x9a7428, 0xc8a040, 0xeed27a);
    let mut b = Canvas::new(32, 48);
    b.ellipse(base.x, base.y - 21.0, 6.5, 9.0, straw.m());
    b.ellipse(base.x, base.y - 33.0, 4.5, 4.5, straw.m());
    volume(&mut b, base.x - 2.0, base.y - 26.0, 8.0, 14.0, &straw);
    b.recolor(|x, y, c| if (x * 2 + y) % 5 == 0 { mix(c, straw.d(), 0.5) } else { c });
    cv.blit(&b, 0, 0, true);
    // amarres rojos
    for dy in [-27.0, -15.0] {
        for x in -6..=6 {
            if b.opaque((base.x + x as f32) as i32, (base.y + dy) as i32) {
                cv.set((base.x + x as f32) as i32, (base.y + dy) as i32, pl.red.m());
            }
        }
    }
    // escudo con diana
    cv.ellipse_shaded(base.x + 1.0, base.y - 20.0, 4.0, 4.0, &pl.white);
    cv.ellipse(base.x + 1.0, base.y - 20.0, 2.4, 2.4, pl.red.m());
    cv.ellipse(base.x + 1.0, base.y - 20.0, 1.0, 1.0, pl.white.l());
    cv.outline_lit();
    cv.rim(vec2(0.0, -1.0), hex(0xfff0c0), 0.3);
    (cv, base)
}

/// Altar de Quetzalcóatl: basamento de piedra con cabeza de serpiente emplumada y un brasero de copal.
/// 32×48, ancla en la base. `lit`: encendido (ya se guardó aquí).
pub fn altar_canvas(lit: bool) -> (Canvas, Vec2) {
    let pl = pal();
    let mut cv = Canvas::new(32, 48);
    let base = vec2(16.0, 45.0);
    let stone = Ramp::hex4(0x3a3430, 0x6a5e52, 0x968672, 0xc4b296);
    let mut s = Canvas::new(32, 48);
    s.poly(&[base + vec2(-12.0, 0.0), base + vec2(12.0, 0.0), base + vec2(10.0, -10.0), base + vec2(-10.0, -10.0)], stone.m());
    s.poly(&[base + vec2(-8.0, -10.0), base + vec2(8.0, -10.0), base + vec2(7.0, -19.0), base + vec2(-7.0, -19.0)], stone.m());
    volume(&mut s, base.x - 4.0, base.y - 12.0, 14.0, 14.0, &stone);
    cv.blit(&s, 0, 0, false);
    // greca escalonada en el frente
    for x in -10i32..=10 {
        let k = (x + 10).rem_euclid(6);
        let y = base.y - 5.0 - if k < 3 { k as f32 } else { (5 - k) as f32 };
        cv.set((base.x + x as f32) as i32, y as i32, stone.d());
    }
    // cabeza de serpiente emplumada al frente del basamento
    let hd = base + vec2(0.0, -14.0);
    cv.ellipse_shaded(hd.x, hd.y, 4.5, 3.6, &Ramp::hex4(0x0b3a1e, 0x1a6a32, 0x2e9a44, 0x86e06a));
    cv.set(hd.x as i32 - 2, hd.y as i32 - 1, hex(0xffd23f));
    cv.set(hd.x as i32 + 2, hd.y as i32 - 1, hex(0xffd23f));
    cv.line(hd + vec2(-2.5, 2.0), hd + vec2(2.5, 2.0), pl.red.m());
    for k in 0..5 {
        let a = -2.6 + k as f32 * 0.32;
        crate::sprites::feather(&mut cv, hd + vec2(0.0, -2.5), a, 6.0, 0.5, 1.2, &Ramp::of(0x22c77a), &Ramp::of(0xd8343a), 0.25);
    }
    // brasero de copal arriba
    let br = base + vec2(0.0, -21.0);
    cv.ellipse_shaded(br.x, br.y, 5.0, 2.0, &pl.obsidian);
    if lit {
        let fire = Ramp::hex4(0xa02008, 0xff6a10, 0xffb020, 0xfff4a0);
        for (dx, h) in [(-2.0, 6.0), (0.0, 9.0), (2.0, 5.0)] {
            cv.taper(br + vec2(dx, -0.5), br + vec2(dx * 0.6, -h), 1.6, 0.3, &fire);
        }
    } else {
        cv.ellipse(br.x, br.y - 1.0, 3.0, 1.0, hex(0x3a2a22));
    }
    cv.outline_lit();
    cv.rim(vec2(0.0, -1.0), hex(0xfff0c0), 0.3);
    (cv, base)
}

pub struct Props {
    pub trees: Vec<Spr>,
    pub stela: Spr,
    pub pot: Spr,
    pub dummy: Spr,
    pub altar: Spr,
    pub altar_lit: Spr,
}

impl Props {
    pub fn new() -> Props {
        let spr = |(c, a): (Canvas, Vec2)| Spr::new(&c, a.x, a.y);
        Props { trees: (0..3).map(|v| spr(tree_canvas(v))).collect(), stela: spr(stela_canvas()), pot: spr(pot_canvas()), dummy: spr(dummy_canvas()), altar: spr(altar_canvas(false)), altar_lit: spr(altar_canvas(true)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn props_are_solid_shapes_anchored_at_their_base() {
        for (c, a) in [tree_canvas(0), tree_canvas(1), stela_canvas(), pot_canvas(), dummy_canvas(), altar_canvas(false), altar_canvas(true)] {
            assert!(c.data.iter().filter(|p| p.a > 0.5).count() > 200);
            // hay algo opaco a 2 px o menos del ancla (la base toca el suelo)
            let near = (-2..=2).any(|dy| (-3..=3).any(|dx| c.opaque(a.x as i32 + dx, a.y as i32 + dy)));
            assert!(near, "la base no toca el ancla");
        }
        assert_ne!(tree_canvas(0).0.data, tree_canvas(1).0.data, "los árboles varían");
    }
}
