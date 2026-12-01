//! Sprites del juego "esculpidos" con el rasterizador (`canvas.rs`) a resolución doble.
//! El personaje se arma por partes (piernas, torso, brazos, cabeza, casco, penacho, capa, arma)
//! a partir de poses con ángulos de articulación, así cada pieza de equipo cambia su aspecto
//! y las animaciones salen del esqueleto.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use macroquad::prelude::*;

use crate::art::{hex, mix};
use crate::canvas::{dir, polar, shade, Canvas, Ramp, Spr};
use crate::items::{Equip, Set, Slot, SETS, SLOTS};

// ---------------------------------------------------------------- paletas

pub struct Pal {
    pub skin: Ramp,
    pub hair: Ramp,
    pub gold: Ramp,
    pub jade: Ramp,
    pub red: Ramp,
    pub white: Ramp,
    pub sandal: Ramp,
    pub wood: Ramp,
    pub obsidian: Ramp,
    pub bone: Ramp,
}

pub fn pal() -> Pal {
    Pal {
        skin: Ramp::hex4(0x5a3020, 0x94563a, 0xc4844e, 0xe6ae74),
        hair: Ramp::hex4(0x0c080e, 0x18121a, 0x2a2028, 0x46383e),
        gold: Ramp::hex4(0x6a3a0c, 0xb07a1a, 0xe8b430, 0xfff28a),
        jade: Ramp::hex4(0x0b3e32, 0x1d7a62, 0x3ec9a0, 0xa8f4d8),
        red: Ramp::hex4(0x40101a, 0x7a1a1e, 0xb8322e, 0xec6a4e),
        white: Ramp::hex4(0x7a7890, 0xb8b8c8, 0xe6e6ee, 0xffffff),
        sandal: Ramp::hex4(0x2a1408, 0x4a2a14, 0x6e4422, 0x9a6a3a),
        wood: Ramp::hex4(0x3a200e, 0x5e3618, 0x8a5a2b, 0xb8864a),
        obsidian: Ramp::hex4(0x07060c, 0x1a1626, 0x3a3250, 0xb8b0e0),
        bone: Ramp::hex4(0x5e5048, 0xa0927c, 0xded4ba, 0xfffaf0),
    }
}

#[derive(Clone)]
pub(crate) struct HeadPal {
    pub(crate) hood: Ramp,
    pub(crate) plume: Ramp,
    pub(crate) tip: Ramp,
    pub(crate) eye: Color,
}

pub(crate) fn head_pal(s: Set) -> HeadPal {
    match s {
        Set::Quetzal => HeadPal {
            hood: Ramp::hex4(0x0b3a1e, 0x1a6a32, 0x2e9a44, 0x86e06a),
            plume: Ramp::hex4(0x05402a, 0x0f7a4a, 0x22c77a, 0x9affc8),
            tip: Ramp::of(0xd8343a),
            eye: hex(0xffd23f),
        },
        Set::Viento => HeadPal {
            hood: Ramp::hex4(0x6a4a24, 0xa8844a, 0xd8b070, 0xf6e2b0),
            plume: Ramp::hex4(0x8a8aa0, 0xc8d0dc, 0xf0f4fa, 0xffffff),
            tip: Ramp::of(0x3a80c8),
            eye: hex(0x1a1010),
        },
        Set::Fuego => HeadPal {
            hood: Ramp::hex4(0x3a0a08, 0x8a2410, 0xd84a1c, 0xff9a40),
            plume: Ramp::hex4(0xa02008, 0xff6a10, 0xffb020, 0xfff4a0),
            tip: Ramp::hex4(0xffb020, 0xffd860, 0xfff4a0, 0xffffff),
            eye: hex(0xfff060),
        },
        Set::Jade => HeadPal {
            hood: Ramp::hex4(0x05261e, 0x0d4a3a, 0x17705a, 0x3ec9a0),
            plume: Ramp::hex4(0x8a8aa0, 0xc8d0dc, 0xf0f4fa, 0xffffff),
            tip: Ramp::of(0x3ec9a0),
            eye: hex(0xd8343a),
        },
    }
}

pub(crate) fn suit_ramp(s: Set) -> Ramp {
    match s {
        Set::Quetzal => Ramp::of(0x3a9a4a),
        Set::Viento => Ramp::of(0xa8bcd4),
        Set::Fuego => Ramp::of(0xb8481c),
        Set::Jade => Ramp::of(0x2e8a72),
    }
}

fn mul(c: Color, k: f32) -> Color {
    Color::new((c.r * k).min(1.0), (c.g * k).min(1.0), (c.b * k).min(1.0), c.a)
}

/// Escamas en relieve sobre lo que ya está pintado en el lienzo.
pub(crate) fn scales(cv: &mut Canvas, top: i32, cw: i32, ch: i32) {
    cv.recolor(|x, y, c| {
        let row = (y - top).div_euclid(ch);
        let ly = (y - top).rem_euclid(ch);
        let off = if row % 2 == 0 { 0 } else { cw / 2 };
        let lx = (x + off).rem_euclid(cw);
        if (ly == ch - 1 && lx > 0 && lx < cw - 1) || (ly == ch - 2 && (lx == 0 || lx == cw - 1)) {
            mul(c, 0.7)
        } else if ly == 0 && lx == 1 {
            mul(c, 1.14)
        } else {
            c
        }
    });
}

/// Sombrea una forma ya rellena como si fuera un volumen elipsoidal centrado en (cx, cy).
pub(crate) fn volume(cv: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, r: &Ramp) {
    cv.recolor(|x, y, _| {
        let dx = ((x as f32 + 0.5 - cx) / rx).clamp(-0.98, 0.98);
        let dy = ((y as f32 + 0.5 - cy) / ry).clamp(-0.98, 0.98);
        let d2 = (dx * dx + dy * dy).min(0.97);
        shade(r, vec3(dx, dy, (1.0 - d2).sqrt()), x, y)
    });
}

/// Pluma: raquis + vexilo afinado, con punta de otro color.
#[allow(clippy::too_many_arguments)]
pub(crate) fn feather(cv: &mut Canvas, base: Vec2, theta: f32, len: f32, droop: f32, w: f32, body: &Ramp, tip: &Ramp, tip_frac: f32) {
    let steps = (len * 1.5).max(4.0) as i32;
    let mut prev = base;
    let mut pw = 0.5;
    let mut pts = Vec::with_capacity(steps as usize);
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let p = base + polar(theta) * len * t + vec2(0.0, droop * t * t);
        let wd = w * (PI * t).sin().max(0.0).powf(0.6) + 0.45;
        let r = if t > 1.0 - tip_frac { tip } else { body };
        cv.taper(prev, p, pw, wd, r);
        pts.push(p);
        prev = p;
        pw = wd;
    }
    for (i, p) in pts.iter().enumerate() {
        let t = (i + 1) as f32 / steps as f32;
        if t < 0.85 {
            cv.set_on(p.x.floor() as i32, p.y.floor() as i32, body.l());
        }
    }
}

// ---------------------------------------------------------------- pose

#[derive(Clone, Copy)]
pub struct P {
    pub bob: f32,
    pub breath: f32,
    pub lean: f32,
    pub lb: (f32, f32),
    pub lf: (f32, f32),
    pub ab: (f32, f32),
    pub af: (f32, f32),
    pub wang: f32,
    pub wpush: f32,
    pub cape: f32,
    pub plume: f32,
    pub t: f32,
}

impl Default for P {
    fn default() -> Self {
        P {
            bob: 0.0,
            breath: 0.0,
            lean: 0.0,
            lb: (-0.1, 0.15),
            lf: (0.12, 0.15),
            ab: (0.15, 0.3),
            af: (0.45, 1.35),
            wang: -1.25,
            wpush: 0.0,
            cape: 0.2,
            plume: 0.0,
            t: 0.0,
        }
    }
}

// ---------------------------------------------------------------- partes del cuerpo

fn leg(cv: &mut Canvas, pl: &Pal, hip: Vec2, a: f32, bend: f32, k: f32, skin: &Ramp) {
    let knee = hip + dir(a) * 9.5 * k;
    let ank = knee + dir(a - bend) * 9.0 * k;
    cv.taper(hip, knee, 2.8 * k, 2.2 * k, skin);
    cv.taper(knee, ank, 2.2 * k, 1.6 * k, skin);
    let d = (ank - knee).normalize_or_zero();
    let perp = vec2(-d.y, d.x);
    // cintas de la sandalia
    for i in 0..3 {
        let q = knee.lerp(ank, 0.45 + i as f32 * 0.17);
        cv.line_on(q - perp * 2.5 * k, q + perp * 2.5 * k + d * k, pl.sandal.s());
    }
    let c = knee.lerp(ank, 0.9);
    cv.capsule(c - perp * 1.7 * k, c + perp * 1.7 * k, 0.8 * k, &pl.gold);
    cv.taper(ank + vec2(-1.3, 0.6) * k, ank + vec2(3.4, 1.1) * k, 1.4 * k, 1.1 * k, &pl.sandal);
}

#[allow(clippy::too_many_arguments)]
fn arm(cv: &mut Canvas, pl: &Pal, sh: Vec2, a: f32, bend: f32, k: f32, skin: &Ramp, band: &Ramp, cuff: &Ramp) -> Vec2 {
    let el = sh + dir(a) * 6.5 * k;
    let wr = el + dir(a + bend) * 6.0 * k;
    cv.taper(sh, el, 2.5 * k, 1.9 * k, skin);
    cv.taper(el, wr, 1.9 * k, 1.5 * k, skin);
    let d1 = (el - sh).normalize_or_zero();
    let p1 = vec2(-d1.y, d1.x);
    let q = sh.lerp(el, 0.45);
    cv.capsule(q - p1 * 2.1 * k, q + p1 * 2.1 * k, 0.75 * k, band);
    let d2 = (wr - el).normalize_or_zero();
    let p2 = vec2(-d2.y, d2.x);
    let q2 = el.lerp(wr, 0.82);
    cv.capsule(q2 - p2 * 1.7 * k, q2 + p2 * 1.7 * k, 0.8 * k, cuff);
    let hand = wr + dir(a + bend) * 1.2 * k;
    cv.ellipse_shaded(hand.x, hand.y, 1.9 * k, 1.9 * k, skin);
    let _ = pl;
    hand
}

fn torso(cv: &mut Canvas, pl: &Pal, hip: Vec2, sh: Vec2, suit: &Ramp) {
    let mut t = Canvas::new(cv.w, cv.h);
    t.ellipse_shaded(sh.x - 0.2, sh.y + 4.2, 6.3, 5.6, suit);
    let mid = hip.lerp(sh, 0.4);
    t.ellipse_shaded(mid.x, mid.y, 4.8, 5.6, suit);
    scales(&mut t, sh.y as i32, 4, 3);
    cv.blit(&t, 0, 0, true);
    // cinturón con piedras de jade
    for x in (hip.x - 5.0) as i32..=(hip.x + 5.0) as i32 {
        for (k, c) in [pl.gold.l(), pl.gold.m(), pl.gold.s()].iter().enumerate() {
            cv.set(x, hip.y as i32 - 2 + k as i32, *c);
        }
    }
    for dx in [-3.0, 1.5] {
        cv.ellipse_shaded(hip.x + dx, hip.y - 0.5, 1.2, 1.2, &pl.jade);
    }
    // collar de cuentas de jade
    for i in 0..6 {
        let f = i as f32 / 5.0;
        let p = vec2(sh.x - 3.5 + f * 7.0, sh.y + 1.6 + (f - 0.5).powi(2) * -4.0 + 1.0);
        cv.ellipse_shaded(p.x, p.y, 0.9, 0.9, &pl.jade);
    }
    // pectoral del viento (caracol cortado)
    let pc = vec2(sh.x + 2.0, sh.y + 5.2);
    cv.ellipse_shaded(pc.x, pc.y, 2.7, 2.7, &pl.white);
    for i in 0..10 {
        let a = i as f32 * 0.65;
        let r = 0.4 + i as f32 * 0.18;
        cv.fp(pc + vec2(a.cos() * r, a.sin() * r), pl.white.s());
    }
}

fn loincloth(cv: &mut Canvas, pl: &Pal, hip: Vec2, sway: f32, front: bool) {
    let mut t = Canvas::new(cv.w, cv.h);
    if front {
        t.poly(
            &[hip + vec2(-4.8, 0.6), hip + vec2(4.8, 0.6), hip + vec2(4.8, 3.2), hip + vec2(-4.8, 3.2)],
            pl.red.m(),
        );
        t.poly(
            &[hip + vec2(1.0, 2.0), hip + vec2(5.0, 2.0), hip + vec2(4.6 + sway, 10.0), hip + vec2(1.4 + sway, 10.4)],
            pl.red.m(),
        );
        t.bevel(&pl.red);
        let y = (hip.y + 9.6) as i32;
        for x in (hip.x + 1.4 + sway) as i32..=(hip.x + 4.6 + sway) as i32 {
            t.set_on(x, y, pl.white.m());
        }
        t.set_on((hip.x + 3.0 + sway * 0.6) as i32, (hip.y + 6.0) as i32, pl.gold.l());
    } else {
        t.poly(
            &[hip + vec2(-5.0, 0.0), hip + vec2(-2.0, 0.0), hip + vec2(-3.5 - sway * 2.0, 8.5), hip + vec2(-6.5 - sway * 2.0, 7.5)],
            pl.red.s(),
        );
        t.bevel(&pl.red.dim(0.8));
    }
    cv.blit(&t, 0, 0, true);
}

/// Cara humana de los guerreros jaguar y águila (enemigos). Quetzalcóatl usa `serpent_face`.
fn hair_and_face(cv: &mut Canvas, pl: &Pal, hc: Vec2, set: Set) {
    let o = |x: f32, y: f32| hc + vec2(x, y);
    let mut hair = Canvas::new(cv.w, cv.h);
    hair.poly(&[o(-2.5, -4.5), o(-6.0, -1.0), o(-6.8, 4.0), o(-6.0, 10.0), o(-3.5, 11.0), o(-2.0, 5.0), o(-0.5, 0.0)], pl.hair.m());
    hair.bevel(&pl.hair);
    cv.blit(&hair, 0, 0, true);
    cv.ellipse_shaded(hc.x + 0.3, hc.y + 0.5, 4.6, 5.3, &pl.skin);
    let (ex, ey) = ((hc.x + 2.0) as i32, (hc.y - 0.2) as i32);
    // nariz
    let nx = (hc.x + 4.5) as i32;
    cv.set(nx + 1, ey + 1, pl.skin.m());
    cv.set(nx + 1, ey + 2, pl.skin.s());
    // ojo, párpado y ceja
    cv.set(ex, ey, pl.white.l());
    cv.set(ex + 1, ey, hex(0x1a1010));
    cv.set(ex, ey - 1, pl.skin.s());
    cv.set(ex + 1, ey - 1, pl.skin.s());
    for x in ex - 1..=ex + 1 {
        cv.set(x, ey - 2, pl.hair.m());
    }
    // boca y barba (Ce Ácatl Topiltzin era barbado)
    cv.set(ex + 1, ey + 3, hex(0x6a1a1a));
    cv.set(ex + 2, ey + 3, hex(0x8a2a22));
    for x in ex - 1..=ex + 3 {
        cv.set_on(x, ey + 5, pl.hair.s());
    }
    for x in ex..=ex + 2 {
        cv.set_on(x, ey + 4, pl.hair.m());
    }
    // orejera de jade
    cv.ellipse_shaded(hc.x - 1.6, hc.y + 1.6, 1.8, 1.8, &pl.jade);
    cv.set((hc.x - 1.6) as i32, (hc.y + 1.6) as i32, pl.gold.l());
    match set {
        Set::Jade => {
            // máscara de jade con incrustaciones
            let mut m = Canvas::new(cv.w, cv.h);
            m.ellipse_shaded(hc.x + 1.0, hc.y + 0.4, 4.3, 4.8, &pl.jade);
            cv.blit(&m, 0, 0, true);
            cv.set(ex, ey, pl.white.l());
            cv.set(ex + 1, ey, pl.white.m());
            cv.set(ex + 1, ey, hex(0x101018));
            cv.set(ex - 1, ey, pl.white.m());
            for x in ex..=ex + 2 {
                cv.set(x, ey + 3, pl.jade.d());
            }
            cv.set(ex - 1, ey + 2, pl.red.m());
            cv.set(ex + 3, ey - 3, pl.gold.l());
        }
        Set::Viento => {
            // máscara bucal roja en forma de pico
            let mut b = Canvas::new(cv.w, cv.h);
            b.poly(&[o(1.0, 0.4), o(9.5, 1.8), o(9.2, 3.6), o(1.0, 4.9)], pl.red.m());
            volume(&mut b, hc.x + 4.0, hc.y + 1.5, 6.0, 3.0, &pl.red);
            b.line_on(o(2.0, 2.6), o(9.0, 2.7), pl.red.d());
            cv.blit(&b, 0, 0, true);
            cv.set((hc.x + 6.5) as i32, (hc.y + 1.5) as i32, hex(0x1a0808));
        }
        _ => {}
    }
}

