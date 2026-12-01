//! Guerrero serpiente en 4 direcciones (ticket 030, decisión D8 de `docs/definiciones/rpg-cenital.md`).
//!
//! - **De lado** (derecha; la izquierda es el espejo) se reutiliza el personaje articulado del juego de
//!   plataformas (`sprites::player_canvas`) con sus poses.
//! - **De frente** (abajo) y **de espaldas** (arriba) son vistas nuevas armadas con las mismas piezas: piernas
//!   con sandalias, torso de escamas con collar y pectoral del viento, braguero, brazos con brazaletes, cabeza
//!   de serpiente emplumada vista de frente o de nuca, penacho en abanico, capa y el arma sagrada
//!   (`sprites::weapon`). Cada uno de los 64 atavíos (cabeza × capa × arma) se ve distinto en las 3 vistas.
//!
//! Animaciones por dirección: quieto (4), caminar (4 de frente/espaldas, 6 de lado), 3 golpes del combo
//! (2 cuadros de frente/espaldas, 3 de lado), esquivar, daño y caer.

use std::f32::consts::FRAC_PI_2;

use macroquad::prelude::*;

use crate::art::{hex, mix};
use crate::canvas::{Canvas, Ramp, Spr};
use crate::items::{Equip, Set};
use crate::sprites::{self, feather, head_pal, pal, scales, serpent_skin, suit_ramp, volume, weapon, HeadPal, Pal};

/// Lienzo de las vistas de frente y espaldas (arte a 2 px por unidad de mundo).
pub const FW: i32 = 96;
pub const FH: i32 = 72;
/// Ancla (los pies) dentro del lienzo de frente/espaldas.
pub const FAX: f32 = 48.0;
pub const FAY: f32 = 66.0;

/// Pose de las vistas de frente y espaldas.
#[derive(Clone, Copy, Debug)]
pub struct FP {
    pub bob: f32,
    pub breath: f32,
    /// Cuánto se levanta cada pie (izquierda y derecha de la pantalla).
    pub lift: (f32, f32),
    /// Manos relativas al centro de los hombros: (la del arma, la otra).
    pub hands: (Vec2, Vec2),
    /// Ángulo del arma (radianes, 0 = derecha de la pantalla, +y hacia abajo).
    pub wang: f32,
    /// Agacharse (+) o estirarse (−).
    pub crouch: f32,
    pub plume: f32,
    pub cape: f32,
    pub t: f32,
}

impl FP {
    fn front() -> FP {
        FP { bob: 0.0, breath: 0.0, lift: (0.0, 0.0), hands: (vec2(-8.4, 13.0), vec2(8.6, 13.5)), wang: -1.95, crouch: 0.0, plume: 0.0, cape: 0.0, t: 0.0 }
    }
    fn back() -> FP {
        FP { hands: (vec2(8.4, 13.0), vec2(-8.6, 13.5)), wang: -1.2, ..FP::front() }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Frente,
    Espaldas,
}

// ---------------------------------------------------------------- poses de frente y espaldas

fn base(v: View) -> FP {
    if v == View::Frente {
        FP::front()
    } else {
        FP::back()
    }
}

pub fn f_idle(v: View, i: usize) -> FP {
    FP { breath: [0.0, 0.0, 1.0, 1.0][i % 4], plume: [0.0, 1.0, 0.0, -1.0][i % 4], t: i as f32 * 0.25, ..base(v) }
}

pub fn f_walk(v: View, i: usize) -> FP {
    // contacto izquierdo, paso, contacto derecho, paso: los brazos y el penacho siguen su vaivén en los pasos
    let s = [1.0, 0.35, -1.0, -0.35][i % 4];
    let b = base(v);
    let contact = i.is_multiple_of(2);
    FP {
        bob: if contact { 0.0 } else { -1.0 },
        lift: (if contact && s > 0.0 { 2.5 } else { 0.0 }, if contact && s < 0.0 { 2.5 } else { 0.0 }),
        hands: (b.hands.0 + vec2(0.0, -s * 1.6), b.hands.1 + vec2(0.0, s * 1.6)),
        plume: s * 1.5,
        cape: 0.4,
        t: i as f32 * 0.25,
        ..b
    }
}

/// Golpe `hit` (0..3) del combo, cuadro `f` (0 = preparación, 1 = impacto).
pub fn f_attack(v: View, hit: usize, f: usize) -> FP {
    let b = base(v);
    let strike = f > 0;
    let (h0, h1, wang, crouch) = match (v, hit % 3, strike) {
        // de frente: tajos que cruzan el cuerpo y un golpe vertical con las dos manos
        (View::Frente, 0, false) => (vec2(-4.0, -4.0), vec2(8.0, 10.0), -2.5, 0.0),
        (View::Frente, 0, true) => (vec2(2.0, 15.0), vec2(9.5, 8.0), 1.3, 1.0),
        (View::Frente, 1, false) => (vec2(7.0, 2.0), vec2(9.0, 12.0), -0.7, 0.0),
        (View::Frente, 1, true) => (vec2(-7.0, 16.0), vec2(6.0, 9.0), 2.1, 1.0),
        (View::Frente, _, false) => (vec2(-1.0, -8.0), vec2(3.0, -7.0), -FRAC_PI_2, -1.0),
        (View::Frente, _, true) => (vec2(-1.0, 18.0), vec2(2.0, 17.0), FRAC_PI_2, 2.5),
        // de espaldas: el arma sube hacia el frente del personaje (lejos de la cámara)
        (View::Espaldas, 0, false) => (vec2(7.0, 15.0), vec2(-8.0, 10.0), 0.9, 0.0),
        (View::Espaldas, 0, true) => (vec2(-2.0, -6.0), vec2(-9.0, 9.0), -2.2, -0.5),
        (View::Espaldas, 1, false) => (vec2(-6.0, 14.0), vec2(8.0, 10.0), 2.3, 0.0),
        (View::Espaldas, 1, true) => (vec2(4.0, -6.0), vec2(8.0, 9.0), -0.9, -0.5),
        (View::Espaldas, _, false) => (vec2(1.0, 16.0), vec2(-2.0, 15.0), FRAC_PI_2, 1.5),
        (View::Espaldas, _, true) => (vec2(1.0, -9.0), vec2(-2.0, -8.0), -FRAC_PI_2, -1.5),
    };
    FP { hands: (h0, h1), wang, crouch, plume: if strike { 2.0 } else { -1.0 }, cape: if strike { 0.8 } else { 0.2 }, t: hit as f32 * 0.3 + f as f32 * 0.15, ..b }
}

pub fn f_dodge(v: View) -> FP {
    let b = base(v);
    let sgn = if v == View::Frente { 1.0 } else { -1.0 };
    FP { crouch: 6.0, lift: (1.5, 1.5), hands: (vec2(-6.0 * sgn, 14.0), vec2(6.0 * sgn, 14.0)), wang: b.wang + 0.6 * sgn, plume: -2.5, cape: 1.0, ..b }
}

pub fn f_hurt(v: View) -> FP {
    let b = base(v);
    let sgn = if v == View::Frente { 1.0 } else { -1.0 };
    FP { crouch: -1.0, hands: (vec2(-12.0 * sgn, 4.0), vec2(12.0 * sgn, 4.0)), wang: if v == View::Frente { -2.6 } else { -0.5 }, plume: 2.5, cape: 0.6, ..b }
}

pub fn f_fall(v: View) -> FP {
    let b = base(v);
    let sgn = if v == View::Frente { 1.0 } else { -1.0 };
    FP { lift: (1.0, 1.0), hands: (vec2(-10.0 * sgn, -9.0), vec2(10.0 * sgn, -9.0)), wang: -FRAC_PI_2, plume: -2.0, cape: 1.2, ..b }
}

// ---------------------------------------------------------------- piezas

pub(super) fn leg(cv: &mut Canvas, pl: &Pal, hip: Vec2, ank: Vec2, out: f32, skin: &Ramp, back: bool) {
    let knee = hip.lerp(ank, 0.52) + vec2(out, 0.0);
    cv.taper(hip, knee, 2.9, 2.3, skin);
    cv.taper(knee, ank, 2.3, 1.7, skin);
    if !back {
        // cintas de la sandalia sobre la espinilla
        for i in 0..3 {
            let q = knee.lerp(ank, 0.45 + i as f32 * 0.17);
            cv.line_on(q - vec2(2.2, 0.4), q + vec2(2.2, -0.4), pl.sandal.s());
        }
    }
    let c = knee.lerp(ank, 0.9);
    cv.capsule(c - vec2(1.8, 0.0), c + vec2(1.8, 0.0), 0.8, &pl.gold);
    if back {
        cv.ellipse_shaded(ank.x, ank.y + 0.6, 2.0, 1.2, &pl.sandal);
    } else {
        cv.ellipse_shaded(ank.x, ank.y + 1.3, 2.4, 1.4, &pl.sandal);
    }
}

pub(super) fn arm(cv: &mut Canvas, sh: Vec2, hand: Vec2, skin: &Ramp, band: &Ramp, cuff: &Ramp) {
    let side = (hand.x - sh.x).signum();
    let el = sh.lerp(hand, 0.5) + vec2(side * 0.9, 0.0);
    cv.taper(sh, el, 2.5, 1.9, skin);
    cv.taper(el, hand, 1.9, 1.5, skin);
    let d1 = (el - sh).normalize_or_zero();
    let p1 = vec2(-d1.y, d1.x);
    let q = sh.lerp(el, 0.45);
    cv.capsule(q - p1 * 2.1, q + p1 * 2.1, 0.75, band);
    let d2 = (hand - el).normalize_or_zero();
    let p2 = vec2(-d2.y, d2.x);
    let q2 = el.lerp(hand, 0.8);
    cv.capsule(q2 - p2 * 1.7, q2 + p2 * 1.7, 0.8, cuff);
    cv.ellipse_shaded(hand.x, hand.y, 1.9, 1.9, skin);
}

fn torso_front(cv: &mut Canvas, pl: &Pal, hip: Vec2, sh: Vec2, suit: &Ramp) {
    let mut t = Canvas::new(cv.w, cv.h);
    t.ellipse(sh.x, sh.y + 5.0, 7.0, 6.2, suit.m());
    t.ellipse(hip.x, hip.y - 4.5, 5.2, 5.6, suit.m());
    volume(&mut t, sh.x, sh.y + 6.5, 8.0, 9.0, suit);
    scales(&mut t, sh.y as i32, 4, 3);
    cv.blit(&t, 0, 0, true);
    // cinturón dorado con dos piedras de jade
    for x in (hip.x - 5.2) as i32..=(hip.x + 5.2) as i32 {
        for (k, c) in [pl.gold.l(), pl.gold.m(), pl.gold.s()].iter().enumerate() {
            cv.set(x, hip.y as i32 - 2 + k as i32, *c);
        }
    }
    for dx in [-2.6, 2.6] {
        cv.ellipse_shaded(hip.x + dx, hip.y - 0.6, 1.2, 1.2, &pl.jade);
    }
    // collar de cuentas en arco
    for i in 0..7 {
        let f = i as f32 / 6.0;
        let p = vec2(sh.x - 5.0 + f * 10.0, sh.y + 1.8 + (1.0 - (f * 2.0 - 1.0).powi(2)) * 2.2);
        cv.ellipse_shaded(p.x, p.y, 0.9, 0.9, &pl.jade);
    }
    // pectoral del viento (caracol cortado)
    let pc = vec2(sh.x, sh.y + 6.6);
    cv.ellipse_shaded(pc.x, pc.y, 2.8, 2.8, &pl.white);
    for i in 0..10 {
        let a = i as f32 * 0.65;
        let r = 0.4 + i as f32 * 0.18;
        cv.fp(pc + vec2(a.cos() * r, a.sin() * r), pl.white.s());
    }
}

fn torso_back(cv: &mut Canvas, pl: &Pal, hip: Vec2, sh: Vec2, suit: &Ramp) {
    let mut t = Canvas::new(cv.w, cv.h);
    t.ellipse(sh.x, sh.y + 5.0, 7.0, 6.2, suit.m());
    t.ellipse(hip.x, hip.y - 4.5, 5.2, 5.6, suit.m());
    volume(&mut t, sh.x, sh.y + 6.5, 8.0, 9.0, &suit.dim(0.85));
    scales(&mut t, sh.y as i32, 4, 3);
    cv.blit(&t, 0, 0, true);
    // nudo del cinturón por detrás
    for x in (hip.x - 5.2) as i32..=(hip.x + 5.2) as i32 {
        cv.set(x, hip.y as i32 - 1, pl.gold.s());
        cv.set(x, hip.y as i32, pl.gold.d());
    }
    cv.ellipse_shaded(hip.x, hip.y - 0.5, 1.6, 1.3, &pl.gold);
}

fn loincloth_front(cv: &mut Canvas, pl: &Pal, hip: Vec2, sway: f32) {
    let mut t = Canvas::new(cv.w, cv.h);
    t.poly(&[hip + vec2(-2.6, 0.8), hip + vec2(2.6, 0.8), hip + vec2(2.2 + sway, 10.0), hip + vec2(-2.2 + sway, 10.4)], pl.red.m());
    t.bevel(&pl.red);
    let y = (hip.y + 9.8) as i32;
    for x in (hip.x - 2.2 + sway) as i32..=(hip.x + 2.2 + sway) as i32 {
        t.set_on(x, y, pl.white.m());
    }
    t.set_on((hip.x + sway * 0.6) as i32, (hip.y + 5.0) as i32, pl.gold.l());
    cv.blit(&t, 0, 0, true);
}

/// Cabeza de serpiente emplumada vista de frente: cráneo ancho, hocico corto hacia la cámara, dos ojos de
/// reptil, labio dorado, colmillos y orejeras de jade.
fn head_front(cv: &mut Canvas, pl: &Pal, hc: Vec2, hp: &HeadPal, set: Set) {
    let o = |x: f32, y: f32| hc + vec2(x, y);
    let skin = &hp.hood;
    let mut h = Canvas::new(cv.w, cv.h);
    h.ellipse(hc.x, hc.y, 6.2, 5.4, skin.m());
    h.ellipse(hc.x, hc.y + 3.4, 4.6, 3.2, skin.m());
    volume(&mut h, hc.x, hc.y + 0.8, 7.0, 6.6, skin);
    scales(&mut h, (hc.y - 6.0) as i32, 3, 2);
    cv.blit(&h, 0, 0, true);
    // boca con labio dorado y colmillos
    cv.line(o(-2.6, 4.0), o(2.6, 4.0), pl.gold.m());
    cv.line(o(-3.0, 4.8), o(3.0, 4.8), hex(0x5a0c14));
    let belly = mix(skin.l(), hex(0xf0d890), 0.5);
    cv.line_on(o(-2.4, 5.8), o(2.4, 5.8), belly);
    for s in [-1.0f32, 1.0] {
        cv.line(o(s * 2.0, 5.0), o(s * 2.0, 6.6), pl.white.l());
        // fosas nasales
        cv.set((hc.x + s * 1.2) as i32, (hc.y + 2.0) as i32, skin.d());
        // ceja ósea y ojo de reptil con pupila rasgada
        cv.line_on(o(s * 1.6, -2.8), o(s * 5.4, -2.0), skin.d());
        cv.line_on(o(s * 1.8, -3.4), o(s * 5.0, -2.8), skin.l());
        let ex = hc.x + s * 3.5;
        cv.ellipse(ex, hc.y - 0.8, 1.6, 1.3, hp.eye);
        for dy in [-1.6, -0.8, 0.0] {
            cv.set(ex as i32, (hc.y + dy) as i32, hex(0x101010));
        }
        cv.set((ex - 0.9) as i32, (hc.y - 1.6) as i32, WHITE);
        // orejeras de jade
        cv.ellipse_shaded(hc.x + s * 6.6, hc.y + 1.2, 1.6, 1.6, &pl.jade);
        cv.set((hc.x + s * 6.6) as i32, (hc.y + 1.2) as i32, pl.gold.l());
    }
    match set {
        Set::Jade => {
            for (x, y) in [(-2.0, 1.4), (2.0, 1.4), (0.0, 0.2)] {
                cv.ellipse_shaded(hc.x + x, hc.y + y, 1.1, 0.9, &pl.jade);
            }
        }
        Set::Viento => {
            // máscara bucal roja en forma de pico (Ehécatl), hacia la cámara
            let mut b = Canvas::new(cv.w, cv.h);
            b.ellipse(hc.x, hc.y + 4.2, 3.8, 3.0, pl.red.m());
            volume(&mut b, hc.x - 0.5, hc.y + 3.6, 4.0, 3.2, &pl.red);
            cv.blit(&b, 0, 0, true);
        }
        Set::Fuego => {
            // cuerno de la xiuhcóatl en la punta del hocico y ojos encendidos
            cv.taper(o(0.0, 2.2), o(0.4, -1.6), 1.2, 0.6, skin);
            for s in [-1.0f32, 1.0] {
                cv.set((hc.x + s * 3.5) as i32, (hc.y - 2.6) as i32, hex(0xfff4a0));
            }
        }
        Set::Quetzal => {}
    }
}

/// Nuca de la serpiente: cráneo con escamas y una cresta de púas.
fn head_back(cv: &mut Canvas, pl: &Pal, hc: Vec2, hp: &HeadPal) {
    let skin = &hp.hood;
    let mut h = Canvas::new(cv.w, cv.h);
    h.ellipse(hc.x, hc.y + 0.4, 6.2, 5.8, skin.m());
    volume(&mut h, hc.x, hc.y - 1.0, 7.0, 7.0, &skin.dim(0.85));
    scales(&mut h, (hc.y - 6.0) as i32, 3, 2);
    cv.blit(&h, 0, 0, true);
    for i in 0..3 {
        let p = hc + vec2(0.0, -2.0 + i as f32 * 2.6);
        cv.poly(&[p + vec2(-1.0, 0.0), p + vec2(1.0, 0.0), p + vec2(0.0, -1.8)], skin.l());
    }
    for s in [-1.0f32, 1.0] {
        cv.ellipse_shaded(hc.x + s * 6.4, hc.y + 1.4, 1.5, 1.5, &pl.jade);
    }
}

/// Diadema dorada en arco sobre la frente (de frente) o la nuca (de espaldas).
fn crown(cv: &mut Canvas, pl: &Pal, hc: Vec2, hp: &HeadPal, fire: bool, front: bool) {
    let y0 = if front { hc.y - 3.8 } else { hc.y - 2.6 };
    for x in -5..=5 {
        let f = x as f32 / 5.0;
        let y = y0 + if front { f * f * 1.2 } else { -f * f * 0.8 };
        cv.set((hc.x + x as f32) as i32, y as i32, pl.gold.m());
        cv.set((hc.x + x as f32) as i32, y as i32 + 1, pl.gold.s());
    }
    if front {
        cv.ellipse_shaded(hc.x, hc.y - 5.0, 1.6, 1.6, if fire { &hp.tip } else { &pl.jade });
        cv.set(hc.x as i32, (hc.y - 5.0) as i32, pl.gold.l());
    }
}

fn conical_hat(cv: &mut Canvas, pl: &Pal, hc: Vec2, hp: &HeadPal, sway: f32, front: bool) {
    let o = |x: f32, y: f32| hc + vec2(x, y);
    feather(cv, o(0.0, -18.0), -2.0 + sway * 0.05, 7.0, 1.0, 1.2, &hp.plume, &hp.tip, 0.3);
    feather(cv, o(0.0, -18.0), -1.15 + sway * 0.05, 7.0, 1.0, 1.2, &hp.plume, &hp.tip, 0.3);
    let mut h = Canvas::new(cv.w, cv.h);
    h.poly(&[o(-6.8, -2.6), o(-0.9, -18.2), o(0.9, -18.2), o(6.8, -2.6)], hp.hood.m());
    let hood = hp.hood;
    h.recolor(|x, y, _| {
        let fy = ((y as f32 + 0.5 - (hc.y - 18.0)) / 15.4).clamp(0.05, 1.0);
        let half = 6.8 * fy;
        let dx = ((x as f32 + 0.5 - hc.x) / half.max(0.5)).clamp(-0.98, 0.98);
        let k = if front { 1.0 } else { 0.85 };
        crate::canvas::shade(&hood.dim(k), vec3(dx, -0.25, (1.0 - dx * dx).sqrt()), x, y)
    });
    for (sx, sy) in [(-2.5, -6.0), (2.2, -9.0), (3.6, -4.6), (0.0, -13.0), (-1.0, -10.0)] {
        let p = o(sx, sy);
        h.ellipse(p.x, p.y, 1.0, 0.8, hp.hood.d());
    }
    for x in (hc.x - 6.8) as i32..=(hc.x + 6.8) as i32 {
        for (k, c) in [pl.white.l(), pl.red.m(), pl.white.m()].iter().enumerate() {
            h.set_on(x, (hc.y - 4.4) as i32 + k as i32, *c);
        }
    }
    cv.blit(&h, 0, 0, true);
}

/// Penacho en abanico sobre la cabeza.
fn plume_fan(cv: &mut Canvas, hc: Vec2, set: Set, hp: &HeadPal, sway: f32, t: f32, back: bool) {
    let o = |x: f32, y: f32| hc + vec2(x, y);
    let body = if back { hp.plume.dim(0.85) } else { hp.plume };
    match set {
        Set::Quetzal => {
            // dos colas largas que caen a los lados y abanico de 7 plumas
            // las dos colas largas caen detrás de los hombros, como listones
            for (x, th) in [(-4.5, 1.95), (4.5, 1.19)] {
                feather(cv, o(x, -3.0), th + sway * 0.03, 15.0, 2.0, 1.4, &body.dim(0.85), &hp.tip, 0.2);
            }
            let angs = [-2.55, -2.2, -1.85, -FRAC_PI_2, -1.29, -0.94, -0.59];
            let lens = [13.0, 15.0, 17.0, 18.0, 17.0, 15.0, 13.0];
            for i in 0..7 {
                let s = sway * 0.05;
                feather(cv, o(0.0, -5.5), angs[i] + s, lens[i], 1.5, 1.9, &body, &hp.tip, 0.24);
            }
        }
        Set::Fuego => {
            for i in 0..5 {
                let b = o(-4.0 + i as f32 * 2.0, -5.0);
                let len = 7.0 + ((i + (t * 3.0) as usize) % 3) as f32 * 2.5;
                let th = -2.3 + i as f32 * 0.4 + sway * 0.06;
                let mut prev = b;
                for k in 1..=6 {
                    let f = k as f32 / 6.0;
                    let p = b + crate::canvas::polar(th) * len * f + vec2((f * 7.0 + t * 9.0 + i as f32).sin() * 1.0, 0.0);
                    let r0 = 2.0 * (1.0 - (k - 1) as f32 / 6.0) + 0.3;
                    let r1 = 2.0 * (1.0 - f) + 0.3;
                    cv.taper(prev, p, r0, r1, &body);
                    if f < 0.7 {
                        cv.taper(prev, p, r0 * 0.45, r1 * 0.45, &hp.tip);
                    }
                    prev = p;
                }
            }
        }
        Set::Jade => {
            for i in 0..5 {
                let th = -2.4 + i as f32 * 0.4 + sway * 0.04;
                feather(cv, o(0.0, -5.5), th, 8.0 + (i % 2) as f32 * 3.0, 1.0, 1.5, &body, &hp.tip, 0.3);
            }
        }
        Set::Viento => {}
    }
}

/// Capa: de frente asoma por los costados; de espaldas cubre la espalda hasta las rodillas.
#[allow(clippy::too_many_arguments)]
fn cape(cv: &mut Canvas, pl: &Pal, set: Set, sh: Vec2, hip: Vec2, f: f32, t: f32, back: bool) {
    let feathers = |rows: [Ramp; 3], tip: Ramp, rlen: f32, rcount: i32, cv: &mut Canvas| {
        for r in (0..rcount).rev() {
            let y = sh.y + 0.5 + r as f32 * rlen * 0.72;
            let ramp = if r == rcount - 1 { tip } else { rows[r as usize % 3] };
            if back {
                let n = 5 + r;
                let span = 13.0 + r as f32 * 1.6 + f * 1.5;
                for k in 0..n {
                    let x = sh.x - span / 2.0 + span * (k as f32 + 0.5) / n as f32;
                    let yy = y + (t * 6.0 + k as f32 + r as f32).sin() * f * 0.5;
                    let end = vec2(x + (x - sh.x) * 0.08, yy + rlen);
                    cv.taper(vec2(x, yy), end, 1.9, 0.7, &ramp);
                    cv.line_on(vec2(x, yy + 0.5), end.lerp(vec2(x, yy), 0.25), ramp.l());
                }
            } else {
                for s in [-1.0f32, 1.0] {
                    for k in 0..2 {
                        let x = sh.x + s * (9.0 + k as f32 * 1.8 + r as f32 * 0.5 + f * 0.8);
                        let yy = y + k as f32 * 0.6;
                        let end = vec2(x + s * 0.6, yy + rlen);
                        cv.taper(vec2(x, yy), end, 1.8, 0.7, &ramp);
                    }
                }
            }
        }
    };
    match set {
        Set::Quetzal => feathers([Ramp::of(0x1fa36b), Ramp::of(0x168a5a), Ramp::of(0x0f6e48)], Ramp::of(0xd8343a), 6.0, 4, cv),
        Set::Viento => feathers([Ramp::of(0xf4f8ff), Ramp::of(0xbfe4ff), Ramp::of(0x88bde0)], Ramp::of(0x3a80c8), 8.0, 4, cv),
        Set::Fuego | Set::Jade => {
            let cloth = if set == Set::Fuego { Ramp::of(0xc8401c) } else { Ramp::of(0x17705a) };
            let mut c = Canvas::new(cv.w, cv.h);
            let w_top = 7.5;
            let w_bot = 10.5 + f * 1.5;
            let bottom = hip.y + 11.0;
            c.poly(&[sh + vec2(-w_top, -0.6), sh + vec2(w_top, -0.6), vec2(sh.x + w_bot, bottom), vec2(sh.x - w_bot, bottom)], cloth.m());
            c.recolor(|x, y, _| {
                let fold = ((x as f32 * 0.9 + t * 3.0).sin() + 1.0) * 0.5 * 0.8 + (y as f32 - sh.y) / 40.0;
                let i = fold + crate::canvas::bayer(x, y) * 0.3;
                cloth.0[if i > 0.85 { 3 } else if i > 0.45 { 2 } else if i > 0.15 { 1 } else { 0 }]
            });
            c.line_on(sh + vec2(-w_top, -0.6), sh + vec2(w_top, -0.6), pl.gold.l());
            cv.blit(&c, 0, 0, back);
            if back {
                for i in 0..=8 {
                    let p = vec2(sh.x - w_bot + i as f32 * (w_bot * 2.0 / 8.0), bottom);
                    if set == Set::Fuego {
                        let fl = Ramp::hex4(0xa02008, 0xff6a10, 0xffb020, 0xfff4a0);
                        let len = 2.5 + ((i as f32 * 1.7 + t * 10.0).sin() + 1.0) * 1.5;
                        cv.taper(p, p + vec2(0.0, len), 1.3, 0.3, &fl);
                    } else {
                        cv.line(p, p + vec2(0.0, 1.5), pl.gold.m());
                        cv.ellipse_shaded(p.x, p.y + 2.5, 1.0, 1.0, &pl.jade);
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- figura completa

/// Guerrero serpiente de frente o de espaldas.
pub fn hero_canvas(eq: &Equip, v: View, p: &FP) -> Canvas {
    let mut pl = pal();
    pl.skin = serpent_skin();
    let hp = head_pal(eq.head);
    let suit = suit_ramp(eq.cape);
    let mut cv = Canvas::new(FW, FH);
    let cx = FAX;
    let hip = vec2(cx, FAY - 19.0 + p.bob + p.crouch);
    let sh = vec2(cx, hip.y - 12.0 + p.breath + p.crouch * 0.2);
    let hc = vec2(cx, sh.y - 7.5);
    let ank = |s: f32, lift: f32| vec2(cx + s * 3.6, FAY - 2.0 - lift);
    let out = p.crouch.max(0.0) * 0.5;
    let back = v == View::Espaldas;
    let skin_back = pl.skin.dim(0.85);
    let (hw, ho) = (sh + p.hands.0, sh + p.hands.1);
    let (shw, sho) = (sh + vec2(p.hands.0.x.signum() * 7.2, 1.5), sh + vec2(p.hands.1.x.signum() * 7.2, 1.5));
    if !back {
        // capa detrás, asomando por los costados; penacho detrás de la cabeza
        let mut l = Canvas::new(FW, FH);
        cape(&mut l, &pl, eq.cape, sh, hip, p.cape, p.t, false);
        cv.blit(&l, 0, 0, false);
        let mut l = Canvas::new(FW, FH);
        plume_fan(&mut l, hc, eq.head, &hp, p.plume, p.t, false);
        cv.blit(&l, 0, 0, true);
        // piernas, braguero, torso
        let mut l = Canvas::new(FW, FH);
        leg(&mut l, &pl, hip + vec2(-3.2, 0.0), ank(-1.0, p.lift.0), -out, &pl.skin, false);
        leg(&mut l, &pl, hip + vec2(3.2, 0.0), ank(1.0, p.lift.1), out, &pl.skin, false);
        cv.blit(&l, 0, 0, true);
        torso_front(&mut cv, &pl, hip, sh, &suit);
        loincloth_front(&mut cv, &pl, hip, p.cape * 0.8);
        // brazo sin arma
        let mut l = Canvas::new(FW, FH);
        arm(&mut l, sho, ho, &pl.skin, &pl.gold, &pl.jade);
        cv.blit(&l, 0, 0, true);
        // cabeza y tocado
        let mut l = Canvas::new(FW, FH);
        head_front(&mut l, &pl, hc, &hp, eq.head);
        match eq.head {
            Set::Viento => conical_hat(&mut l, &pl, hc, &hp, p.plume, true),
            Set::Fuego => crown(&mut l, &pl, hc, &hp, true, true),
            _ => crown(&mut l, &pl, hc, &hp, false, true),
        }
        cv.blit(&l, 0, 0, true);
        // arma y el brazo que la sostiene encima
        let mut l = Canvas::new(FW, FH);
        weapon(&mut l, &pl, eq.weapon, hw, p.wang, p.t);
        cv.blit(&l, 0, 0, true);
        let mut l = Canvas::new(FW, FH);
        arm(&mut l, shw, hw, &pl.skin, &pl.gold, &pl.jade);
        cv.blit(&l, 0, 0, true);
    } else {
        let mut l = Canvas::new(FW, FH);
        leg(&mut l, &pl, hip + vec2(-3.2, 0.0), ank(-1.0, p.lift.0), -out, &skin_back, true);
        leg(&mut l, &pl, hip + vec2(3.2, 0.0), ank(1.0, p.lift.1), out, &skin_back, true);
        cv.blit(&l, 0, 0, true);
        torso_back(&mut cv, &pl, hip, sh, &suit);
        let mut l = Canvas::new(FW, FH);
        arm(&mut l, sho, ho, &skin_back, &pl.gold.dim(0.85), &pl.jade.dim(0.85));
        cv.blit(&l, 0, 0, true);
        // el arma va delante del personaje: lejos de la cámara, detrás de la capa
        let mut l = Canvas::new(FW, FH);
        weapon(&mut l, &pl, eq.weapon, hw, p.wang, p.t);
        cv.blit(&l, 0, 0, true);
        let mut l = Canvas::new(FW, FH);
        arm(&mut l, shw, hw, &skin_back, &pl.gold.dim(0.85), &pl.jade.dim(0.85));
        cv.blit(&l, 0, 0, true);
        let mut l = Canvas::new(FW, FH);
        cape(&mut l, &pl, eq.cape, sh, hip, p.cape, p.t, true);
        cv.blit(&l, 0, 0, true);
        let mut l = Canvas::new(FW, FH);
        head_back(&mut l, &pl, hc, &hp);
        match eq.head {
            Set::Viento => conical_hat(&mut l, &pl, hc, &hp, p.plume, false),
            Set::Fuego => crown(&mut l, &pl, hc, &hp, true, false),
            _ => crown(&mut l, &pl, hc, &hp, false, false),
        }
        cv.blit(&l, 0, 0, true);
        // el abanico del penacho se ve por detrás, sobre la nuca
        let mut l = Canvas::new(FW, FH);
        plume_fan(&mut l, hc, eq.head, &hp, p.plume, p.t, true);
        cv.blit(&l, 0, 0, true);
    }
    cv.outline_lit();
    cv.rim(vec2(0.0, -1.0), Color::new(1.0, 0.95, 0.75, 1.0), 0.3);
    cv
}

// ---------------------------------------------------------------- juego de sprites

/// Animaciones de una dirección.
pub struct DirSprites {
    pub idle: Vec<Spr>,
    pub walk: Vec<Spr>,
    /// Los 3 golpes del combo, cada uno con sus cuadros.
    pub attack: [Vec<Spr>; 3],
    pub dodge: Spr,
    pub hurt: Spr,
    pub fall: Spr,
}

pub struct HeroSprites {
    pub frente: DirSprites,
    pub espaldas: DirSprites,
    /// Mirando a la derecha; a la izquierda se dibuja en espejo.
    pub lado: DirSprites,
}

/// Lienzos de cada animación (sin texturas: sirve para pruebas sin ventana).
pub struct DirCanvases {
    pub idle: Vec<Canvas>,
    pub walk: Vec<Canvas>,
    pub attack: [Vec<Canvas>; 3],
    pub dodge: Canvas,
    pub hurt: Canvas,
    pub fall: Canvas,
    pub anchor: Vec2,
}

pub fn front_back_canvases(eq: &Equip, v: View) -> DirCanvases {
    let c = |p: FP| hero_canvas(eq, v, &p);
    DirCanvases {
        idle: (0..4).map(|i| c(f_idle(v, i))).collect(),
        walk: (0..4).map(|i| c(f_walk(v, i))).collect(),
        attack: [0, 1, 2].map(|h| (0..2).map(|f| c(f_attack(v, h, f))).collect()),
        dodge: c(f_dodge(v)),
        hurt: c(f_hurt(v)),
        fall: c(f_fall(v)),
        anchor: vec2(FAX, FAY),
    }
}

pub fn side_canvases(eq: &Equip) -> DirCanvases {
    let w = eq.weapon;
    let c = |p: sprites::P| sprites::player_canvas(eq, &p, None);
    DirCanvases {
        idle: (0..4).map(|i| c(sprites::pose_idle(w, i))).collect(),
        // paso de caminata: la carrera del plataformas con menos inclinación
        walk: (0..6).map(|i| c(sprites::P { lean: 0.6, ..sprites::pose_run(w, i) })).collect(),
        attack: [(0..3).map(|i| c(sprites::pose_attack(w, i))).collect(), (0..3).map(|i| c(sprites::pose_combo2(w, i))).collect(), (0..3).map(|i| c(sprites::pose_combo3(w, i))).collect()],
        dodge: c(sprites::pose_dodge(w)),
        hurt: c(sprites::pose_hurt(w)),
        fall: c(sprites::pose_fall(w)),
        anchor: vec2(sprites::P_AX, sprites::P_AY),
    }
}

fn to_sprites(d: DirCanvases) -> DirSprites {
    let a = d.anchor;
    let s = |cv: &Canvas| Spr::new(cv, a.x, a.y);
    DirSprites {
        idle: d.idle.iter().map(s).collect(),
        walk: d.walk.iter().map(s).collect(),
        attack: [d.attack[0].iter().map(s).collect(), d.attack[1].iter().map(s).collect(), d.attack[2].iter().map(s).collect()],
        dodge: s(&d.dodge),
        hurt: s(&d.hurt),
        fall: s(&d.fall),
    }
}

impl HeroSprites {
    pub fn new(eq: &Equip) -> HeroSprites {
        HeroSprites {
            frente: to_sprites(front_back_canvases(eq, View::Frente)),
            espaldas: to_sprites(front_back_canvases(eq, View::Espaldas)),
            lado: to_sprites(side_canvases(eq)),
        }
    }
}

/// Todas las animaciones de una dirección en orden, para la hoja de capturas: (nombre, sprites).
pub fn sheet_rows(d: &DirSprites) -> Vec<(&'static str, Vec<&Spr>)> {
    vec![
        ("quieto", d.idle.iter().collect()),
        ("caminar", d.walk.iter().collect()),
        ("golpe 1", d.attack[0].iter().collect()),
        ("golpe 2", d.attack[1].iter().collect()),
        ("golpe 3", d.attack[2].iter().collect()),
        ("esquivar · daño · caer", vec![&d.dodge, &d.hurt, &d.fall]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::SETS;

    fn fingerprint(cv: &Canvas) -> u64 {
        cv.data.iter().enumerate().fold(1469598103934665603u64, |h, (i, c)| {
            let v = ((c.r * 255.0) as u64) << 24 | ((c.g * 255.0) as u64) << 16 | ((c.b * 255.0) as u64) << 8 | (c.a * 255.0) as u64;
            (h ^ v.wrapping_add(i as u64)).wrapping_mul(1099511628211)
        })
    }

    fn opaque(cv: &Canvas) -> usize {
        cv.data.iter().filter(|c| c.a > 0.5).count()
    }

    #[test]
    fn every_direction_and_animation_has_distinct_non_empty_frames() {
        let eq = Equip::default();
        let dirs = [front_back_canvases(&eq, View::Frente), front_back_canvases(&eq, View::Espaldas), side_canvases(&eq)];
        let mut all = std::collections::HashSet::new();
        let mut total = 0;
        for d in &dirs {
            let frames: Vec<&Canvas> = d.idle.iter().chain(d.walk.iter()).chain(d.attack.iter().flatten()).chain([&d.dodge, &d.hurt, &d.fall]).collect();
            for f in frames {
                assert!(opaque(f) > 400, "cuadro casi vacío");
                all.insert(fingerprint(f));
                total += 1;
            }
            // los cuadros de caminar son todos distintos entre sí
            let walk: std::collections::HashSet<u64> = d.walk.iter().map(fingerprint).collect();
            assert_eq!(walk.len(), d.walk.len());
        }
        // ningún cuadro se repite entre direcciones ni animaciones
        assert_eq!(all.len(), total);
    }

    #[test]
    fn all_64_outfits_look_different_from_the_front_and_from_behind() {
        for v in [View::Frente, View::Espaldas] {
            let mut seen = std::collections::HashSet::new();
            for head in SETS {
                for cape in SETS {
                    for weapon in SETS {
                        let eq = Equip { head, cape, weapon };
                        let cv = hero_canvas(&eq, v, &f_idle(v, 0));
                        assert!(seen.insert(fingerprint(&cv)), "{v:?}: {head:?}/{cape:?}/{weapon:?} se ve igual que otra combinación");
                    }
                }
            }
        }
    }

    #[test]
    fn the_front_view_shows_a_serpent_face_and_the_back_view_does_not() {
        // los ojos de reptil (color de ojo del tocado) solo se ven de frente
        let eq = Equip::default();
        let eye = head_pal(eq.head).eye;
        let count = |v: View| hero_canvas(&eq, v, &f_idle(v, 0)).data.iter().filter(|c| **c == eye).count();
        assert!(count(View::Frente) >= 4, "de frente se ven los dos ojos");
        assert_eq!(count(View::Espaldas), 0, "de espaldas no hay cara");
    }

    #[test]
    fn the_feet_rest_on_the_anchor() {
        // el pie más bajo queda a 1–3 px del ancla en todas las poses de pie
        let eq = Equip::default();
        for v in [View::Frente, View::Espaldas] {
            let cv = hero_canvas(&eq, v, &f_idle(v, 0));
            let lowest = (0..cv.h).rev().find(|&y| (0..cv.w).any(|x| cv.opaque(x, y))).unwrap();
            assert!((lowest as f32 - FAY).abs() <= 3.0, "{v:?}: pie en y={lowest}, ancla en {FAY}");
        }
    }
}