/// Yelmo de serpiente de los guerreros enemigos.
fn serpent_helm(cv: &mut Canvas, pl: &Pal, hc: Vec2, hp: &HeadPal, fire: bool) {
    let o = |x: f32, y: f32| hc + vec2(x, y);
    let mut h = Canvas::new(cv.w, cv.h);
    h.poly(
        &[
            o(-6.8, -1.5),
            o(-6.2, -6.2),
            o(-3.0, -9.6),
            o(2.0, -10.6),
            o(6.5, -9.2),
            o(10.5, -6.8),
            o(12.6, -4.6),
            o(12.2, -2.2),
            o(8.5, -1.8),
            o(4.5, -2.6),
            o(1.0, -3.4),
            o(-2.0, -2.5),
            o(-4.0, 1.0),
            o(-4.6, 6.6),
            o(-7.2, 6.0),
        ],
        hp.hood.m(),
    );
    volume(&mut h, hc.x + 2.5, hc.y - 4.5, 10.0, 7.0, &hp.hood);
    scales(&mut h, (hc.y - 11.0) as i32, 3, 2);
    // ceja escamosa, ojo de serpiente, fosa nasal
    h.line_on(o(3.5, -8.2), o(8.0, -7.6), hp.hood.d());
    h.line_on(o(3.5, -8.9), o(7.5, -8.5), hp.hood.l());
    h.ellipse(hc.x + 6.2, hc.y - 6.2, 1.9, 1.5, hp.eye);
    h.set((hc.x + 6.2) as i32, (hc.y - 6.8) as i32, hex(0x101010));
    h.set((hc.x + 6.2) as i32, (hc.y - 5.8) as i32, hex(0x101010));
    h.set((hc.x + 5.2) as i32, (hc.y - 7.0) as i32, WHITE);
    h.set((hc.x + 11.0) as i32, (hc.y - 4.6) as i32, hp.hood.d());
    // borde dorado del labio
    h.line_on(o(0.8, -3.2), o(4.5, -2.5), pl.gold.m());
    h.line_on(o(4.5, -2.5), o(8.5, -1.7), pl.gold.l());
    h.line_on(o(8.5, -1.7), o(12.0, -2.2), pl.gold.m());
    if fire {
        // hocico curvado de la serpiente de fuego y ojo estelar
        h.taper(o(12.0, -4.4), o(14.2, -8.0), 1.6, 1.1, &hp.hood);
        h.taper(o(14.2, -8.0), o(12.6, -10.2), 1.1, 0.7, &hp.hood);
        for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
            h.set((hc.x + 6.2) as i32 + dx, (hc.y - 6.2) as i32 + dy, hex(0xfff4a0));
        }
    }
    cv.blit(&h, 0, 0, true);
    // colmillos
    for (fx, len) in [(10.0, 3.2), (7.4, 2.6)] {
        let a = o(fx, -2.0);
        cv.line(a, a + vec2(0.4, len), pl.white.l());
        cv.line(a + vec2(1.0, 0.0), a + vec2(1.0, len - 1.0), pl.white.s());
    }
    // mandíbula inferior
    let mut j = Canvas::new(cv.w, cv.h);
    j.poly(&[o(-3.0, 5.6), o(6.0, 4.7), o(9.2, 5.1), o(8.6, 6.4), o(0.0, 8.0), o(-3.6, 7.3)], hp.hood.m());
    j.bevel(&hp.hood);
    for x in 0..4 {
        j.set((hc.x + 2.0 + x as f32 * 2.0) as i32, (hc.y + 4.6) as i32, pl.white.l());
    }
    j.line_on(o(-2.5, 5.8), o(8.6, 5.2), pl.gold.m());
    cv.blit(&j, 0, 0, true);
}

/// Piel de escamas de Quetzalcóatl (brazos y piernas del guerrero serpiente, ticket 022).
pub(crate) fn serpent_skin() -> Ramp {
    Ramp::hex4(0x081e1e, 0x103e36, 0x1b6450, 0x3ea482)
}

/// Cabeza de serpiente emplumada (ticket 022, HU-5): hocico largo hacia el frente, mandíbula con
/// colmillos, ojo de reptil con pupila rasgada y escamas. El color de la cabeza es el del set de la
/// cabeza (`hp.hood`), así cada tocado cambia el aspecto.
fn serpent_face(cv: &mut Canvas, pl: &Pal, hc: Vec2, hp: &HeadPal, set: Set) {
    let o = |x: f32, y: f32| hc + vec2(x, y);
    let skin = &hp.hood;
    // mandíbula inferior (detrás)
    let mut j = Canvas::new(cv.w, cv.h);
    j.poly(&[o(-2.0, 2.6), o(9.4, 2.4), o(9.6, 3.6), o(8.0, 4.8), o(1.0, 6.2), o(-2.6, 5.4)], skin.s());
    j.bevel(&skin.dim(0.85));
    // vientre claro de la mandíbula
    j.line_on(o(0.0, 5.6), o(7.5, 4.4), mix(skin.l(), hex(0xf0d890), 0.5));
    cv.blit(&j, 0, 0, true);
    // interior de la boca
    cv.line(o(2.5, 2.6), o(9.0, 2.4), hex(0x8a1a22));
    cv.line(o(3.0, 3.2), o(8.0, 3.0), hex(0x5a0c14));
    // cráneo y hocico
    let mut h = Canvas::new(cv.w, cv.h);
    h.ellipse(hc.x, hc.y - 0.6, 5.2, 5.0, skin.m());
    h.poly(&[o(0.5, -4.4), o(6.5, -3.6), o(10.8, -1.8), o(11.8, 0.2), o(11.0, 2.0), o(2.0, 2.4), o(-1.0, 1.0)], skin.m());
    volume(&mut h, hc.x + 2.0, hc.y - 1.6, 9.0, 5.0, skin);
    scales(&mut h, (hc.y - 6.0) as i32, 3, 2);
    cv.blit(&h, 0, 0, true);
    // ceja ósea y ojo de reptil
    cv.line_on(o(1.0, -4.6), o(5.6, -3.8), skin.d());
    cv.line_on(o(1.2, -5.2), o(5.0, -4.6), skin.l());
    cv.ellipse(hc.x + 3.4, hc.y - 2.4, 1.7, 1.4, hp.eye);
    cv.set((hc.x + 3.4) as i32, (hc.y - 3.2) as i32, hex(0x101010));
    cv.set((hc.x + 3.4) as i32, (hc.y - 2.4) as i32, hex(0x101010));
    cv.set((hc.x + 3.4) as i32, (hc.y - 1.6) as i32, hex(0x101010));
    cv.set((hc.x + 2.5) as i32, (hc.y - 3.2) as i32, WHITE);
    // fosa nasal y labio dorado
    cv.set((hc.x + 10.2) as i32, (hc.y - 0.8) as i32, skin.d());
    cv.line_on(o(2.0, 2.2), o(11.0, 1.8), pl.gold.m());
    // colmillos
    for (fx, len) in [(9.4, 2.4), (6.4, 1.8)] {
        let a = o(fx, 2.0);
        cv.line(a, a + vec2(0.2, len), pl.white.l());
    }
    cv.set((hc.x + 8.6) as i32, (hc.y + 3.6) as i32, pl.white.m());
    // orejera de jade
    cv.ellipse_shaded(hc.x - 2.2, hc.y + 0.8, 1.8, 1.8, &pl.jade);
    cv.set((hc.x - 2.2) as i32, (hc.y + 0.8) as i32, pl.gold.l());
    match set {
        Set::Jade => {
            // placas de jade incrustadas en el hocico
            for (x, y) in [(5.0, -2.4), (7.6, -1.4), (9.6, -0.4)] {
                cv.ellipse_shaded(hc.x + x, hc.y + y, 1.2, 1.0, &pl.jade);
            }
            cv.set((hc.x + 4.0) as i32, (hc.y - 5.0) as i32, pl.gold.l());
        }
        Set::Viento => {
            // máscara bucal roja en forma de pico (Ehécatl)
            let mut b = Canvas::new(cv.w, cv.h);
            b.poly(&[o(6.0, -2.6), o(13.5, -0.2), o(13.0, 2.6), o(6.0, 2.8)], pl.red.m());
            volume(&mut b, hc.x + 9.5, hc.y, 4.0, 3.0, &pl.red);
            cv.blit(&b, 0, 0, true);
        }
        Set::Fuego => {
            // cuerno curvo de la xiuhcóatl en la punta del hocico
            cv.taper(o(10.0, -1.6), o(12.6, -5.4), 1.2, 0.8, skin);
            cv.taper(o(12.6, -5.4), o(11.2, -7.6), 0.8, 0.5, skin);
            for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2)] {
                cv.set((hc.x + 3.4) as i32 + dx, (hc.y - 2.4) as i32 + dy, hex(0xfff4a0));
            }
        }
        Set::Quetzal => {}
    }
}

/// Diadema dorada con medallón sobre el cráneo de la serpiente (los tocados que no son sombrero).
fn crown(cv: &mut Canvas, pl: &Pal, hc: Vec2, hp: &HeadPal, fire: bool) {
    let o = |x: f32, y: f32| hc + vec2(x, y);
    cv.line(o(-5.0, -3.4), o(1.5, -5.6), pl.gold.m());
    cv.line(o(-5.0, -2.6), o(1.5, -4.8), pl.gold.s());
    cv.ellipse_shaded(hc.x - 1.4, hc.y - 4.6, 1.6, 1.6, if fire { &hp.tip } else { &pl.jade });
    cv.set((hc.x - 1.4) as i32, (hc.y - 4.6) as i32, pl.gold.l());
}

fn conical_hat(cv: &mut Canvas, pl: &Pal, hc: Vec2, hp: &HeadPal, sway: f32) {
    let o = |x: f32, y: f32| hc + vec2(x, y);
    // dos plumas blancas en la punta
    feather(cv, o(0.6, -16.5), -1.9 + sway * 0.05, 8.0, 1.0, 1.3, &hp.plume, &hp.tip, 0.3);
    feather(cv, o(0.6, -16.5), -2.4 + sway * 0.05, 7.0, 2.0, 1.2, &hp.plume, &hp.tip, 0.3);
    let mut h = Canvas::new(cv.w, cv.h);
    h.poly(&[o(-6.0, -2.4), o(-0.8, -17.0), o(1.8, -17.4), o(7.0, -2.4)], hp.hood.m());
    h.recolor(|x, y, _| {
        let fy = ((y as f32 + 0.5 - (hc.y - 17.2)) / 15.0).clamp(0.05, 1.0);
        let half = 6.5 * fy;
        let dx = ((x as f32 + 0.5 - (hc.x + 0.5)) / half.max(0.5)).clamp(-0.98, 0.98);
        shade(&hp.hood, vec3(dx, -0.25, (1.0 - dx * dx).sqrt()), x, y)
    });
    // manchas de jaguar (ocelocopilli)
    for (sx, sy) in [(-1.5, -6.0), (2.0, -9.0), (3.5, -5.0), (0.0, -12.5), (-3.0, -4.0)] {
        let p = o(sx, sy);
        h.ellipse(p.x, p.y, 1.0, 0.8, hp.hood.d());
        h.set_on(p.x as i32, p.y as i32, hp.hood.s());
    }
    // banda de la base
    for x in (hc.x - 6.5) as i32..=(hc.x + 7.5) as i32 {
        for (k, c) in [pl.white.l(), pl.red.m(), pl.white.m()].iter().enumerate() {
            h.set_on(x, (hc.y - 4.2) as i32 + k as i32, *c);
        }
    }
    cv.blit(&h, 0, 0, true);
}

fn plume(cv: &mut Canvas, hc: Vec2, set: Set, hp: &HeadPal, sway: f32, t: f32) {
    let o = |x: f32, y: f32| hc + vec2(x, y);
    match set {
        Set::Quetzal => {
            // largas plumas de cola de quetzal y abanico de plumas verdes con puntas rojas
            feather(cv, o(-4.0, -6.0), -3.0 + sway * 0.03, 24.0, 9.0, 1.5, &hp.plume, &hp.tip, 0.18);
            feather(cv, o(-4.0, -6.0), -3.1 + sway * 0.04, 20.0, 12.0, 1.4, &hp.plume.dim(0.85), &hp.tip, 0.2);
            let angs = [-2.75, -2.55, -2.35, -2.15, -1.95, -1.75];
            let lens = [15.0, 17.0, 18.0, 17.0, 15.0, 13.0];
            for i in 0..6 {
                let s = sway * 0.05 * (1.0 + i as f32 * 0.2);
                feather(cv, o(-2.5, -8.5), angs[i] + s, lens[i], 2.0 + (5 - i) as f32 * 0.6, 1.9, &hp.plume, &hp.tip, 0.24);
            }
        }
        Set::Fuego => {
            // cresta de llamas
            for i in 0..5 {
                let base = o(-4.5 + i as f32 * 2.6, -9.2 + (i as f32 - 2.0).abs() * 0.5);
                let len = 7.0 + ((i + (t * 3.0) as usize) % 3) as f32 * 2.5;
                let th = -1.85 - i as f32 * 0.14 + sway * 0.06;
                let mut prev = base;
                for k in 1..=6 {
                    let f = k as f32 / 6.0;
                    let p = base + polar(th) * len * f + vec2((f * 7.0 + t * 9.0 + i as f32).sin() * 1.2, 0.0);
                    let r0 = 2.2 * (1.0 - (k - 1) as f32 / 6.0) + 0.3;
                    let r1 = 2.2 * (1.0 - f) + 0.3;
                    cv.taper(prev, p, r0, r1, &hp.plume);
                    if f < 0.7 {
                        cv.taper(prev, p, r0 * 0.45, r1 * 0.45, &hp.tip);
                    }
                    prev = p;
                }
            }
        }
        Set::Jade => {
            for i in 0..5 {
                let th = -1.6 - i as f32 * 0.25 + sway * 0.04;
                feather(cv, o(-2.0, -9.2), th, 8.0 + (i % 2) as f32 * 3.0, 1.5, 1.5, &hp.plume, &hp.tip, 0.3);
            }
        }
        Set::Viento => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn feather_cape(cv: &mut Canvas, rows: &[Ramp; 3], tip: &Ramp, rlen: f32, rcount: i32, sh: Vec2, f: f32, t: f32) {
    for r in (0..rcount).rev() {
        let y = sh.y + 0.5 + r as f32 * (rlen * 0.72);
        let n = 3 + r;
        for k in 0..n {
            let x = sh.x - 1.5 - k as f32 * 2.3 - f * r as f32 * 1.4;
            let yy = y + k as f32 * 0.5 - f * r as f32 * 0.5 + (t * 6.0 + k as f32 + r as f32).sin() * f * 0.5;
            let ramp = if r == rcount - 1 { tip } else { &rows[(r as usize) % 3] };
            let end = vec2(x - 1.0 - f * 2.0, yy + rlen);
            cv.taper(vec2(x, yy), end, 1.9, 0.7, ramp);
            cv.line_on(vec2(x, yy + 0.5), end.lerp(vec2(x, yy), 0.25), ramp.l());
        }
    }
}

fn cape(cv: &mut Canvas, pl: &Pal, set: Set, sh: Vec2, hip: Vec2, f: f32, t: f32) {
    match set {
        Set::Quetzal => feather_cape(cv, &[Ramp::of(0x1fa36b), Ramp::of(0x168a5a), Ramp::of(0x0f6e48)], &Ramp::of(0xd8343a), 6.0, 4, sh, f, t),
        Set::Viento => feather_cape(cv, &[Ramp::of(0xf4f8ff), Ramp::of(0xbfe4ff), Ramp::of(0x88bde0)], &Ramp::of(0x3a80c8), 8.0, 5, sh, f, t),
        Set::Fuego | Set::Jade => {
            let cloth = if set == Set::Fuego { Ramp::of(0xc8401c) } else { Ramp::of(0x17705a) };
            let mut c = Canvas::new(cv.w, cv.h);
            let bb = hip + vec2(-9.5 - f * 7.0, 7.5 - f * 4.0);
            let bf = hip + vec2(-3.0 - f * 3.0, 9.5 - f * 2.0);
            c.poly(&[sh + vec2(-0.5, -0.8), sh + vec2(-5.0, 0.4), bb, bf], cloth.m());
            c.recolor(|x, y, _| {
                let fold = ((x as f32 * 0.8 + y as f32 * 0.35 + t * 3.0).sin() + 1.0) * 0.5;
                let i = fold + crate::canvas::bayer(x, y) * 0.3;
                cloth.0[if i > 0.85 { 3 } else if i > 0.45 { 2 } else if i > 0.15 { 1 } else { 0 }]
            });
            c.line_on(sh + vec2(-0.5, -0.8), sh + vec2(-5.0, 0.4), pl.gold.l());
            cv.blit(&c, 0, 0, false);
            for i in 0..=6 {
                let p = bb.lerp(bf, i as f32 / 6.0);
                if set == Set::Fuego {
                    let fl = Ramp::hex4(0xa02008, 0xff6a10, 0xffb020, 0xfff4a0);
                    let len = 2.5 + ((i as f32 * 1.7 + t * 10.0).sin() + 1.0) * 1.5;
                    cv.taper(p, p + vec2(-1.5 - f, len), 1.3, 0.3, &fl);
                } else {
                    cv.line(p, p + vec2(0.0, 1.5), pl.gold.m());
                    cv.ellipse_shaded(p.x, p.y + 2.5, 1.1, 1.1, &pl.jade);
                }
            }
        }
    }
}

/// Dibuja un arma a lo largo de su eje: u = distancia desde la mano, v = desplazamiento lateral.
pub(crate) fn weapon(cv: &mut Canvas, pl: &Pal, set: Set, hand: Vec2, theta: f32, t: f32) {
    let d = polar(theta);
    let n = vec2(-d.y, d.x);
    let cyl = |r: &Ramp, v: f32, rad: f32, x: i32, y: i32| {
        let k = (v / rad).clamp(-0.98, 0.98);
        let nn = n * k;
        shade(r, vec3(nn.x, nn.y, (1.0 - k * k).sqrt()), x, y)
    };
    let fire = Ramp::of(0xd8481c);
    let conch = pl.white;
    let (x0, x1) = ((hand.x - 44.0) as i32, (hand.x + 44.0) as i32);
    let (y0, y1) = ((hand.y - 44.0) as i32, (hand.y + 44.0) as i32);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let q = vec2(x as f32 + 0.5, y as f32 + 0.5) - hand;
            let u = q.dot(d);
            let v = q.dot(n);
            let c: Option<Color> = match set {
                Set::Quetzal => {
                    if (-5.5..-4.0).contains(&u) && v.abs() <= 1.8 {
                        Some(cyl(&pl.gold, v, 1.8, x, y))
                    } else if (-4.0..6.0).contains(&u) && v.abs() <= 1.2 {
                        Some(cyl(&pl.wood, v, 1.2, x, y))
                    } else if (6.0..24.0).contains(&u) {
                        let hw = if u > 22.0 { 2.6 * (1.0 - ((u - 22.0) / 2.0).powi(2)).max(0.0).sqrt() } else { 2.6 };
                        if v.abs() <= hw {
                            if v.abs() < 0.5 && (8.0..22.0).contains(&u) {
                                Some(pl.wood.s())
                            } else {
                                Some(cyl(&pl.wood, v, hw.max(0.5), x, y))
                            }
                        } else if (7.0..23.0).contains(&u) && (u.floor() as i32).rem_euclid(3) != 2 {
                            let lim = hw + 2.0 - (u.rem_euclid(3.0) / 3.0) * 0.9;
                            if v.abs() <= lim {
                                let gl = if v * n.dot(vec2(-0.6, -0.8)) > 0.0 && (u as i32) % 3 == 0 { pl.obsidian.l() } else { pl.obsidian.m() };
                                Some(if v.abs() > lim - 0.6 { pl.obsidian.d() } else { gl })
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                Set::Viento => {
                    let cd = (vec2(u, v) - vec2(25.5, 0.0)).length();
                    if cd <= 3.7 {
                        let ang = v.atan2(u - 25.5) + PI;
                        let spiral = 1.0 + ang / TAU * 2.2;
                        if (cd - spiral).abs() < 0.45 && cd > 0.8 {
                            Some(conch.s())
                        } else {
                            let k = (vec2(u - 25.5, v) / 3.7).clamp_length_max(0.98);
                            let nn = d * k.x + n * k.y;
                            Some(shade(&conch, vec3(nn.x, nn.y, (1.0 - k.length_squared()).sqrt()), x, y))
                        }
                    } else if (-12.0..22.5).contains(&u) && v.abs() <= 1.0 {
                        if (u as i32).rem_euclid(6) == 0 {
                            Some(if (u as i32).rem_euclid(12) == 0 { pl.white.l() } else { hex(0x3a80c8) })
                        } else {
                            Some(cyl(&Ramp::of(0xb8864a), v, 1.0, x, y))
                        }
                    } else {
                        None
                    }
                }
                Set::Fuego => {
                    let c0 = 2.2 * (u * 0.55 + t * 2.0).sin();
                    if (-4.0..20.0).contains(&u) && (v - c0).abs() <= 1.7 {
                        if (v - c0) > 0.7 {
                            Some(hex(0xffd23f))
                        } else if (u.floor() as i32).rem_euclid(2) == 0 && (v - c0).abs() < 0.6 {
                            Some(fire.d())
                        } else {
                            Some(cyl(&fire, v - c0, 1.7, x, y))
                        }
                    } else if (20.0..27.5).contains(&u) {
                        let cc = 2.2 * (20.0 * 0.55 + t * 2.0).sin();
                        let hw = 3.0 * (1.0 - (u - 23.0).abs() / 4.5).max(0.0) + 0.6;
                        if (v - cc).abs() <= hw {
                            if (u - 23.5).abs() < 0.8 && (v - cc + 1.2).abs() < 0.8 {
                                Some(hex(0xfff060))
                            } else {
                                Some(cyl(&fire, v - cc, hw, x, y))
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                Set::Jade => {
                    if (30.0..40.0).contains(&u) {
                        let hw = 3.2 * (PI * (u - 30.0) / 10.0).sin().max(0.0).powf(0.8);
                        if v.abs() <= hw {
                            if v.abs() < 0.45 {
                                Some(pl.jade.l())
                            } else {
                                Some(cyl(&pl.jade, v, hw.max(0.5), x, y))
                            }
                        } else {
                            None
                        }
                    } else if (27.5..30.0).contains(&u) && v.abs() <= 1.4 {
                        Some(cyl(&pl.gold, v, 1.4, x, y))
                    } else if (-14.0..27.5).contains(&u) && v.abs() <= 0.9 {
                        Some(cyl(&pl.wood, v, 0.9, x, y))
                    } else {
                        None
                    }
                }
            };
            if let Some(c) = c {
                cv.set(x, y, c);
            }
        }
    }
    // adornos que cuelgan (independientes de la rotación)
    match set {
        Set::Viento => {
            let p = hand + d * 22.0;
            for (k, c) in [(0.0, pl.white.l()), (1.5, hex(0x3a80c8))] {
                let mut prev = p;
                for i in 1..=6 {
                    let q = p + vec2(k - i as f32 * 0.6 + (t * 8.0 + i as f32).sin() * 0.6, i as f32 * 1.1);
                    cv.line(prev, q, c);
                    prev = q;
                }
            }
        }
        Set::Jade => {
            let p = hand + d * 28.5;
            for (k, c) in [(-1.0, pl.red.m()), (0.5, hex(0x22c77a)), (1.8, pl.red.l())] {
                cv.line(p + vec2(k, 0.0), p + vec2(k - 0.8, 5.0), c);
            }
        }
        Set::Fuego => {
            let tip = hand + d * 27.0;
            let fl = Ramp::hex4(0xa02008, 0xff6a10, 0xffb020, 0xfff4a0);
            cv.taper(tip, tip + d * 3.0 + vec2(0.0, -2.0), 1.6, 0.4, &fl);
        }
        Set::Quetzal => {}
    }
}

// ---------------------------------------------------------------- personaje completo

pub const PW_C: i32 = 112;
pub const PH_C: i32 = 64;
pub const P_AX: f32 = 40.0;
pub const P_AY: f32 = 60.0;

pub fn player_canvas(eq: &Equip, p: &P, plume_god: Option<crate::boons::God>) -> Canvas {
    // guerrero serpiente: piel de escamas en brazos y piernas (los guerreros humanos siguen con `pal()`)
    let mut pl = pal();
    pl.skin = serpent_skin();
    let mut hp = head_pal(eq.head);
    if let Some(g) = plume_god {
        // el penacho toma el color del dios dominante de la build
        let gc = g.color();
        hp.plume = Ramp::of(gc);
        hp.tip = Ramp::of(if g == crate::boons::God::Xiuhtecuhtli { 0xfff4a0 } else { 0xffffff });
    }
    let suit = suit_ramp(eq.cape);
    let mut cv = Canvas::new(PW_C, PH_C);
    let hip = vec2(P_AX, P_AY - 21.0 + p.bob);
    let sh = vec2(P_AX + p.lean, hip.y - 12.0 + p.breath);
    let hc = vec2(sh.x + 1.0 + p.lean * 0.3, sh.y - 7.5);

    let mut l = Canvas::new(PW_C, PH_C);
    cape(&mut l, &pl, eq.cape, sh, hip, p.cape, p.t);
    cv.blit(&l, 0, 0, false);

    let mut l = Canvas::new(PW_C, PH_C);
    plume(&mut l, hc, eq.head, &hp, p.plume, p.t);
    cv.blit(&l, 0, 0, true);

    let skin_back = pl.skin.dim(0.8);
    let mut l = Canvas::new(PW_C, PH_C);
    arm(&mut l, &pl, sh + vec2(-3.8, 1.0), p.ab.0, p.ab.1, 1.0, &skin_back, &pl.gold.dim(0.8), &pl.jade.dim(0.8));
    cv.blit(&l, 0, 0, true);

    let mut l = Canvas::new(PW_C, PH_C);
    leg(&mut l, &pl, hip + vec2(-2.0, 0.0), p.lb.0, p.lb.1, 1.0, &skin_back);
    cv.blit(&l, 0, 0, true);

    loincloth(&mut cv, &pl, hip, p.cape, false);
    torso(&mut cv, &pl, hip, sh, &suit);

    let mut l = Canvas::new(PW_C, PH_C);
    leg(&mut l, &pl, hip + vec2(2.0, 0.0), p.lf.0, p.lf.1, 1.0, &pl.skin);
    cv.blit(&l, 0, 0, true);
    loincloth(&mut cv, &pl, hip, (p.lf.0 * 2.0).clamp(-1.5, 1.5), true);

    let mut l = Canvas::new(PW_C, PH_C);
    serpent_face(&mut l, &pl, hc, &hp, eq.head);
    match eq.head {
        Set::Viento => conical_hat(&mut l, &pl, hc, &hp, p.plume),
        Set::Fuego => crown(&mut l, &pl, hc, &hp, true),
        _ => crown(&mut l, &pl, hc, &hp, false),
    }
    cv.blit(&l, 0, 0, true);

    // brazo delantero con el arma
    let shf = sh + vec2(3.0, 1.2);
    let el = shf + dir(p.af.0) * 6.5;
    let wr = el + dir(p.af.0 + p.af.1) * 6.0;
    let hand = wr + dir(p.af.0 + p.af.1) * 1.2 + polar(p.wang) * p.wpush;
    let mut l = Canvas::new(PW_C, PH_C);
    weapon(&mut l, &pl, eq.weapon, hand, p.wang, p.t);
    cv.blit(&l, 0, 0, true);
    let mut l = Canvas::new(PW_C, PH_C);
    arm(&mut l, &pl, shf, p.af.0, p.af.1, 1.0, &pl.skin, &pl.gold, &pl.jade);
    cv.blit(&l, 0, 0, true);

    // acabado del kit de estilo (ticket 017): contorno con luz y brillo de borde arriba
    cv.outline_lit();
    cv.rim(vec2(0.0, -1.0), Color::new(1.0, 0.95, 0.75, 1.0), 0.3);
    cv
}

fn idle_wang(w: Set) -> f32 {
    match w {
        Set::Quetzal => -1.25,
        Set::Viento => -1.5,
        Set::Fuego => -1.15,
        Set::Jade => -1.52,
    }
}

pub fn pose_idle(w: Set, i: usize) -> P {
    P { breath: [0.0, 0.0, 1.0, 1.0][i % 4], plume: [0.0, 1.0, 0.0, -1.0][i % 4], cape: 0.15 + (i % 2) as f32 * 0.1, wang: idle_wang(w), t: i as f32 * 0.25, ..P::default() }
}

pub fn pose_run(w: Set, i: usize) -> P {
    let ph = i as f32 / 6.0 * TAU;
    let leg_at = |ph: f32| (0.75 * ph.sin(), 0.2 + 1.2 * ph.cos().max(0.0));
    P {
        bob: ph.sin().abs() * 1.0 - 0.3,
        lean: 1.5,
        lf: leg_at(ph),
        lb: leg_at(ph + PI),
        ab: (-0.7 * ph.sin(), 0.6),
        af: (0.5 + 0.15 * ph.sin(), 1.3),
        wang: idle_wang(w) + 0.15,
        cape: 0.9 + 0.25 * (2.0 * ph).sin(),
        plume: ph.sin() * 2.0,
        t: i as f32 / 6.0,
        ..P::default()
    }
}

pub fn pose_jump(w: Set) -> P {
    P { lean: 0.5, lf: (0.7, 1.3), lb: (-0.2, 0.9), ab: (-1.0, 0.6), af: (0.8, 1.1), wang: idle_wang(w) + 0.3, cape: 1.1, plume: 2.0, ..P::default() }
}

pub fn pose_fall(w: Set) -> P {
    P { lean: 0.5, lf: (0.3, 0.3), lb: (-0.35, 0.45), ab: (-2.3, 0.4), af: (0.9, 0.9), wang: idle_wang(w) + 0.4, cape: 1.3, plume: -2.0, ..P::default() }
}

pub fn pose_glide(w: Set) -> P {
    P { lean: 2.0, lf: (-0.2, 0.6), lb: (-0.55, 0.8), ab: (-1.9, 0.2), af: (1.9, 0.2), wang: if w == Set::Viento { -0.2 } else { 0.0 }, cape: 1.6, plume: -1.0, ..P::default() }
}

pub fn pose_hurt(w: Set) -> P {
    P { lean: -2.0, lf: (0.45, 0.7), lb: (-0.3, 0.3), ab: (-1.6, 0.6), af: (1.2, 0.8), wang: idle_wang(w) - 0.6, cape: 0.6, plume: 2.5, ..P::default() }
}

pub fn pose_attack(w: Set, i: usize) -> P {
    let base = P { lean: 1.0, lf: (0.45, 0.4), lb: (-0.35, 0.3), cape: 0.7, ..P::default() };
    match w {
        Set::Quetzal | Set::Fuego => match i {
            0 => P { lean: -0.5, af: (-2.7, 0.6), ab: (0.6, 0.6), wang: -2.2, plume: -1.5, ..base },
            1 => P { lean: 2.0, af: (1.5, 0.1), ab: (-0.9, 0.5), wang: -0.15, plume: 1.5, t: 0.3, ..base },
            _ => P { lean: 1.5, af: (0.9, 0.0), ab: (-0.6, 0.5), wang: 0.75, plume: 1.0, t: 0.6, ..base },
        },
        Set::Viento => match i {
            0 => P { lean: 0.0, af: (0.9, 1.4), ab: (0.4, 0.5), wang: -0.9, ..base },
            1 => P { lean: 2.0, af: (1.55, 0.0), ab: (-0.9, 0.5), wang: 0.0, wpush: 1.0, plume: 2.0, ..base },
            _ => P { lean: 1.5, af: (1.45, 0.1), ab: (-0.6, 0.5), wang: 0.05, ..base },
        },
        Set::Jade => match i {
            0 => P { lean: -0.5, af: (1.0, 1.6), ab: (0.5, 0.5), wang: 0.0, wpush: -6.0, ..base },
            1 => P { lean: 2.5, af: (1.55, 0.0), ab: (-1.0, 0.5), wang: 0.0, wpush: 2.0, plume: 2.0, ..base },
            _ => P { lean: 2.0, af: (1.45, 0.1), ab: (-0.7, 0.5), wang: 0.05, ..base },
        },
    }
}

pub fn pose_combo2(w: Set, i: usize) -> P {
    let base = P { lean: 1.5, lf: (0.5, 0.5), lb: (-0.4, 0.3), cape: 0.8, ..P::default() };
    let _ = w;
    match i {
        0 => P { af: (1.1, 0.4), ab: (-0.4, 0.5), wang: 0.9, plume: 1.0, ..base },
        1 => P { lean: 2.5, af: (2.5, 0.2), ab: (-1.0, 0.5), wang: -1.3, plume: 2.0, t: 0.3, ..base },
        _ => P { lean: 2.0, af: (2.3, 0.4), ab: (-0.8, 0.5), wang: -1.9, plume: 1.0, t: 0.6, ..base },
    }
}

pub fn pose_combo3(w: Set, i: usize) -> P {
    let _ = w;
    match i {
        0 => P { lean: -1.0, breath: 1.0, lf: (0.3, 0.6), lb: (-0.3, 0.4), af: (-2.8, 0.5), ab: (-2.4, 0.4), wang: -2.5, cape: 0.4, plume: -2.0, ..P::default() },
        1 => P { lean: 3.0, bob: 1.5, lf: (0.95, 1.0), lb: (-0.7, 0.2), af: (1.9, 0.1), ab: (-1.2, 0.4), wang: 0.25, wpush: 2.0, cape: 1.2, plume: 2.5, t: 0.4, ..P::default() },
        _ => P { lean: 3.5, bob: 2.0, lf: (1.0, 1.2), lb: (-0.8, 0.2), af: (1.1, 0.0), ab: (-1.0, 0.4), wang: 1.1, cape: 1.3, plume: 2.0, t: 0.7, ..P::default() },
    }
}

pub fn pose_launch(w: Set, i: usize) -> P {
    let _ = w;
    match i {
        0 => P { lean: 1.0, bob: 2.5, lf: (0.8, 1.6), lb: (-0.4, 1.3), af: (0.5, 0.3), ab: (-0.6, 0.5), wang: 1.3, cape: 0.6, ..P::default() },
        _ => P { lean: 1.0, bob: -1.0, lf: (0.2, 0.2), lb: (-0.3, 0.3), af: (2.9, 0.1), ab: (-0.8, 0.5), wang: -1.55, wpush: 2.0, cape: 1.0, plume: -2.0, t: 0.5, ..P::default() },
    }
}

pub fn pose_air(w: Set, i: usize) -> P {
    let _ = w;
    let base = P { lf: (0.7, 1.3), lb: (-0.1, 1.0), cape: 1.2, ..P::default() };
    match i {
        0 => P { lean: 0.0, af: (-2.2, 0.5), ab: (0.6, 0.6), wang: -1.9, plume: -1.5, ..base },
        _ => P { lean: 2.0, af: (1.7, 0.1), ab: (-1.2, 0.5), wang: 0.2, plume: 2.0, t: 0.4, ..base },
    }
}

pub fn pose_slam(w: Set) -> P {
    let _ = w;
    P { lean: 1.5, lf: (0.9, 1.5), lb: (0.2, 1.4), af: (1.0, 0.1), ab: (-2.5, 0.3), wang: 1.45, cape: -0.5, plume: -2.5, ..P::default() }
}

pub fn pose_dodge(w: Set) -> P {
    P { lean: 3.5, bob: 2.0, lf: (0.6, 1.4), lb: (-1.0, 0.9), ab: (-1.6, 0.3), af: (0.3, 1.0), wang: idle_wang(w) + 0.8, cape: 1.8, plume: -2.5, ..P::default() }
}

pub struct PlayerSet {
    pub idle: Vec<Spr>,
    pub run: Vec<Spr>,
    pub jump: Spr,
    pub fall: Spr,
    pub attack: Vec<Spr>,
    pub combo2: Vec<Spr>,
    pub combo3: Vec<Spr>,
    pub launch: Vec<Spr>,
    pub air: Vec<Spr>,
    pub slam: Spr,
    pub dodge: Spr,
    pub glide: Spr,
    pub hurt: Spr,
}

fn make_set(eq: &Equip, plume: Option<crate::boons::God>) -> PlayerSet {
    let w = eq.weapon;
    let s = |p: P| Spr::new(&player_canvas(eq, &p, plume), P_AX, P_AY);
    PlayerSet {
        idle: (0..4).map(|i| s(pose_idle(w, i))).collect(),
        run: (0..6).map(|i| s(pose_run(w, i))).collect(),
        jump: s(pose_jump(w)),
        fall: s(pose_fall(w)),
        attack: (0..3).map(|i| s(pose_attack(w, i))).collect(),
        combo2: (0..3).map(|i| s(pose_combo2(w, i))).collect(),
        combo3: (0..3).map(|i| s(pose_combo3(w, i))).collect(),
        launch: (0..2).map(|i| s(pose_launch(w, i))).collect(),
        air: (0..2).map(|i| s(pose_air(w, i))).collect(),
        slam: s(pose_slam(w)),
        dodge: s(pose_dodge(w)),
        glide: s(pose_glide(w)),
        hurt: s(pose_hurt(w)),
    }
}

#[derive(Default)]
pub struct PlayerCache {
    map: HashMap<(u8, u8, u8, u8), PlayerSet>,
}

impl PlayerCache {
    fn key(eq: &Equip, plume: Option<crate::boons::God>) -> (u8, u8, u8, u8) {
        (eq.head as u8, eq.cape as u8, eq.weapon as u8, plume.map(|g| g as u8 + 1).unwrap_or(0))
    }
    pub fn ensure(&mut self, eq: &Equip, plume: Option<crate::boons::God>) {
        self.map.entry(Self::key(eq, plume)).or_insert_with(|| make_set(eq, plume));
    }
    pub fn get(&self, eq: &Equip, plume: Option<crate::boons::God>) -> Option<&PlayerSet> {
        self.map.get(&Self::key(eq, plume))
    }
}

// ---------------------------------------------------------------- enemigos

/// Guerrero esqueleto. variant: 0 lancero, 1 portaescudo, 2 arquero. action: 0 caminar, 1 preparar, 2 atacar.
/// Acabado del kit de estilo (ticket 023): contorno con luz y brillo de borde arriba del color dado.
pub(crate) fn finish(cv: &mut Canvas, rim: Color) {
    cv.outline_lit();
    cv.rim(vec2(0.0, -1.0), rim, 0.3);
}

/// `action`: 0 caminar, 1 preparar, 2 golpear, 3 recibir daño (ticket 023).
pub(crate) fn skeleton_canvas(i: usize, variant: u8, action: u8) -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(48, 44);
    let ph = i as f32 / 4.0 * TAU;
    let hip = vec2(20.0, 27.0 - ph.sin().abs() * 0.6 + if action == 1 { 1.0 } else if action == 3 { 0.6 } else { 0.0 });
    let lean = match action {
        1 => -1.0,
        2 => 2.0,
        3 => -2.8,
        _ => 0.0,
    };
    let sh = vec2(21.0 + lean, hip.y - 9.0);
    let head = vec2(22.5 + lean * 1.2, sh.y - 5.5);
    let bone = pl.bone;
    let bone_b = bone.dim(0.78);
    let limb = |cv: &mut Canvas, a: Vec2, b: Vec2, r: &Ramp| {
        cv.capsule(a, b, 1.05, r);
        cv.ellipse_shaded(b.x, b.y, 1.4, 1.4, r);
    };
    let legp = |ph: f32| if action == 0 { (0.5 * ph.sin(), 0.2 + 0.7 * ph.cos().max(0.0)) } else { (0.0, 0.0) };
    let stance = |front: bool| match action {
        1 => if front { (0.5, 0.9) } else { (-0.4, 0.5) },
        2 => if front { (0.8, 0.5) } else { (-0.6, 0.2) },
        _ => (0.0, 0.0),
    };
    // brazo trasero (con chimalli pequeño solo el lancero)
    let mut l = Canvas::new(48, 44);
    let sb = sh + vec2(-3.0, 1.0);
    let eb = sb + dir(0.3) * 5.0;
    limb(&mut l, sb, eb, &bone_b);
    if variant == 0 {
        let shc = eb + vec2(-3.0, 3.0);
        l.ellipse_shaded(shc.x, shc.y, 5.8, 6.2, &Ramp::of(0x9a2a2a));
        l.ellipse(shc.x, shc.y, 3.8, 4.2, hex(0xe6dcc0));
        l.ellipse(shc.x, shc.y, 2.0, 2.3, hex(0x9a2a2a));
        for k in 0..5 {
            let p = shc + vec2(-4.0 + k as f32 * 2.0, 6.5);
            l.taper(p, p + vec2(0.0, 3.0), 1.0, 0.4, &Ramp::of(0x22c77a));
        }
    } else {
        let hb = eb + dir(0.6) * 4.5;
        limb(&mut l, eb, hb, &bone_b);
    }
    cv.blit(&l, 0, 0, true);
    let mut l = Canvas::new(48, 44);
    let (a, b) = if action == 0 { legp(ph + PI) } else { stance(false) };
    let k = hip + vec2(-1.5, 0.0) + dir(a) * 7.0;
    limb(&mut l, hip + vec2(-1.5, 0.0), k, &bone_b);
    let f = k + dir(a - b) * 7.0;
    limb(&mut l, k, f, &bone_b);
    l.capsule(f, f + vec2(2.5, 0.5), 0.9, &bone_b);
    cv.blit(&l, 0, 0, true);
    // taparrabo desgarrado, pelvis, columna y costillas
    let mut t = Canvas::new(48, 44);
    let cloth = if variant == 2 { Ramp::of(0x2a4a6a) } else { Ramp::of(0x6a1e26) };
    t.poly(&[hip + vec2(-4.0, -1.0), hip + vec2(4.0, -1.0), hip + vec2(3.0, 5.0), hip + vec2(1.0, 3.5), hip + vec2(0.0, 6.0), hip + vec2(-2.0, 4.0), hip + vec2(-4.0, 5.5)], cloth.m());
    t.bevel(&cloth);
    for y in (sh.y as i32 + 1)..(hip.y as i32) {
        let fy = (y as f32 - sh.y) / (hip.y - sh.y);
        t.ellipse_shaded(hip.x + 0.5 + lean * (1.0 - fy), y as f32 + 0.5, 1.2, 0.8, &bone);
    }
    let rib = vec2(sh.x + 0.5, sh.y + 3.0);
    let mut r = Canvas::new(48, 44);
    r.ellipse_shaded(rib.x, rib.y, 4.6, 4.0, &bone);
    for dy in [-1, 1, 3] {
        for x in (rib.x - 3.5) as i32..=(rib.x + 3.5) as i32 {
            if (x as f32 - rib.x).abs() > 0.8 {
                r.set_on(x, rib.y as i32 + dy, bone.d());
            }
        }
    }
    t.blit(&r, 0, 0, true);
    cv.blit(&t, 0, 0, true);
    let mut l = Canvas::new(48, 44);
    let (a, b) = if action == 0 { legp(ph) } else { stance(true) };
    let k = hip + vec2(1.5, 0.0) + dir(a) * 7.0;
    limb(&mut l, hip + vec2(1.5, 0.0), k, &bone);
    let f = k + dir(a - b) * 7.0;
    limb(&mut l, k, f, &bone);
    l.capsule(f, f + vec2(2.5, 0.5), 0.9, &bone);
    cv.blit(&l, 0, 0, true);
    // cráneo con cuencas que brillan, banda y pluma
    let mut sk = Canvas::new(48, 44);
    sk.ellipse_shaded(head.x, head.y, 4.6, 4.3, &bone);
    sk.ellipse_shaded(head.x + 1.5, head.y + 3.6 + if action == 1 { 0.8 } else { 0.0 }, 3.0, 1.8, &bone);
    let glow = if action == 1 { hex(0xffe040) } else { hex(0xff3040) };
    for ex in [0.6, 3.0] {
        sk.ellipse(head.x + ex, head.y + 0.2, 1.2, 1.4, hex(0x140a10));
        sk.set((head.x + ex) as i32, (head.y + 0.2) as i32, glow);
    }
    sk.set((head.x + 3.7) as i32, (head.y + 2.0) as i32, hex(0x140a10));
    for x in 0..4 {
        sk.set((head.x + x as f32) as i32, (head.y + 3.6) as i32, bone.d());
    }
    let band = match variant {
        1 => hex(0xd8a030),
        2 => hex(0x3a80c8),
        _ => hex(0xa82a2a),
    };
    for x in (head.x - 4.6) as i32..=(head.x + 4.4) as i32 {
        sk.set_on(x, (head.y - 2.0) as i32, band);
    }
    cv.blit(&sk, 0, 0, true);
    feather(&mut cv, head + vec2(-3.0, -2.5), -2.3, 7.0, 1.5, 1.2, &Ramp::of(0x2a2a3a), &Ramp::of(0xa82a2a), 0.3);
    // brazo delantero y arma
    let mut l = Canvas::new(48, 44);
    let sf = sh + vec2(2.5, 1.2);
    let (ua, fa) = match action {
        1 => (-0.6, 1.2),
        2 => (1.45, 1.55),
        _ => (0.6 + 0.2 * ph.sin(), 1.5),
    };
    let ef = sf + dir(ua) * 5.0;
    let hf = ef + dir(fa) * 4.5;
    match variant {
        0 => {
            let spear_d = polar(match action {
                1 => -0.15,
                2 => 0.0,
                _ => -0.35,
            });
            l.line(hf - spear_d * 9.0, hf + spear_d * 12.0, pl.wood.m());
            let tip = hf + spear_d * 12.0;
            l.taper(tip, tip + spear_d * 5.0, 1.6, 0.3, &pl.obsidian);
        }
        2 => {
            let pull = if action == 1 { hf + vec2(-6.0, 0.0) } else { hf };
            let mut prev = hf + vec2(0.0, -8.0);
            for k in 1..=16 {
                let tt = k as f32 / 16.0;
                let q = hf + vec2(3.2 * (PI * tt).sin(), -8.0 + tt * 16.0);
                l.capsule(prev, q, 0.7, &pl.wood);
                prev = q;
            }
            l.line(hf + vec2(0.0, -8.0), pull, pl.white.m());
            l.line(pull, hf + vec2(0.0, 8.0), pl.white.m());
            if action == 1 {
                l.line(pull, hf + vec2(6.0, 0.0), pl.wood.l());
                l.taper(hf + vec2(6.0, 0.0), hf + vec2(9.0, 0.0), 1.2, 0.2, &pl.obsidian);
            }
        }
        _ => {}
    }
    limb(&mut l, sf, ef, &bone);
    limb(&mut l, ef, hf, &bone);
    cv.blit(&l, 0, 0, true);
    if variant == 1 {
        // gran chimalli al frente
        let off = match action {
            1 => vec2(-1.0, -3.0),
            2 => vec2(4.0, 0.0),
            _ => vec2(0.0, 0.0),
        };
        let c = hf + vec2(2.5, 0.0) + off;
        let mut sh2 = Canvas::new(48, 44);
        sh2.ellipse_shaded(c.x, c.y, 6.5, 9.5, &Ramp::of(0xd8a030));
        sh2.ellipse(c.x + 0.5, c.y, 4.5, 7.0, hex(0x1d7a62));
        sh2.ellipse(c.x + 0.8, c.y, 2.2, 3.5, hex(0xe6dcc0));
        for y in [-5.0, 0.0, 5.0] {
            sh2.set((c.x + 0.8) as i32, (c.y + y) as i32, hex(0xd8343a));
        }
        for k in 0..5 {
            let p = c + vec2(-4.0 + k as f32 * 2.0, 9.0);
            sh2.taper(p, p + vec2(0.0, 3.5), 1.0, 0.4, &Ramp::of(0x22c77a));
        }
        cv.blit(&sh2, 0, 0, true);
    }
    finish(&mut cv, hex(0xfff0d0));
    cv
}

pub(crate) fn bat_canvas(i: usize) -> Canvas {
    let mut cv = Canvas::new(40, 28);
    let lift = [1.0, 0.3, -0.7, 0.3][i % 4];
    let fur = Ramp::of(0x4a2a5a);
    let mem = Ramp::hex4(0x1a0c22, 0x3a1a4a, 0x5a2a6a, 0x8a4a9a);
    let c = vec2(20.0, 13.0);
    for s in [-1.0f32, 1.0] {
        let mut w = Canvas::new(40, 28);
        let sh = c + vec2(2.5 * s, -1.0);
        let wr = sh + vec2(8.0 * s, -6.5 * lift + 1.0);
        let f1 = wr + vec2(7.0 * s, -3.0 * lift - 2.0);
        let f2 = wr + vec2(8.0 * s, 3.0 - lift);
        let f3 = wr + vec2(3.5 * s, 6.0 - lift * 2.0);
        let pts = [sh, wr, f1, f1.lerp(f2, 0.5) + vec2(-1.5 * s, 1.5), f2, f2.lerp(f3, 0.5) + vec2(-1.5 * s, 1.5), f3, sh + vec2(0.0, 4.0)];
        w.poly(&pts, mem.m());
        volume(&mut w, wr.x, wr.y + 2.0, 10.0, 8.0, &mem);
        for f in [f1, f2, f3] {
            w.line(wr, f, mem.l());
        }
        w.line(sh, wr, mem.l());
        cv.blit(&w, 0, 0, true);
    }
    cv.ellipse_shaded(c.x, c.y + 1.0, 3.6, 4.2, &fur);
    cv.ellipse_shaded(c.x, c.y - 3.0, 3.0, 2.8, &fur);
    for s in [-1.0f32, 1.0] {
        cv.poly(&[c + vec2(1.0 * s, -4.5), c + vec2(3.2 * s, -8.5), c + vec2(3.0 * s, -4.0)], fur.m());
        cv.set((c.x + 1.2 * s) as i32, (c.y - 3.0) as i32, hex(0xff3040));
    }
    cv.set(c.x as i32 - 1, c.y as i32 - 1, WHITE);
    cv.set(c.x as i32 + 1, c.y as i32 - 1, WHITE);
    finish(&mut cv, hex(0xc8a0ff));
    cv
}

/// Xólotl, xoloitzcuintle: piel gris pizarra sin pelo, orejas de murciélago, collar de jade.
/// Cuadros: 0–3 correr, 4 salto, 5 mordida, 6 quieto. Mira a la derecha; ancla en las patas.
pub(crate) fn xolotl_canvas(i: usize) -> Canvas {
    let mut cv = Canvas::new(32, 24);
    let skin = Ramp::hex4(0x24202c, 0x433d4c, 0x615a6e, 0x8a8298);
    let jade = Ramp::of(0x22c77a);
    let ph = i as f32 / 4.0 * TAU;
    let (run, air, bite) = (i < 4, i == 4, i == 5);
    let bob = if run { -(ph * 2.0).sin().abs() } else { 0.0 };
    let body = vec2(15.0, 14.0 + bob);
    // patas (traseras más oscuras)
    let legs: [(f32, f32); 4] = [(-5.0, 0.0), (-3.0, 1.6), (4.0, 3.2), (6.0, 4.8)];
    for (k, (dx, off)) in legs.iter().enumerate() {
        let sw = if run { (ph + off).sin() * 2.5 } else if air { if k < 2 { -2.5 } else { 2.5 } } else { 0.0 };
        let hip = body + vec2(*dx, 2.0);
        let foot = vec2(hip.x + sw, if air { 20.0 } else { 22.0 });
        let r = if k % 2 == 0 { Ramp::hex4(0x121016, 0x24202c, 0x343040, 0x4c4656) } else { skin };
        cv.taper(hip, foot, 1.4, 0.9, &r);
    }
    // cola delgada
    let tail = body + vec2(-8.0, -1.0);
    let tip = tail + vec2(-4.0, if run { -3.0 + (ph * 2.0).sin() } else { -4.0 });
    cv.taper(tail, tip, 1.0, 0.4, &skin);
    // cuerpo y cuello
    cv.ellipse_shaded(body.x, body.y, 8.0, 3.8, &skin);
    let head = body + vec2(8.5, if bite { -2.0 } else { -4.5 });
    cv.taper(body + vec2(5.0, -1.0), head, 2.6, 2.2, &skin);
    cv.ellipse_shaded(head.x, head.y, 3.2, 2.6, &skin);
    // hocico (abierto al morder)
    let snout = head + vec2(4.0, 0.8);
    cv.taper(head + vec2(1.0, 0.5), snout, 1.6, 1.0, &skin);
    if bite {
        cv.line(snout + vec2(-1.0, 1.0), snout + vec2(2.0, 3.0), skin.m());
        cv.set(snout.x as i32, snout.y as i32 + 1, hex(0xf0e8d8));
        cv.set(snout.x as i32 - 1, snout.y as i32 + 1, hex(0xa83a3a));
    }
    cv.set(snout.x as i32 + 1, snout.y as i32 - 1, hex(0x0a080c));
    // orejas grandes y erguidas
    cv.poly(&[head + vec2(-2.2, -1.2), head + vec2(-2.8, -6.5), head + vec2(0.2, -2.0)], skin.m());
    cv.poly(&[head + vec2(-0.2, -1.8), head + vec2(0.6, -6.8), head + vec2(2.0, -1.6)], skin.l());
    // ojo ámbar y mechón
    cv.set(head.x as i32 + 1, head.y as i32 - 1, hex(0xffb020));
    cv.set(head.x as i32 - 1, head.y as i32 - 3, hex(0xe8e2cc));
    // collar de jade con cuenta
    cv.line(head + vec2(-3.0, 1.0), head + vec2(-1.0, 3.0), jade.m());
    cv.set(head.x as i32 - 2, head.y as i32 + 3, jade.l());
    finish(&mut cv, hex(0xffd890));
    cv
}

pub(crate) fn tzitzi_canvas(i: usize) -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(48, 46);
    let t = i as f32 / 4.0 * TAU;
    let c = vec2(24.0, 22.0);
    let skirt = Ramp::hex4(0x0c0618, 0x1e1032, 0x2e1a4a, 0x4a2a6a);
    let hairr = Ramp::hex4(0x2a0a3a, 0x5a1a7a, 0x8a3ab8, 0xc07ae8);
    // melena de plumas oscuras
    for k in 0..7 {
        let th = -1.2 - k as f32 * 0.33 + (t + k as f32).sin() * 0.08;
        feather(&mut cv, c + vec2(0.0, -11.0), th, 9.0 + (k % 3) as f32 * 2.0, 3.0, 1.6, &hairr, &Ramp::of(0xfff08a), 0.15);
    }
    // brazos con garras levantadas
    for s in [-1.0f32, 1.0] {
        let sh = c + vec2(4.0 * s, -3.0);
        let el = sh + vec2(4.5 * s, -2.5 + (t + s).sin() * 1.5);
        let hd = el + vec2(2.0 * s, -5.0);
        cv.capsule(sh, el, 1.1, &pl.bone);
        cv.capsule(el, hd, 1.0, &pl.bone);
        for f in 0..3 {
            cv.line(hd, hd + vec2((f as f32 - 1.0) * 1.5 * s + s, -3.5), pl.bone.l());
        }
    }
    // falda de estrellas y cuchillos
    let mut sk = Canvas::new(48, 46);
    let mut pts = vec![c + vec2(-5.0, 1.0), c + vec2(5.0, 1.0)];
    for k in 0..=8 {
        let f = k as f32 / 8.0;
        let x = c.x + 9.0 - f * 18.0;
        let y = c.y + 17.0 + if k % 2 == 0 { 2.5 } else { 0.0 } + (t * 2.0 + f * 6.0).sin() * 1.0;
        pts.push(vec2(x, y));
    }
    sk.poly(&pts, skirt.m());
    volume(&mut sk, c.x, c.y + 6.0, 10.0, 12.0, &skirt);
    for (sx, sy) in [(-4, 6), (3, 8), (-1, 12), (5, 14), (-6, 15), (1, 4)] {
        let p = (c.x as i32 + sx, c.y as i32 + sy);
        sk.set_on(p.0, p.1, hex(0xfff08a));
        sk.set_on(p.0 + 1, p.1, hex(0xc0a040));
        sk.set_on(p.0 - 1, p.1, hex(0xc0a040));
        sk.set_on(p.0, p.1 - 1, hex(0xc0a040));
    }
    cv.blit(&sk, 0, 0, true);
    for k in 0..5 {
        let p = c + vec2(-7.0 + k as f32 * 3.5, 18.0 + (k % 2) as f32 * 2.0);
        cv.taper(p, p + vec2(0.0, 3.5), 1.1, 0.2, &pl.obsidian);
    }
    // torso de costillas y cráneo con ojos estelares
    cv.ellipse_shaded(c.x, c.y - 3.0, 4.2, 4.0, &pl.bone);
    for dy in [-4, -2, 0] {
        for x in (c.x - 3.0) as i32..=(c.x + 3.0) as i32 {
            if (x as f32 - c.x).abs() > 0.8 {
                cv.set_on(x, c.y as i32 + dy, pl.bone.d());
            }
        }
    }
    let hd = c + vec2(0.0, -10.5);
    cv.ellipse_shaded(hd.x, hd.y, 5.0, 4.6, &pl.bone);
    cv.ellipse_shaded(hd.x, hd.y + 4.0, 3.2, 1.8, &pl.bone);
    for ex in [-2.0, 2.0] {
        cv.ellipse(hd.x + ex, hd.y, 1.5, 1.6, hex(0x140a10));
        let e = ((hd.x + ex) as i32, hd.y as i32);
        cv.set(e.0, e.1, hex(0xfff08a));
        cv.set(e.0 + 1, e.1, hex(0xc0a040));
        cv.set(e.0, e.1 - 1, hex(0xc0a040));
    }
    for x in -2..=2 {
        cv.set((hd.x + x as f32) as i32, (hd.y + 4.0) as i32, pl.bone.d());
    }
    finish(&mut cv, hex(0xe0a0ff));
    cv
}

pub(crate) fn rosettes(cv: &mut Canvas, r: &Ramp) {
    let cols = r.0;
    cv.recolor(|x, y, c| {
        if !cols.iter().any(|k| (k.r - c.r).abs() < 0.01 && (k.g - c.g).abs() < 0.01 && (k.b - c.b).abs() < 0.01) {
            return c;
        }
        let row = y.div_euclid(6);
        let off = if row % 2 == 0 { 0.0 } else { 3.0 };
        let cx = ((x as f32 + off) / 6.0).floor() * 6.0 + 3.0 - off;
        let cy = row as f32 * 6.0 + 3.0;
        let d = vec2(x as f32 + 0.5 - cx, y as f32 + 0.5 - cy).length();
        if (1.3..2.3).contains(&d) && (x + y) % 3 != 0 {
            hex(0x2a1608)
        } else if d < 1.0 {
            r.s()
        } else {
            c
        }
    });
}

/// Guerreros de Tezcatlipoca con el mismo esqueleto articulado del protagonista.
/// kind 0: guerrero jaguar (macuahuitl), 1: guerrero águila (lanza y alas de plumas).
pub fn warrior_canvas(kind: u8, p: &P) -> Canvas {
    let pl = pal();
    let skin = Ramp::hex4(0x3a1c0c, 0x6a3a20, 0x9a6038, 0xc08458);
    let jag = Ramp::of(0xd8a030);
    let (hp, suit, wset) = if kind == 0 {
        (HeadPal { hood: jag, plume: Ramp::of(0x2a6a3a), tip: Ramp::of(0xd8343a), eye: hex(0xfff060) }, jag, Set::Quetzal)
    } else {
        (HeadPal { hood: Ramp::of(0x6a4020), plume: pl.white, tip: Ramp::of(0x2a1a10), eye: hex(0xffd23f) }, Ramp::of(0x8a5a2a), Set::Jade)
    };
    let mut cv = Canvas::new(PW_C, PH_C);
    let hip = vec2(P_AX, P_AY - 21.0 + p.bob);
    let sh = vec2(P_AX + p.lean, hip.y - 12.0 + p.breath);
    let hc = vec2(sh.x + 1.0 + p.lean * 0.3, sh.y - 7.5);
    if kind == 1 {
        let mut l = Canvas::new(PW_C, PH_C);
        feather_cape(&mut l, &[Ramp::of(0x8a5a2a), Ramp::of(0xb08050), Ramp::of(0x6a4020)], &pl.white, 8.0, 5, sh, p.cape, p.t);
        cv.blit(&l, 0, 0, false);
        let mut l = Canvas::new(PW_C, PH_C);
        plume(&mut l, hc, Set::Jade, &hp, p.plume, p.t);
        cv.blit(&l, 0, 0, true);
    } else {
        // cola de jaguar
        let mut l = Canvas::new(PW_C, PH_C);
        let mut prev = hip + vec2(-4.0, 1.0);
        for k in 1..=8 {
            let q = hip + vec2(-4.0 - k as f32 * 1.6, 1.0 + (k as f32 * 0.7 + p.t * 6.0).sin() * 2.0 + k as f32 * 0.6);
            l.capsule(prev, q, 1.4, &jag);
            prev = q;
        }
        rosettes(&mut l, &jag);
        cv.blit(&l, 0, 0, false);
    }
    let skin_back = skin.dim(0.8);
    let mut l = Canvas::new(PW_C, PH_C);
    arm(&mut l, &pl, sh + vec2(-3.8, 1.0), p.ab.0, p.ab.1, 1.0, &skin_back, &pl.gold.dim(0.8), &pl.jade.dim(0.8));
    cv.blit(&l, 0, 0, true);
    let mut l = Canvas::new(PW_C, PH_C);
    leg(&mut l, &pl, hip + vec2(-2.0, 0.0), p.lb.0, p.lb.1, 1.0, &if kind == 0 { jag.dim(0.85) } else { skin_back });
    if kind == 0 {
        rosettes(&mut l, &jag.dim(0.85));
    }
    cv.blit(&l, 0, 0, true);
    loincloth(&mut cv, &pl, hip, p.cape, false);
    let mut t = Canvas::new(PW_C, PH_C);
    torso(&mut t, &pl, hip, sh, &suit);
    if kind == 0 {
        rosettes(&mut t, &suit);
    }
    cv.blit(&t, 0, 0, true);
    let mut l = Canvas::new(PW_C, PH_C);
    leg(&mut l, &pl, hip + vec2(2.0, 0.0), p.lf.0, p.lf.1, 1.0, &if kind == 0 { jag } else { skin });
    if kind == 0 {
        rosettes(&mut l, &jag);
    }
    cv.blit(&l, 0, 0, true);
    loincloth(&mut cv, &pl, hip, (p.lf.0 * 2.0).clamp(-1.5, 1.5), true);
    let mut l = Canvas::new(PW_C, PH_C);
    let mut face = Canvas::new(PW_C, PH_C);
    hair_and_face(&mut face, &pl, hc, Set::Quetzal);
    face.recolor(|_, _, c| if (c.r - pl.skin.m().r).abs() < 0.02 || (c.r - pl.skin.l().r).abs() < 0.02 || (c.r - pl.skin.s().r).abs() < 0.02 { Color::new(c.r * 0.78, c.g * 0.74, c.b * 0.72, 1.0) } else { c });
    l.blit(&face, 0, 0, false);
    let mut helm = Canvas::new(PW_C, PH_C);
    serpent_helm(&mut helm, &pl, hc, &hp, false);
    if kind == 0 {
        rosettes(&mut helm, &jag);
        for ex in [-1.0, 3.0] {
            helm.ellipse_shaded(hc.x + ex, hc.y - 10.5, 1.8, 1.8, &jag);
            helm.set((hc.x + ex) as i32, (hc.y - 10.5) as i32, hex(0x2a1608));
        }
    } else {
        let o = |x: f32, y: f32| hc + vec2(x, y);
        helm.poly(&[o(10.0, -7.0), o(15.5, -4.0), o(14.0, -1.0), o(12.0, -2.0), o(10.0, -2.5)], hex(0xf2c14e));
        helm.line_on(o(11.0, -4.0), o(14.5, -3.0), hex(0xb07a1a));
    }
    l.blit(&helm, 0, 0, true);
    cv.blit(&l, 0, 0, true);
    let shf = sh + vec2(3.0, 1.2);
    let el = shf + dir(p.af.0) * 6.5;
    let wr = el + dir(p.af.0 + p.af.1) * 6.0;
    let hand = wr + dir(p.af.0 + p.af.1) * 1.2 + polar(p.wang) * p.wpush;
    let mut l = Canvas::new(PW_C, PH_C);
    weapon(&mut l, &pl, wset, hand, p.wang, p.t);
    cv.blit(&l, 0, 0, true);
    let mut l = Canvas::new(PW_C, PH_C);
    arm(&mut l, &pl, shf, p.af.0, p.af.1, 1.0, &skin, &pl.gold, &pl.jade);
    cv.blit(&l, 0, 0, true);
    finish(&mut cv, hex(0xffe0b0));
    cv
}

pub struct WarriorSet {
    pub run: Vec<Spr>,
    pub windup: Spr,
    pub strike: Spr,
    pub hurt: Spr,
}

fn arrow() -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(18, 5);
    cv.rect(3, 2, 12, 1, pl.wood.l());
    cv.poly(&[vec2(14.0, 0.5), vec2(18.0, 2.5), vec2(14.0, 4.5)], pl.obsidian.m());
    cv.rect(0, 1, 4, 1, pl.red.m());
    cv.rect(0, 3, 4, 1, pl.white.m());
    cv
}

/// Tezcatlipoca: escala ~2.4 del humanoide, rostro negro con franjas amarillas,
/// piel de jaguar, penacho oscuro y el espejo humeante en lugar de un pie.
pub fn boss_canvas(p: &P, arms_up: bool) -> Canvas {
    let pl = pal();
    let k = 2.4;
    let (w, h) = (128, 150);
    let mut cv = Canvas::new(w, h);
    let ax = 56.0;
    let ay = 146.0;
    let black = Ramp::hex4(0x050308, 0x110c18, 0x221a2c, 0x463a56);
    let jag = Ramp::of(0xd89a30);
    let hip = vec2(ax, ay - 21.0 * k + p.bob * k);
    let sh = vec2(ax + p.lean * k, hip.y - 12.0 * k + p.breath);
    let hc = vec2(sh.x + 1.0 * k, sh.y - 7.5 * k);
    let plume_d = Ramp::hex4(0x05140e, 0x0e2a1e, 0x1a4a32, 0x3a7a56);
    let plume_p = Ramp::hex4(0x14081e, 0x2a1240, 0x4a2a6a, 0x7a4aa0);
    // penacho
    for i in 0..13 {
        let th = -1.2 - i as f32 * 0.15 + p.plume * 0.03;
        let (r, tip) = if i % 2 == 0 { (&plume_d, &plume_p) } else { (&plume_p, &plume_d) };
        feather(&mut cv, hc + vec2(-3.0, -9.0 * k * 0.9), th, 32.0 + (i % 3) as f32 * 6.0, 6.0 + i as f32 * 1.2, 3.4, r, tip, 0.22);
    }
    // diadema de oro con un espejo humeante en la sien
    for x in (hc.x - 11.0) as i32..=(hc.x + 11.0) as i32 {
        cv.set(x, (hc.y - 11.0) as i32, pl.gold.l());
        cv.set(x, (hc.y - 10.0) as i32, pl.gold.m());
    }
    for th in [-0.9, -0.6] {
        feather(&mut cv, hc + vec2(2.0, -18.0), th, 14.0, 2.0, 1.6, &pl.white, &pl.white, 0.0);
    }
    // brazo y pierna de atrás
    let mut l = Canvas::new(w, h);
    let sb = sh + vec2(-3.8 * k, 1.0 * k);
    let ab = if arms_up { (-2.6, 0.4) } else { p.ab };
    let e = sb + dir(ab.0) * 6.5 * k;
    let wr = e + dir(ab.0 + ab.1) * 6.0 * k;
    l.taper(sb, e, 2.5 * k, 1.9 * k, &black.dim(0.85));
    l.taper(e, wr, 1.9 * k, 1.5 * k, &black.dim(0.85));
    l.ellipse_shaded(wr.x, wr.y, 2.0 * k, 2.0 * k, &black.dim(0.85));
    cv.blit(&l, 0, 0, true);
    let mut l = Canvas::new(w, h);
    let hb = hip + vec2(-2.0 * k, 0.0);
    let kb = hb + dir(p.lb.0) * 9.5 * k;
    let fb = kb + dir(p.lb.0 - p.lb.1) * 9.0 * k;
    l.taper(hb, kb, 2.8 * k, 2.2 * k, &black.dim(0.85));
    l.taper(kb, fb, 2.2 * k, 1.6 * k, &black.dim(0.85));
    l.taper(fb + vec2(-2.0, 1.5), fb + vec2(8.0, 2.5), 3.0, 2.4, &pl.sandal);
    cv.blit(&l, 0, 0, true);
    // torso de piel de jaguar con pectoral de anillo (anáhuatl)
    let mut t = Canvas::new(w, h);
    t.ellipse_shaded(sh.x, sh.y + 4.2 * k, 6.3 * k, 5.6 * k, &jag);
    let mid = hip.lerp(sh, 0.4);
    t.ellipse_shaded(mid.x, mid.y, 4.8 * k, 5.6 * k, &jag);
    t.poly(&[hip + vec2(-5.0 * k, 0.0), hip + vec2(5.0 * k, 0.0), hip + vec2(4.0 * k, 9.0 * k), hip + vec2(-4.5 * k, 8.0 * k)], jag.m());
    for (dx, dy) in [(-7, 2), (3, 6), (-2, 14), (8, 12), (-9, 20), (2, 22), (9, 26), (-5, 30), (4, 36), (-8, 40), (0, 46)] {
        let p0 = vec2(sh.x + dx as f32, sh.y + dy as f32);
        for a in 0..8 {
            let an = a as f32 * 0.8;
            t.set_on((p0.x + an.cos() * 2.2) as i32, (p0.y + an.sin() * 2.0) as i32, hex(0x2a1608));
        }
        t.set_on(p0.x as i32, p0.y as i32, hex(0x6a3a10));
    }
    cv.blit(&t, 0, 0, true);
    for x in (hip.x - 5.0 * k) as i32..=(hip.x + 5.0 * k) as i32 {
        for (j, c) in [pl.gold.l(), pl.gold.m(), pl.gold.m(), pl.gold.s()].iter().enumerate() {
            cv.set(x, (hip.y - 2.0 * k) as i32 + j as i32, *c);
        }
    }
    let pc = sh + vec2(1.5 * k, 5.0 * k);
    cv.ellipse_shaded(pc.x, pc.y, 6.0, 6.0, &pl.gold);
    cv.ellipse(pc.x, pc.y, 3.6, 3.6, pl.white.m());
    cv.ellipse(pc.x, pc.y, 2.0, 2.0, black.m());
    // pierna delantera: el pie es el espejo humeante
    let mut l = Canvas::new(w, h);
    let hf = hip + vec2(2.0 * k, 0.0);
    let kf = hf + dir(p.lf.0) * 9.5 * k;
    let ff = kf + dir(p.lf.0 - p.lf.1) * 8.0 * k;
    l.taper(hf, kf, 2.8 * k, 2.2 * k, &black);
    l.taper(kf, ff, 2.2 * k, 1.6 * k, &black);
    for f in [0.3, 0.6] {
        let q = hf.lerp(kf, f);
        l.capsule(q + vec2(-2.6 * k, 0.0), q + vec2(2.6 * k, 0.0), 1.2, &Ramp::of(0xf2c94c));
    }
    cv.blit(&l, 0, 0, true);
    let mir = ff + vec2(1.0, 4.0);
    cv.ellipse_shaded(mir.x, mir.y, 7.5, 5.5, &Ramp::of(0x5a5a70));
    cv.ellipse_shaded(mir.x, mir.y, 5.6, 4.0, &Ramp::hex4(0x0a0a14, 0x2a2a3a, 0x6a6a8a, 0xe0e0ff));
    // cabeza: rostro negro con franjas amarillas
    let mut hd = Canvas::new(w, h);
    hd.poly(&[hc + vec2(-3.0, -6.0), hc + vec2(-13.0, 0.0), hc + vec2(-14.0, 18.0), hc + vec2(-6.0, 22.0), hc + vec2(-2.0, 8.0)], pl.hair.m());
    hd.bevel(&pl.hair);
    hd.ellipse_shaded(hc.x + 0.5, hc.y + 1.0, 4.6 * k, 5.3 * k, &black);
    for dy in [-4.0, 1.5, 7.0] {
        for x in (hc.x - 12.0) as i32..=(hc.x + 12.0) as i32 {
            for j in 0..2 {
                let c = if j == 0 { hex(0xf2c94c) } else { hex(0xb08a2a) };
                hd.set_on(x, (hc.y + dy) as i32 + j, c);
            }
        }
    }
    let (ex, ey) = ((hc.x + 5.0) as i32, (hc.y - 2.0) as i32);
    hd.rect(ex, ey, 4, 2, WHITE);
    hd.rect(ex + 2, ey, 2, 2, hex(0xd8343a));
    hd.rect(ex + 2, ey + 8, 4, 1, hex(0xd8343a));
    hd.ellipse_shaded(hc.x - 4.0, hc.y + 4.0, 3.0, 3.0, &pl.gold);
    hd.ellipse(hc.x - 4.0, hc.y + 4.0, 1.2, 1.2, black.d());
    hd.ellipse_shaded(hc.x - 7.0, hc.y - 8.0, 4.0, 4.0, &Ramp::of(0x5a5a70));
    hd.ellipse_shaded(hc.x - 7.0, hc.y - 8.0, 2.8, 2.8, &Ramp::hex4(0x0a0a14, 0x2a2a3a, 0x6a6a8a, 0xe0e0ff));
    cv.blit(&hd, 0, 0, true);
    // brazo delantero con cuchillo de obsidiana (técpatl)
    let mut l = Canvas::new(w, h);
    let sf = sh + vec2(3.0 * k, 1.2 * k);
    let af = if arms_up { (-2.9, 0.3) } else { p.af };
    let e = sf + dir(af.0) * 6.5 * k;
    let wr = e + dir(af.0 + af.1) * 6.0 * k;
    let knife = polar(p.wang);
    l.taper(wr, wr + knife * 18.0, 3.0, 0.4, &pl.obsidian);
    l.taper(sf, e, 2.5 * k, 1.9 * k, &black);
    l.taper(e, wr, 1.9 * k, 1.5 * k, &black);
    let q = sf.lerp(e, 0.5);
    l.capsule(q + vec2(-2.8 * k, 0.0), q + vec2(2.8 * k, 0.0), 1.4, &pl.gold);
    l.ellipse_shaded(wr.x, wr.y, 2.0 * k, 2.0 * k, &black);
    cv.blit(&l, 0, 0, true);
    finish(&mut cv, hex(0xd0c0ff));
    cv
}

pub const BOSS_AX: f32 = 56.0;
pub const BOSS_AY: f32 = 146.0;

/// Itzpapálotl, la mariposa de obsidiana: cuerpo de calavera con garras de jaguar y alas hechas de
/// navajas de obsidiana. `flap` ∈ [-1, 1] abre o cierra las alas; `dive` la inclina hacia adelante.
pub fn itzpapalotl_canvas(flap: f32, dive: bool, claws_out: bool) -> Canvas {
    let pl = pal();
    let (w, h) = (128, 150);
    let mut cv = Canvas::new(w, h);
    let c = vec2(56.0, 96.0) + if dive { vec2(6.0, 6.0) } else { Vec2::ZERO };
    let ob = Ramp::hex4(0x07060c, 0x1e1830, 0x3e3260, 0xb8a0ff);
    let wingc = Ramp::hex4(0x14081e, 0x34184a, 0x5a2a7a, 0xc08aff);
    // alas: abanico de navajas a cada lado (la de atrás más oscura)
    for (side, dim) in [(-1.0f32, 0.7f32), (1.0, 1.0)] {
        let mut l = Canvas::new(w, h);
        let n = 7;
        for k in 0..n {
            let f = k as f32 / (n - 1) as f32;
            let ang = -PI / 2.0 + side * (0.35 + f * 1.5) * (0.75 + flap * 0.25) + if dive { side * -0.3 } else { 0.0 };
            let len = 30.0 + (1.0 - (f - 0.4).abs()) * 22.0;
            let root = c + vec2(side * 4.0, -6.0);
            let tip = root + polar(ang) * len;
            let n2 = polar(ang + PI / 2.0) * (4.0 + (1.0 - f) * 3.0);
            l.poly(&[root, root.lerp(tip, 0.55) + n2, tip, root.lerp(tip, 0.55) - n2 * 0.4], wingc.dim(dim).m());
            l.line(root, tip, ob.dim(dim).l());
            // ojos de mariposa
            if k == 3 {
                let eye = root.lerp(tip, 0.6);
                l.ellipse(eye.x, eye.y, 3.0, 3.0, hex(0xf2c14e));
                l.ellipse(eye.x, eye.y, 1.4, 1.4, hex(0x07060c));
            }
        }
        l.bevel(&wingc.dim(dim));
        cv.blit(&l, 0, 0, true);
    }
    // cuerpo: torso esquelético y falda de navajas
    cv.ellipse_shaded(c.x, c.y, 7.0, 12.0, &ob);
    for k in 0..4 {
        let y = c.y - 6.0 + k as f32 * 3.5;
        cv.line(vec2(c.x - 5.0, y), vec2(c.x + 5.0, y + 1.0), pl.bone.m());
    }
    for k in 0..5 {
        let x = c.x - 8.0 + k as f32 * 4.0;
        cv.poly(&[vec2(x - 2.0, c.y + 10.0), vec2(x + 2.0, c.y + 10.0), vec2(x + 0.5, c.y + 24.0 + (k % 2) as f32 * 4.0)], ob.m());
    }
    // garras de jaguar
    for side in [-1.0f32, 1.0] {
        let sh = c + vec2(side * 6.0, -8.0);
        let hand = sh + if claws_out { vec2(side * 12.0, 8.0) } else { vec2(side * 6.0, 14.0) };
        cv.taper(sh, hand, 2.6, 1.8, &pl.bone);
        for k in 0..3 {
            let a = vec2(side * (0.4 + k as f32 * 0.3), 1.0).normalize();
            cv.line(hand, hand + a * 5.0, hex(0xf0e8d8));
        }
    }
    // cráneo con tocado de plumas de águila y navaja en la boca
    let hc = c + vec2(2.0, -22.0);
    for k in 0..7 {
        let th = -PI / 2.0 + (k as f32 - 3.0) * 0.28;
        feather(&mut cv, hc + vec2(0.0, -6.0), th, 18.0, 2.0, 2.6, &pl.white, &ob, 0.35);
    }
    cv.ellipse_shaded(hc.x, hc.y, 7.5, 8.0, &pl.bone);
    cv.ellipse(hc.x - 3.0, hc.y - 1.0, 2.2, 2.6, hex(0x07060c));
    cv.ellipse(hc.x + 3.0, hc.y - 1.0, 2.2, 2.6, hex(0x07060c));
    cv.set(hc.x as i32 - 3, hc.y as i32 - 1, hex(0xc08aff));
    cv.set(hc.x as i32 + 3, hc.y as i32 - 1, hex(0xc08aff));
    cv.poly(&[hc + vec2(-4.0, 5.0), hc + vec2(4.0, 5.0), hc + vec2(0.0, 13.0)], ob.l());
    finish(&mut cv, hex(0xffb0a0));
    cv
}

/// Mictlantecuhtli: esqueleto enorme con tocado de plumas de búho, rosetas de papel, el hígado colgando
/// y la piel moteada de sangre. `arms` 0 = abajo, 1 = arriba (invocar / golpear el suelo).
pub fn mictlantecuhtli_canvas(p: &P, arms: f32) -> Canvas {
    let pl = pal();
    let k = 2.4;
    let (w, h) = (128, 150);
    let mut cv = Canvas::new(w, h);
    let (ax, ay) = (BOSS_AX, BOSS_AY);
    let bone = Ramp::hex4(0x4e4438, 0x9a8e78, 0xd8ccb0, 0xfff6e0);
    let blood = hex(0x8a1a1a);
    let hip = vec2(ax, ay - 21.0 * k + p.bob * k);
    let sh = vec2(ax + p.lean * k, hip.y - 13.0 * k + p.breath);
    let hc = vec2(sh.x + 1.0 * k, sh.y - 8.0 * k);
    // tocado de plumas de búho
    let owl = Ramp::hex4(0x1a1410, 0x3a2e24, 0x6a5a48, 0xa8987e);
    for i in 0..11 {
        let th = -0.6 - i as f32 * 0.2 + p.plume * 0.03;
        feather(&mut cv, hc + vec2(-2.0, -18.0), th, 26.0 + (i % 3) as f32 * 5.0, 3.0, 3.2, &owl, &pl.white, 0.2);
    }
    // piernas
    for (side, dim) in [(-1.0f32, 0.8f32), (1.0, 1.0)] {
        let hp = hip + vec2(side * 3.0 * k, 0.0);
        let leg = if side < 0.0 { p.lb } else { p.lf };
        let kn = hp + dir(leg.0) * 9.5 * k;
        let ft = kn + dir(leg.0 - leg.1) * 9.0 * k;
        cv.taper(hp, kn, 1.4 * k, 1.1 * k, &bone.dim(dim));
        cv.taper(kn, ft, 1.1 * k, 0.9 * k, &bone.dim(dim));
        cv.ellipse_shaded(kn.x, kn.y, 1.6 * k, 1.4 * k, &bone.dim(dim));
        cv.taper(ft + vec2(-3.0, 1.0), ft + vec2(8.0, 2.0), 2.4, 1.6, &bone.dim(dim));
    }
    // pelvis, columna y costillas
    cv.ellipse_shaded(hip.x, hip.y, 5.0 * k, 2.6 * k, &bone);
    cv.taper(hip, sh, 1.2 * k, 1.2 * k, &bone);
    for r in 0..5 {
        let y = sh.y + 3.0 * k + r as f32 * 2.4 * k;
        let half = (5.5 - r as f32 * 0.5) * k;
        let mut ribs = Canvas::new(w, h);
        for s in [-1.0f32, 1.0] {
            ribs.line(vec2(sh.x, y), vec2(sh.x + s * half, y + 2.0 * k), bone.m());
            ribs.line(vec2(sh.x, y + 1.0), vec2(sh.x + s * half, y + 2.0 * k + 1.0), bone.l());
        }
        cv.blit(&ribs, 0, 0, true);
    }
    // el hígado colgando bajo las costillas
    let liver = sh + vec2(-2.0 * k, 15.0 * k);
    cv.ellipse_shaded(liver.x, liver.y, 2.6 * k, 1.8 * k, &Ramp::of(0x7a2a2a));
    // rosetas de papel en los hombros
    for s in [-1.0f32, 1.0] {
        let r = sh + vec2(s * 6.0 * k, 0.0);
        cv.ellipse_shaded(r.x, r.y, 2.4 * k, 2.4 * k, &Ramp::of(0xe8dcc0));
        cv.ellipse(r.x, r.y, 1.0 * k, 1.0 * k, blood);
    }
    // brazos
    for (side, dim) in [(-1.0f32, 0.8f32), (1.0, 1.0)] {
        let s0 = sh + vec2(side * 5.5 * k, 1.0 * k);
        let down = if side < 0.0 { p.ab } else { p.af };
        let up = (-PI / 2.0 + side * 0.5, 0.2);
        let a = (down.0 + (up.0 - down.0) * arms, down.1 + (up.1 - down.1) * arms);
        let el = s0 + dir(a.0) * 7.0 * k;
        let wr = el + dir(a.0 + a.1) * 6.5 * k;
        cv.taper(s0, el, 1.2 * k, 1.0 * k, &bone.dim(dim));
        cv.taper(el, wr, 1.0 * k, 0.8 * k, &bone.dim(dim));
        for f in 0..4 {
            let d = dir(a.0 + a.1 + (f as f32 - 1.5) * 0.25);
            cv.line(wr, wr + d * 2.6 * k, bone.dim(dim).l());
        }
    }
    // cráneo
    cv.ellipse_shaded(hc.x, hc.y, 5.6 * k, 6.0 * k, &bone);
    cv.ellipse_shaded(hc.x + 1.0, hc.y + 4.5 * k, 3.6 * k, 2.4 * k, &bone);
    for s in [-1.0f32, 1.0] {
        cv.ellipse(hc.x + s * 2.4 * k, hc.y - 0.5 * k, 1.6 * k, 1.9 * k, hex(0x0a0606));
        cv.set((hc.x + s * 2.4 * k) as i32, (hc.y - 0.5 * k) as i32, hex(0xff3a2a));
    }
    cv.poly(&[hc + vec2(-1.5, 2.0 * k), hc + vec2(1.5, 2.0 * k), hc + vec2(0.0, 3.4 * k)], hex(0x0a0606));
    for t in 0..6 {
        cv.rect((hc.x - 3.0 * k) as i32 + t * 3 + 1, (hc.y + 4.2 * k) as i32, 2, 3, pl.white.l());
    }
    // moteado de sangre
    for (dx, dy) in [(-8.0, 30.0), (6.0, 38.0), (-3.0, 52.0), (9.0, 60.0), (-10.0, -4.0), (5.0, 2.0)] {
        cv.set_on((sh.x + dx) as i32, (sh.y + dy) as i32, blood);
    }
    finish(&mut cv, hex(0xc0ffd8));
    cv
}

pub struct BossSet {
    pub idle: Vec<Spr>,
    pub windup: Spr,
    pub leap: Spr,
    pub charge: Vec<Spr>,
    pub summon: Spr,
}

// ---------------------------------------------------------------- objetos e íconos

fn altar_canvas() -> Canvas {
    let stone = Ramp::of(0x9a9080);
    let mut cv = Canvas::new(40, 40);
    let mut b = Canvas::new(40, 40);
    b.poly(&[vec2(9.0, 38.0), vec2(31.0, 38.0), vec2(28.0, 20.0), vec2(12.0, 20.0)], stone.m());
    b.bevel(&stone);
    // greca tallada
    for (i, x) in (13..27).enumerate() {
        let y = 27 + if (i / 2) % 2 == 0 { 0 } else { 2 };
        b.set_on(x, y, stone.d());
        b.set_on(x, y + 1, stone.l());
    }
    cv.blit(&b, 0, 0, false);
    let mut bowl = Canvas::new(40, 40);
    bowl.poly(&[vec2(6.0, 14.0), vec2(34.0, 14.0), vec2(30.0, 21.0), vec2(10.0, 21.0)], stone.m());
    bowl.bevel(&stone);
    bowl.rect(9, 13, 22, 2, hex(0x3a2418));
    cv.blit(&bowl, 0, 0, true);
    cv.ellipse_shaded(20.0, 30.0, 2.5, 2.5, &Ramp::of(0x3ec9a0));
    cv.outline();
    cv
}

fn feather_pick() -> Canvas {
    let mut cv = Canvas::new(18, 30);
    feather(&mut cv, vec2(6.0, 27.0), -1.25, 24.0, 0.0, 2.6, &Ramp::hex4(0x05402a, 0x0f7a4a, 0x22c77a, 0x9affc8), &Ramp::of(0xd8343a), 0.2);
    cv.outline();
    cv
}

fn cacao_pick() -> Canvas {
    let mut cv = Canvas::new(18, 24);
    let r = Ramp::of(0xc8702a);
    cv.ellipse_shaded(9.0, 13.0, 5.5, 8.0, &r);
    for x in [6, 9, 12] {
        for y in 7..20 {
            cv.set_on(x, y, r.s());
        }
    }
    cv.capsule(vec2(9.0, 5.0), vec2(10.5, 1.5), 0.9, &Ramp::of(0x4a7a2a));
    cv.outline();
    cv
}

fn item_icon(slot: Slot, set: Set) -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(32, 32);
    match slot {
        Slot::Cabeza => {
            let hp = head_pal(set);
            let hc = vec2(12.0, if set == Set::Viento { 21.0 } else { 18.0 });
            plume(&mut cv, hc, set, &hp, 0.0, 0.0);
            let mut pl = pl;
            pl.skin = serpent_skin();
            serpent_face(&mut cv, &pl, hc + vec2(-3.0, 0.0), &hp, set);
            match set {
                Set::Viento => conical_hat(&mut cv, &pl, hc + vec2(-3.0, 0.0), &hp, 0.0),
                Set::Fuego => crown(&mut cv, &pl, hc + vec2(-3.0, 0.0), &hp, true),
                _ => crown(&mut cv, &pl, hc + vec2(-3.0, 0.0), &hp, false),
            }
        }
        Slot::Capa => {
            // capa vista de frente: media capa espejada
            let mut half = Canvas::new(32, 32);
            cape(&mut half, &pl, set, vec2(17.0, 5.0), vec2(17.0, 15.0), 0.0, 0.0);
            for y in 0..32 {
                for x in 0..32 {
                    let c = half.get(x, y);
                    if c.a > 0.5 {
                        cv.set(x - 1, y, c);
                        cv.set(32 - x, y, c);
                    }
                }
            }
            cv.rect(11, 4, 11, 2, pl.gold.m());
            cv.rect(11, 4, 11, 1, pl.gold.l());
        }
        Slot::Arma => weapon(&mut cv, &pl, set, vec2(7.0, 25.0), -0.78, 0.0),
    }
    cv.outline();
    cv
}

fn heart(full: bool) -> Canvas {
    let mut cv = Canvas::new(18, 16);
    let r = if full { Ramp::of(0xd8343a) } else { Ramp::hex4(0x1a0c18, 0x24121e, 0x2e1a28, 0x3a2232) };
    cv.ellipse_shaded(5.5, 5.5, 4.2, 4.2, &r);
    cv.ellipse_shaded(11.5, 5.5, 4.2, 4.2, &r);
    cv.poly(&[vec2(1.4, 6.5), vec2(15.6, 6.5), vec2(8.5, 14.5)], r.m());
    cv.recolor(|x, y, c| if y > 7 { if x > 9 { r.d() } else { r.s() } } else { c });
    if full {
        cv.set(4, 3, WHITE);
        cv.set(3, 4, r.l());
    }
    cv.outline();
    cv
}

/// Puerta del Mictlán: marco de piedra con dintel de dos cabezas de serpiente. Abierta = vacío con brillo.
fn door_canvas(open: bool) -> Canvas {
    let pl = pal();
    let stone = Ramp::of(0x8a8070);
    let mut cv = Canvas::new(40, 52);
    let mut f = Canvas::new(40, 52);
    f.rect(6, 10, 28, 42, stone.m());
    f.bevel(&stone);
    cv.blit(&f, 0, 0, false);
    // bloques del marco
    for y in (12..52).step_by(8) {
        for x in [7, 29] {
            cv.rect(x, y, 4, 1, stone.d());
        }
    }
    // vano
    let mut v = Canvas::new(40, 52);
    v.rect(11, 16, 18, 36, hex(0x0a0610));
    if open {
        v.recolor(|_, y, _| {
            let t = (y as f32 - 16.0) / 36.0;
            crate::art::mix(hex(0x5a1a7a), hex(0x05030a), t.clamp(0.0, 1.0))
        });
    } else {
        v.recolor(|_, _, _| stone.s());
        v.bevel(&stone.dim(0.85));
    }
    cv.blit(&v, 0, 0, true);
    if !open {
        // losa cerrada con glifo solar
        cv.ellipse(20.0, 32.0, 5.0, 5.0, stone.d());
        cv.ellipse(20.0, 32.0, 3.0, 3.0, stone.l());
        cv.ellipse(20.0, 32.0, 1.2, 1.2, stone.d());
    }
    // dintel con cabezas de serpiente emplumada
    let mut l = Canvas::new(40, 52);
    l.rect(2, 6, 36, 7, stone.m());
    l.bevel(&stone);
    for (x, dir) in [(4.0f32, -1.0f32), (36.0, 1.0)] {
        l.ellipse_shaded(x, 9.5, 4.0, 3.6, &Ramp::of(0x2e9a44));
        l.set((x + dir * 1.5) as i32, 8, hex(0xffd23f));
        l.line(vec2(x + dir * 2.0, 11.0), vec2(x + dir * 2.5, 13.0), pl.white.l());
    }
    for k in 0..7 {
        let x = 8.0 + k as f32 * 4.0;
        feather(&mut l, vec2(x, 6.0), -1.57 + (k as f32 - 3.0) * 0.12, 6.0, 0.0, 1.2, &Ramp::of(0x22c77a), &Ramp::of(0xd8343a), 0.3);
    }
    cv.blit(&l, 0, 0, true);
    cv.outline();
    cv
}

fn bones_canvas() -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(20, 16);
    for (a, b) in [(vec2(4.0, 12.0), vec2(16.0, 4.0)), (vec2(4.0, 4.0), vec2(16.0, 12.0))] {
        cv.capsule(a, b, 1.3, &pl.bone);
        for p in [a, b] {
            let d = (b - a).normalize();
            let n = vec2(-d.y, d.x);
            cv.ellipse_shaded(p.x + n.x * 1.2, p.y + n.y * 1.2, 1.6, 1.6, &pl.bone);
            cv.ellipse_shaded(p.x - n.x * 1.2, p.y - n.y * 1.2, 1.6, 1.6, &pl.bone);
        }
    }
    cv.outline();
    cv
}

/// Códice: libro de papel amate plegado en biombo, con bandas de glifos.
fn codex_canvas() -> Canvas {
    let amate = Ramp::of(0xe8dcb8);
    let mut cv = Canvas::new(24, 22);
    for k in 0..3 {
        let x = 3 + k * 6;
        let y = if k % 2 == 0 { 3 } else { 5 };
        let mut pnl = Canvas::new(24, 22);
        pnl.rect(x, y, 6, 15, amate.m());
        pnl.bevel(&amate);
        pnl.rect(x + 1, y + 3, 4, 1, hex(0xa83a2a));
        pnl.rect(x + 1, y + 7, 4, 2, hex(0x1d7a62));
        pnl.set(x + 2, y + 11, hex(0x1a1010));
        pnl.set(x + 3, y + 11, hex(0xa83a2a));
        cv.blit(&pnl, 0, 0, true);
    }
    cv.outline();
    cv
}

/// Ícono de cada dios: Ehécatl espiral de viento, Tláloc rayo y anteojeras, Xiuhtecuhtli llama,
/// Coatlicue serpiente enroscada, Tezcatlipoca espejo humeante.
fn god_icon(i: usize) -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(28, 28);
    let c = vec2(14.0, 14.0);
    match i {
        0 => {
            let wind = Ramp::of(0xbfe4ff);
            for k in 0..34 {
                let a = k as f32 * 0.42;
                let r = 1.0 + k as f32 * 0.33;
                cv.ellipse_shaded(c.x + a.cos() * r, c.y + a.sin() * r * 0.85, 1.4, 1.4, &wind);
            }
        }
        1 => {
            let blue = Ramp::of(0x4a9cff);
            for ex in [8.0, 20.0] {
                cv.ellipse_shaded(ex, 9.0, 5.0, 5.0, &blue);
                cv.ellipse(ex, 9.0, 2.6, 2.6, hex(0x0a1a3a));
            }
            cv.poly(&[vec2(15.0, 12.0), vec2(9.0, 20.0), vec2(14.0, 20.0), vec2(11.0, 27.0), vec2(20.0, 17.0), vec2(15.0, 17.0), vec2(18.0, 12.0)], hex(0xfff2a0));
        }
        2 => {
            let fire = Ramp::hex4(0xa02008, 0xff6a10, 0xffb020, 0xfff4a0);
            for (x, h) in [(9.0, 14.0), (14.0, 20.0), (19.0, 13.0)] {
                cv.taper(vec2(x, 25.0), vec2(x + 1.0, 25.0 - h), 4.5, 0.6, &fire);
            }
            cv.ellipse_shaded(14.0, 22.0, 6.0, 4.0, &fire);
        }
        3 => {
            let snake = Ramp::of(0x7ac05a);
            let mut prev = vec2(5.0, 23.0);
            for k in 1..=24 {
                let t = k as f32 / 24.0;
                let a = t * 9.0;
                let r = 9.0 * (1.0 - t * 0.7);
                let p = c + vec2(a.cos() * r, a.sin() * r * 0.8 + 2.0);
                cv.capsule(prev, p, 1.9, &snake);
                prev = p;
            }
            cv.ellipse_shaded(prev.x, prev.y, 2.6, 2.2, &snake);
            cv.set(prev.x as i32, prev.y as i32 - 1, hex(0xffd23f));
        }
        _ => {
            cv.ellipse_shaded(14.0, 16.0, 9.0, 9.0, &Ramp::of(0x5a5a70));
            cv.ellipse_shaded(14.0, 16.0, 7.0, 7.0, &pl.obsidian);
            for k in 0..4 {
                let p = vec2(10.0 + k as f32 * 2.5, 6.0 - k as f32 * 1.2);
                cv.ellipse(p.x, p.y, 2.5, 1.8, Color::new(0.75, 0.75, 0.82, 0.8));
            }
        }
    }
    cv.outline();
    cv
}

// ---------------------------------------------------------------- proyectiles y efectos

fn wind_blade() -> Canvas {
    let mut cv = Canvas::new(20, 24);
    cv.ellipse(9.0, 12.0, 7.0, 10.5, hex(0xeafaff));
    let mut cut = Canvas::new(20, 24);
    cut.ellipse(6.0, 12.0, 6.0, 10.0, WHITE);
    cv.recolor(|x, y, c| if cut.opaque(x, y) { Color::new(0.0, 0.0, 0.0, 0.0) } else { c });
    cv.recolor(|x, _, _| if x > 13 { hex(0xffffff) } else if x > 11 { hex(0xbfe4ff) } else { hex(0x7ab0e0) });
    cv
}

fn fire_head() -> Canvas {
    let mut cv = Canvas::new(16, 12);
    let fire = Ramp::of(0xd8481c);
    cv.ellipse_shaded(8.0, 6.0, 6.0, 4.0, &fire);
    cv.poly(&[vec2(11.0, 3.5), vec2(16.0, 2.0), vec2(13.0, 6.0)], hex(0xffb020));
    cv.set(10, 4, hex(0xfff060));
    cv.rect(4, 8, 7, 1, hex(0xffd23f));
    cv.outline();
    cv
}

fn skull_orb() -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(14, 14);
    cv.ellipse_shaded(7.0, 6.5, 5.0, 4.8, &pl.bone);
    cv.ellipse_shaded(7.0, 10.5, 3.0, 1.8, &pl.bone);
    for ex in [5, 8] {
        cv.rect(ex, 6, 2, 2, hex(0x200818));
        cv.set(ex, 6, hex(0xff3040));
    }
    cv.outline();
    cv
}

fn shard() -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(12, 6);
    cv.poly(&[vec2(0.0, 3.0), vec2(4.0, 0.5), vec2(12.0, 3.0), vec2(4.0, 5.5)], pl.obsidian.m());
    cv.bevel(&pl.obsidian);
    cv
}

fn meteor() -> Canvas {
    let mut cv = Canvas::new(14, 14);
    let fire = Ramp::hex4(0xa02008, 0xff6a10, 0xffb020, 0xfff4a0);
    cv.ellipse_shaded(7.0, 7.0, 5.0, 5.0, &fire);
    cv.ellipse(6.0, 6.0, 2.0, 2.0, hex(0xfffbe0));
    cv
}

fn slash_arc() -> Canvas {
    let mut cv = Canvas::new(48, 40);
    for y in 0..40 {
        for x in 0..48 {
            let p = vec2(x as f32 + 0.5 - 6.0, y as f32 + 0.5 - 20.0);
            let r = p.length();
            let a = p.y.atan2(p.x);
            if (24.0..36.0).contains(&r) && a.abs() < 1.25 {
                let k = 1.0 - (r - 24.0) / 12.0;
                let fade = 1.0 - (a.abs() / 1.25);
                let alpha = (k * fade * 1.3).min(1.0);
                if alpha > 0.15 {
                    cv.set(x, y, Color::new(1.0, 1.0, 1.0, if alpha > 0.6 { 1.0 } else { 0.55 }));
                }
            }
        }
    }
    cv
}

// ---------------------------------------------------------------- banco de sprites

pub struct Bank {
    pub player: PlayerCache,
    pub skeleton: Vec<Spr>,
    pub skel_windup: Spr,
    pub skel_strike: Spr,
    pub skel_hurt: Spr,
    pub shield_hurt: Spr,
    pub archer_hurt: Spr,
    pub shield: Vec<Spr>,
    pub shield_windup: Spr,
    pub shield_bash: Spr,
    pub archer: Vec<Spr>,
    pub archer_draw: Spr,
    pub jaguar: WarriorSet,
    pub eagle: WarriorSet,
    pub arrow: Spr,
    pub door: Spr,
    pub door_open: Spr,
    pub bones: Spr,
    pub god_icons: Vec<Spr>,
    pub codex: Spr,
    pub bat: Vec<Spr>,
    pub xolotl: Vec<Spr>,
    pub tzitzi: Vec<Spr>,
    pub boss: BossSet,
    /// Itzpapálotl: 4 aleteos, picada, garras.
    pub itz: Vec<Spr>,
    /// Mictlantecuhtli: [quieto 0, quieto 1, brazos a medias, brazos arriba].
    pub mict: Vec<Spr>,
    pub altar: Spr,
    pub feather: Spr,
    pub cacao: Spr,
    pub icons: Vec<Spr>,
    pub heart_full: Spr,
    pub heart_empty: Spr,
    pub wind: Spr,
    pub fire_head: Spr,
    pub skull: Spr,
    pub shard: Spr,
    pub meteor: Spr,
    pub slash: Spr,
}

impl Bank {
    pub fn new() -> Bank {
        let boss_pose = |p: P, up: bool| Spr::new(&boss_canvas(&p, up), BOSS_AX, BOSS_AY);
        let bi = |i: usize| P { breath: i as f32 * 1.5, plume: i as f32, wang: -1.2, af: (0.5, 1.2), ab: (0.2, 0.4), ..P::default() };
        let boss = BossSet {
            idle: (0..2).map(|i| boss_pose(bi(i), false)).collect(),
            windup: boss_pose(P { lean: -1.0, af: (-2.5, 0.4), ab: (0.5, 0.5), wang: -2.0, ..P::default() }, false),
            leap: boss_pose(P { lf: (0.8, 1.4), lb: (-0.2, 1.0), af: (1.0, 0.6), ab: (-1.0, 0.6), wang: -0.5, ..P::default() }, false),
            charge: (0..2)
                .map(|i| {
                    let ph = i as f32 * PI;
                    boss_pose(
                        P { lean: 3.0, lf: (0.6 * ph.cos(), 0.6), lb: (-0.6 * ph.cos(), 0.6), af: (1.5, 0.1), ab: (-1.2, 0.4), wang: 0.0, plume: -2.0, ..P::default() },
                        false,
                    )
                })
                .collect(),
            summon: boss_pose(P { plume: 2.0, wang: -1.6, ..P::default() }, true),
        };
        let mut icons = Vec::new();
        for slot in SLOTS {
            for set in SETS {
                icons.push(Spr::new(&item_icon(slot, set), 16.0, 16.0));
            }
        }
        let mut player = PlayerCache::default();
        player.ensure(&Equip::default(), None);
        Bank {
            player,
            skeleton: (0..4).map(|i| Spr::new(&skeleton_canvas(i, 0, 0), 20.0, 42.0)).collect(),
            skel_windup: Spr::new(&skeleton_canvas(0, 0, 1), 20.0, 42.0),
            skel_strike: Spr::new(&skeleton_canvas(0, 0, 2), 20.0, 42.0),
            skel_hurt: Spr::new(&skeleton_canvas(1, 0, 3), 20.0, 42.0),
            shield_hurt: Spr::new(&skeleton_canvas(1, 1, 3), 20.0, 42.0),
            archer_hurt: Spr::new(&skeleton_canvas(1, 2, 3), 20.0, 42.0),
            shield: (0..4).map(|i| Spr::new(&skeleton_canvas(i, 1, 0), 20.0, 42.0)).collect(),
            shield_windup: Spr::new(&skeleton_canvas(0, 1, 1), 20.0, 42.0),
            shield_bash: Spr::new(&skeleton_canvas(0, 1, 2), 20.0, 42.0),
            archer: (0..4).map(|i| Spr::new(&skeleton_canvas(i, 2, 0), 20.0, 42.0)).collect(),
            archer_draw: Spr::new(&skeleton_canvas(0, 2, 1), 20.0, 42.0),
            jaguar: WarriorSet {
                run: (0..4).map(|i| Spr::new(&warrior_canvas(0, &pose_run(Set::Quetzal, i * 3 / 2)), P_AX, P_AY)).collect(),
                windup: Spr::new(&warrior_canvas(0, &P { bob: 3.0, lean: 2.0, lf: (0.9, 1.7), lb: (-0.3, 1.4), af: (-2.6, 0.5), ab: (0.4, 0.5), wang: -2.2, cape: 0.3, ..P::default() }), P_AX, P_AY),
                strike: Spr::new(&warrior_canvas(0, &P { lean: 3.0, lf: (1.0, 0.4), lb: (-0.9, 0.3), af: (1.6, 0.1), ab: (-1.4, 0.4), wang: 0.1, cape: 1.5, ..P::default() }), P_AX, P_AY),
                hurt: Spr::new(&warrior_canvas(0, &pose_hurt(Set::Quetzal)), P_AX, P_AY),
            },
            eagle: WarriorSet {
                run: (0..4)
                    .map(|i| Spr::new(&warrior_canvas(1, &P { lean: 1.5, lf: (0.5, 1.2), lb: (-0.2, 1.0), af: (0.9, 0.9), ab: (-1.8 + (i % 2) as f32 * 0.6, 0.3), wang: -0.6, cape: 1.2 + (i % 2) as f32 * 0.6, t: i as f32 * 0.25, ..P::default() }), P_AX, P_AY))
                    .collect(),
                windup: Spr::new(&warrior_canvas(1, &P { lean: -1.0, lf: (0.6, 1.3), lb: (-0.2, 1.1), af: (-2.4, 0.5), ab: (-2.6, 0.3), wang: -2.0, cape: 1.9, plume: -2.0, ..P::default() }), P_AX, P_AY),
                strike: Spr::new(&warrior_canvas(1, &P { lean: 4.0, lf: (0.3, 1.2), lb: (-0.2, 1.0), af: (1.3, 0.1), ab: (-1.4, 0.3), wang: 0.6, cape: 1.4, plume: 2.5, ..P::default() }), P_AX, P_AY),
                hurt: Spr::new(&warrior_canvas(1, &pose_hurt(Set::Jade)), P_AX, P_AY),
            },
            arrow: Spr::new(&arrow(), 9.0, 2.5),
            door: Spr::new(&door_canvas(false), 20.0, 52.0),
            door_open: Spr::new(&door_canvas(true), 20.0, 52.0),
            bones: Spr::new(&bones_canvas(), 10.0, 8.0),
            god_icons: (0..5).map(|i| Spr::new(&god_icon(i), 14.0, 14.0)).collect(),
            codex: Spr::new(&codex_canvas(), 12.0, 11.0),
            bat: (0..4).map(|i| Spr::new(&bat_canvas(i), 20.0, 13.0)).collect(),
            itz: [(-1.0, false, false), (0.0, false, false), (1.0, false, false), (0.0, false, false), (0.6, true, false), (0.3, false, true)]
                .iter()
                .map(|(f, d, c)| Spr::new(&itzpapalotl_canvas(*f, *d, *c), BOSS_AX, BOSS_AY))
                .collect(),
            mict: [(0.0, 0.0), (1.5, 0.0), (0.0, 0.5), (0.0, 1.0)]
                .iter()
                .map(|(br, arms)| Spr::new(&mictlantecuhtli_canvas(&P { breath: *br, ..P::default() }, *arms), BOSS_AX, BOSS_AY))
                .collect(),
            xolotl: (0..7).map(|i| Spr::new(&xolotl_canvas(i), 16.0, 22.0)).collect(),
            tzitzi: (0..4).map(|i| Spr::new(&tzitzi_canvas(i), 24.0, 42.0)).collect(),
            boss,
            altar: Spr::new(&altar_canvas(), 20.0, 38.0),
            feather: Spr::new(&feather_pick(), 9.0, 15.0),
            cacao: Spr::new(&cacao_pick(), 9.0, 12.0),
            icons,
            heart_full: Spr::new(&heart(true), 0.0, 0.0),
            heart_empty: Spr::new(&heart(false), 0.0, 0.0),
            wind: Spr::new(&wind_blade(), 10.0, 12.0),
            fire_head: Spr::new(&fire_head(), 8.0, 6.0),
            skull: Spr::new(&skull_orb(), 7.0, 7.0),
            shard: Spr::new(&shard(), 6.0, 3.0),
            meteor: Spr::new(&meteor(), 7.0, 7.0),
            slash: Spr::new(&slash_arc(), 6.0, 20.0),
        }
    }
    pub fn icon(&self, slot: Slot, set: Set) -> &Spr {
        &self.icons[slot as usize * 4 + set as usize]
    }
}

#[cfg(test)]
mod hero_tests {
    use super::*;

    fn fingerprint(cv: &Canvas) -> u64 {
        cv.data.iter().enumerate().fold(1469598103934665603u64, |h, (i, c)| {
            let v = ((c.r * 255.0) as u64) << 24 | ((c.g * 255.0) as u64) << 16 | ((c.b * 255.0) as u64) << 8 | (c.a * 255.0) as u64;
            (h ^ v.wrapping_add(i as u64)).wrapping_mul(1099511628211)
        })
    }

    #[test]
    fn all_64_outfits_of_the_serpent_warrior_look_different() {
        let mut seen = std::collections::HashSet::new();
        for head in SETS {
            for cape in SETS {
                for weapon in SETS {
                    let eq = Equip { head, cape, weapon };
                    let cv = player_canvas(&eq, &pose_idle(weapon, 0), None);
                    assert!(seen.insert(fingerprint(&cv)), "{head:?}/{cape:?}/{weapon:?} se ve igual que otra combinación");
                }
            }
        }
        assert_eq!(seen.len(), 64);
    }

    #[test]
    fn the_head_is_a_serpent_not_a_human_face() {
        // ningún píxel del jugador usa la piel humana de `pal()` (los guerreros enemigos sí)
        let human = pal().skin;
        let cv = player_canvas(&Equip::default(), &pose_idle(Set::Quetzal, 0), None);
        let close = |a: Color, b: Color| (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs() < 0.02;
        let skin_px = cv.data.iter().filter(|c| c.a > 0.5 && human.0.iter().any(|h| close(**c, *h))).count();
        assert_eq!(skin_px, 0, "quedan {skin_px} píxeles de piel humana");
        // y sí hay escamas de serpiente
        let scales = serpent_skin();
        assert!(cv.data.iter().any(|c| scales.0.iter().any(|h| close(*c, *h))));
    }
}
