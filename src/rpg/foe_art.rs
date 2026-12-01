//! Enemigos en 4 direcciones (ticket 033).
//!
//! - **Esqueletos** (lancero, escudo, arquero): de lado se reutiliza el esqueleto del juego anterior
//!   (`sprites::skeleton_canvas`); de frente y de espaldas son vistas nuevas con las mismas piezas: huesos con
//!   volumen, taparrabo, cráneo con cuencas que brillan (amarillas al preparar), banda del color de su tipo, y
//!   lanza, chimalli o arco.
//! - **Murciélago** y **Tzitzimitl** flotan mirando a la cámara: de frente y de lado se usa su figura frontal
//!   del juego anterior; de espaldas, una vista nueva sin cara.
//!
//! Acciones: 0 caminar (4 cuadros), 1 preparar, 2 golpear, 3 recibir daño.

use std::f32::consts::{PI, TAU};

use macroquad::prelude::*;

use super::foe::FoeKind;
use super::hero_art::View;
use crate::art::hex;
use crate::canvas::{Canvas, Ramp, Spr};
use crate::sprites::{self, feather, pal, volume};

const W: i32 = 48;
const H: i32 = 48;
const AX: f32 = 24.0;
const AY: f32 = 45.0;

fn band(variant: u8) -> Color {
    match variant {
        1 => hex(0xd8a030),
        2 => hex(0x3a80c8),
        _ => hex(0xa82a2a),
    }
}

/// Esqueleto de frente o de espaldas. `variant`: 0 lancero, 1 escudo, 2 arquero.
pub fn skeleton_view(variant: u8, v: View, action: u8, i: usize) -> Canvas {
    let pl = pal();
    let bone = pl.bone;
    let bone_b = bone.dim(0.8);
    let back = v == View::Espaldas;
    let mut cv = Canvas::new(W, H);
    let ph = i as f32 / 4.0 * TAU;
    let walk = action == 0;
    let crouch = match action {
        1 => 1.5,
        3 => 0.8,
        _ => 0.0,
    };
    let hip = vec2(AX, AY - 15.0 + crouch - if walk { ph.sin().abs() * 0.6 } else { 0.0 });
    let sh = vec2(AX, hip.y - 9.0);
    let head = vec2(AX, sh.y - 5.5);
    let limb = |cv: &mut Canvas, a: Vec2, b: Vec2, r: &Ramp| {
        cv.capsule(a, b, 1.05, r);
        cv.ellipse_shaded(b.x, b.y, 1.4, 1.4, r);
    };
    // piernas
    let mut l = Canvas::new(W, H);
    for s in [-1.0f32, 1.0] {
        let lift = if walk && ((s > 0.0) == (ph.sin() > 0.0)) { ph.sin().abs() * 2.0 } else { 0.0 };
        let h = hip + vec2(s * 2.2, 0.0);
        let ank = vec2(AX + s * 3.0, AY - 1.5 - lift);
        let knee = h.lerp(ank, 0.5) + vec2(s * 0.6, 0.0);
        limb(&mut l, h, knee, &bone_b);
        limb(&mut l, knee, ank, &bone_b);
        l.capsule(ank, ank + vec2(0.0, 1.2), 1.0, &bone_b);
    }
    cv.blit(&l, 0, 0, true);
    // taparrabo, columna y costillas
    let cloth = if variant == 2 { Ramp::of(0x2a4a6a) } else { Ramp::of(0x6a1e26) };
    let mut t = Canvas::new(W, H);
    t.poly(&[hip + vec2(-4.0, -1.5), hip + vec2(4.0, -1.5), hip + vec2(3.0, 4.5), hip + vec2(0.5, 3.0), hip + vec2(-0.5, 5.5), hip + vec2(-3.5, 4.0)], cloth.m());
    t.bevel(&cloth);
    for y in (sh.y as i32 + 1)..(hip.y as i32) {
        t.ellipse_shaded(AX, y as f32 + 0.5, 1.1, 0.8, &bone);
    }
    let rib = sh + vec2(0.0, 3.0);
    let mut r = Canvas::new(W, H);
    r.ellipse_shaded(rib.x, rib.y, 4.8, 4.0, if back { &bone_b } else { &bone });
    for dy in [-1, 1, 3] {
        for x in (rib.x - 4.0) as i32..=(rib.x + 4.0) as i32 {
            if (x as f32 - rib.x).abs() > 0.8 {
                r.set_on(x, rib.y as i32 + dy, bone.d());
            }
        }
    }
    t.blit(&r, 0, 0, true);
    cv.blit(&t, 0, 0, true);
    // brazos y arma
    let (wl, wr): (Vec2, Vec2) = match (variant, action) {
        // mano del arma (izquierda de la pantalla de frente) y la otra
        (0, 1) => (vec2(-5.0, -3.0), vec2(6.0, 7.0)),
        (0, 2) => (vec2(-2.0, 12.0), vec2(6.0, 6.0)),
        (2, 1) => (vec2(-6.0, 4.0), vec2(6.0, 4.0)),
        (_, 3) => (vec2(-8.0, 2.0), vec2(8.0, 2.0)),
        _ => (vec2(-6.0, 8.0 + if walk { ph.sin() * 1.2 } else { 0.0 }), vec2(6.0, 8.0 - if walk { ph.sin() * 1.2 } else { 0.0 })),
    };
    let flip = if back { -1.0 } else { 1.0 };
    let (wl, wr) = (vec2(wl.x * flip, wl.y), vec2(wr.x * flip, wr.y));
    let shl = sh + vec2(-4.0 * flip, 1.0);
    let shr = sh + vec2(4.0 * flip, 1.0);
    let hand_w = sh + wl;
    let hand_o = sh + wr;
    let mut weapon = Canvas::new(W, H);
    match variant {
        0 => {
            // lanza vertical con punta de obsidiana; al preparar se echa atrás, al golpear apunta al frente
            let (a, b) = match action {
                1 => (hand_w + vec2(0.0, 6.0), hand_w + vec2(0.0, -14.0)),
                2 => (hand_w + vec2(0.0, -8.0), hand_w + vec2(0.0, 8.0)),
                _ => (hand_w + vec2(0.0, 7.0), hand_w + vec2(0.0, -13.0)),
            };
            weapon.line(a, b, pl.wood.m());
            let d = (b - a).normalize_or_zero();
            weapon.taper(b, b + d * 4.5, 1.6, 0.3, &pl.obsidian);
        }
        2 => {
            // arco tendido hacia la cámara (de frente) o hacia el fondo
            let c = (hand_w + hand_o) * 0.5 + vec2(0.0, -2.0);
            let pull = if action == 1 { 3.0 } else { 0.0 };
            let mut prev = c + vec2(-7.0, 0.0);
            for k in 1..=14 {
                let tt = k as f32 / 14.0;
                let q = c + vec2(-7.0 + tt * 14.0, -2.6 * (PI * tt).sin());
                weapon.capsule(prev, q, 0.7, &pl.wood);
                prev = q;
            }
            weapon.line(c + vec2(-7.0, 0.0), c + vec2(0.0, pull), pl.white.m());
            weapon.line(c + vec2(0.0, pull), c + vec2(7.0, 0.0), pl.white.m());
        }
        _ => {}
    }
    let mut arms = Canvas::new(W, H);
    for (s, hd) in [(shl, hand_w), (shr, hand_o)] {
        let el = s.lerp(hd, 0.5) + vec2((hd.x - s.x).signum() * 0.8, 0.0);
        limb(&mut arms, s, el, if back { &bone_b } else { &bone });
        limb(&mut arms, el, hd, if back { &bone_b } else { &bone });
    }
    if back {
        cv.blit(&weapon, 0, 0, true);
        cv.blit(&arms, 0, 0, true);
    } else {
        cv.blit(&arms, 0, 0, true);
        cv.blit(&weapon, 0, 0, true);
    }
    // cráneo
    let mut sk = Canvas::new(W, H);
    sk.ellipse(head.x, head.y, 4.6, 4.4, bone.m());
    if !back {
        sk.ellipse(head.x, head.y + 3.4, 3.0, 1.8, bone.m());
    }
    volume(&mut sk, head.x - 1.0, head.y - 1.0, 5.5, 5.5, if back { &bone_b } else { &bone });
    cv.blit(&sk, 0, 0, true);
    if !back {
        let glow = if action == 1 { hex(0xffe040) } else { hex(0xff3040) };
        for ex in [-1.8, 1.8] {
            cv.ellipse(head.x + ex, head.y + 0.2, 1.2, 1.4, hex(0x140a10));
            cv.set((head.x + ex) as i32, (head.y + 0.2) as i32, glow);
        }
        cv.set(head.x as i32, (head.y + 2.0) as i32, hex(0x140a10));
        for x in -2..=1 {
            cv.set((head.x + x as f32) as i32, (head.y + 3.6) as i32, bone.d());
        }
    }
    for x in (head.x - 4.6) as i32..=(head.x + 4.4) as i32 {
        cv.set_on(x, (head.y - 2.0) as i32, band(variant));
    }
    feather(&mut cv, head + vec2(0.0, -4.0), -1.57 + if back { 0.3 } else { -0.3 }, 7.0, 1.0, 1.2, &Ramp::of(0x2a2a3a), &Ramp::of(0xa82a2a), 0.3);
    if variant == 1 {
        // chimalli: de frente tapa el torso; de espaldas se ve su revés colgado del brazo
        let c = if back { hand_w + vec2(0.0, -2.0) } else { sh + vec2(-1.0, 5.0) + if action == 2 { vec2(0.0, 2.0) } else { Vec2::ZERO } };
        let mut s2 = Canvas::new(W, H);
        if back {
            s2.ellipse_shaded(c.x, c.y, 6.5, 7.0, &Ramp::of(0x6a4a2a));
            s2.line(c + vec2(-4.0, 0.0), c + vec2(4.0, 0.0), pl.wood.d());
        } else {
            s2.ellipse_shaded(c.x, c.y, 7.0, 7.5, &Ramp::of(0xd8a030));
            s2.ellipse(c.x, c.y, 5.0, 5.5, hex(0x1d7a62));
            s2.ellipse(c.x, c.y, 2.4, 2.6, hex(0xe6dcc0));
            for k in 0..5 {
                let p = c + vec2(-4.0 + k as f32 * 2.0, 7.0);
                s2.taper(p, p + vec2(0.0, 3.0), 1.0, 0.4, &Ramp::of(0x22c77a));
            }
        }
        cv.blit(&s2, 0, 0, true);
    }
    sprites::finish(&mut cv, hex(0xfff0d0));
    cv
}

/// Espalda del murciélago: alas abiertas sin cara.
fn bat_back(i: usize) -> Canvas {
    let mut cv = sprites::bat_canvas(i);
    // tapa los ojos y la boca con pelo: se ve la nuca
    let fur = Ramp::of(0x3a1f48);
    let c = vec2(20.0, 13.0);
    cv.ellipse_shaded(c.x, c.y - 2.0, 3.2, 3.6, &fur);
    cv
}

/// Espalda de la Tzitzimitl: melena de plumas y falda de estrellas, sin rostro.
fn tzitzi_back(i: usize) -> Canvas {
    let mut cv = sprites::tzitzi_canvas(i);
    let hairr = Ramp::hex4(0x2a0a3a, 0x5a1a7a, 0x8a3ab8, 0xc07ae8);
    let hd = vec2(24.0, 11.5);
    let mut h = Canvas::new(cv.w, cv.h);
    h.ellipse(hd.x, hd.y, 5.4, 6.0, hairr.m());
    volume(&mut h, hd.x, hd.y - 2.0, 6.0, 7.0, &hairr);
    cv.blit(&h, 0, 0, true);
    cv
}

// ---------------------------------------------------------------- bestias de los biomas (ticket 034)

/// Pelaje de una bestia de cuatro patas.
struct Beast {
    fur: Ramp,
    belly: Color,
    eye: Color,
    /// Tamaño relativo (el jaguar es más grande que el perro).
    k: f32,
    spots: bool,
    /// Cola terminada en mano (el Ahuízotl).
    hand_tail: bool,
}

fn beast_of(kind: FoeKind) -> Beast {
    match kind {
        FoeKind::Jaguar => Beast { fur: Ramp::hex4(0x5a3410, 0x9a6420, 0xd09a3a, 0xf0c870), belly: hex(0xf0e0b0), eye: hex(0x9aff40), k: 1.25, spots: true, hand_tail: false },
        FoeKind::Ahuizotl => Beast { fur: Ramp::hex4(0x060c16, 0x0e1c2e, 0x1c3248, 0x3a5a72), belly: hex(0x5a7a8a), eye: hex(0xff4040), k: 0.95, spots: false, hand_tail: true },
        _ => Beast { fur: Ramp::hex4(0x1a0e0a, 0x34201a, 0x543428, 0x7a5040), belly: hex(0x8a6a50), eye: hex(0xff3020), k: 1.0, spots: false, hand_tail: false },
    }
}

/// Bestia de cuatro patas en una vista. `action`: 0 caminar, 1 preparar (agazapada), 2 golpear (estirada), 3 daño.
fn beast(kind: FoeKind, v: Option<View>, action: u8, i: usize) -> Canvas {
    let b = beast_of(kind);
    let k = b.k;
    let mut cv = Canvas::new(W, H);
    let ph = i as f32 / 4.0 * TAU;
    let walk = action == 0;
    let crouch = match action {
        1 => 2.5,
        2 => -1.5,
        _ => 0.0,
    };
    let ground = AY - 1.0;
    let fur_b = b.fur.dim(0.8);
    let leg = |cv: &mut Canvas, top: Vec2, foot: Vec2, r: &Ramp| {
        cv.taper(top, foot, 1.6 * k, 1.0 * k, r);
        cv.ellipse_shaded(foot.x, foot.y, 1.3 * k, 0.9 * k, r);
    };
    match v {
        None => {
            // de lado, mirando a la derecha
            let body = vec2(AX - 1.0, ground - 9.0 * k + crouch);
            let stretch = if action == 2 { 4.0 } else { 0.0 };
            // patas traseras (oscuras) y delanteras
            for (n, (dx, off)) in [(-7.0, 0.0), (-5.0, PI), (6.0, PI), (8.0, 0.0)].iter().enumerate() {
                let sw = if walk { (ph + off).sin() * 2.5 } else if action == 2 { if n < 2 { -4.0 } else { 4.0 } } else { 0.0 };
                let top = body + vec2(dx * k + if n < 2 { -stretch } else { stretch }, 2.0);
                let foot = vec2(top.x + sw, ground - if action == 2 { 3.0 } else { 0.0 });
                leg(&mut cv, top, foot, if n % 2 == 1 { &fur_b } else { &b.fur });
            }
            // cola
            let tail = body + vec2(-10.0 * k - stretch, -1.0);
            let tip = tail + vec2(-6.0 * k, -4.0 + if walk { ph.sin() * 1.5 } else { 0.0 });
            cv.taper(tail, tip, 1.3 * k, 0.6 * k, &b.fur);
            if b.hand_tail {
                cv.ellipse_shaded(tip.x - 1.0, tip.y, 1.8, 1.8, &Ramp::hex4(0x3a2a2a, 0x6a4a40, 0x9a7060, 0xc09a80));
                for f in 0..3 {
                    cv.line(tip, tip + vec2(-2.5, -1.5 + f as f32 * 1.5), hex(0x9a7060));
                }
            }
            let mut bd = Canvas::new(W, H);
            bd.ellipse(body.x, body.y, (10.0 + stretch * 0.5) * k, 4.6 * k, b.fur.m());
            volume(&mut bd, body.x - 2.0, body.y - 2.0, 12.0 * k, 6.0 * k, &b.fur);
            if b.spots {
                sprites::rosettes(&mut bd, &b.fur);
            }
            bd.line(body + vec2(-7.0 * k, 3.6 * k), body + vec2(6.0 * k, 3.6 * k), b.belly);
            cv.blit(&bd, 0, 0, true);
            // cabeza, orejas y hocico
            let head = body + vec2(11.0 * k + stretch, -4.0 * k + if action == 1 { 2.0 } else { 0.0 });
            cv.taper(body + vec2(7.0 * k, -1.0), head, 3.0 * k, 2.6 * k, &b.fur);
            cv.ellipse_shaded(head.x, head.y, 3.6 * k, 3.0 * k, &b.fur);
            cv.taper(head + vec2(1.5, 0.8), head + vec2(5.0 * k, 1.4), 1.9 * k, 1.2 * k, &b.fur);
            cv.poly(&[head + vec2(-2.0, -1.5), head + vec2(-1.6, -5.5 * k), head + vec2(0.6, -2.0)], b.fur.m());
            cv.set((head.x + 1.0) as i32, (head.y - 0.8) as i32, b.eye);
            if action >= 1 {
                // fauces abiertas con colmillos
                cv.line(head + vec2(2.0, 2.4), head + vec2(5.0 * k, 3.0), hex(0x5a0c14));
                cv.set((head.x + 4.0 * k) as i32, (head.y + 2.6) as i32, WHITE);
            }
        }
        Some(view) => {
            let back = view == View::Espaldas;
            let chest = vec2(AX, ground - 8.0 * k + crouch);
            // patas: delanteras al frente (o traseras de espaldas)
            for s in [-1.0f32, 1.0] {
                let lift = if walk && ((s > 0.0) == (ph.sin() > 0.0)) { ph.sin().abs() * 2.0 } else { 0.0 };
                let top = chest + vec2(s * 4.0 * k, 2.0);
                leg(&mut cv, top, vec2(top.x + s * 0.5, ground - lift), &b.fur);
                // las otras dos asoman detrás
                let top2 = chest + vec2(s * 5.5 * k, -1.0);
                leg(&mut cv, top2, vec2(top2.x + s, ground - 2.0 - lift * 0.5), &fur_b);
            }
            let mut bd = Canvas::new(W, H);
            bd.ellipse(chest.x, chest.y, 6.5 * k, 6.0 * k, b.fur.m());
            volume(&mut bd, chest.x - 1.0, chest.y - 2.0, 8.0 * k, 8.0 * k, if back { &fur_b } else { &b.fur });
            if b.spots {
                sprites::rosettes(&mut bd, &b.fur);
            }
            if !back {
                bd.ellipse(chest.x, chest.y + 1.5, 3.0 * k, 3.8 * k, b.belly);
            }
            cv.blit(&bd, 0, 0, true);
            if back {
                // grupa y cola levantada
                let tip = chest + vec2(if walk { ph.sin() * 2.0 } else { 0.0 }, -12.0 * k);
                cv.taper(chest + vec2(0.0, -3.0), tip, 1.4 * k, 0.6 * k, &b.fur);
                if b.hand_tail {
                    cv.ellipse_shaded(tip.x, tip.y - 1.0, 1.8, 1.8, &Ramp::hex4(0x3a2a2a, 0x6a4a40, 0x9a7060, 0xc09a80));
                }
            }
            let head = chest + vec2(0.0, if back { -6.0 * k } else { -5.0 * k } + if action == 1 { 2.0 } else { 0.0 });
            let mut hd = Canvas::new(W, H);
            hd.ellipse(head.x, head.y, 4.4 * k, 3.8 * k, b.fur.m());
            if !back {
                hd.ellipse(head.x, head.y + 2.6 * k, 2.4 * k, 1.8 * k, b.fur.l());
            }
            volume(&mut hd, head.x - 1.0, head.y - 1.0, 5.0 * k, 5.0 * k, if back { &fur_b } else { &b.fur });
            if b.spots {
                sprites::rosettes(&mut hd, &b.fur);
            }
            cv.blit(&hd, 0, 0, true);
            for s in [-1.0f32, 1.0] {
                cv.poly(&[head + vec2(s * 2.0, -2.5 * k), head + vec2(s * 4.2 * k, -6.5 * k), head + vec2(s * 4.4 * k, -2.0)], b.fur.m());
                if !back {
                    cv.set((head.x + s * 1.8 * k) as i32, (head.y - 0.6) as i32, b.eye);
                }
            }
            if !back {
                cv.set(head.x as i32, (head.y + 2.4 * k) as i32, hex(0x0a0606));
                if action >= 1 {
                    cv.line(head + vec2(-1.6 * k, 3.8 * k), head + vec2(1.6 * k, 3.8 * k), hex(0x5a0c14));
                    for s in [-1.0f32, 1.0] {
                        cv.set((head.x + s * 1.2 * k) as i32, (head.y + 4.4 * k) as i32, WHITE);
                    }
                }
            }
        }
    }
    sprites::finish(&mut cv, hex(0xffe0c0));
    cv
}

/// Itztli: rueda de navajas de obsidiana que gira (igual desde todos lados).
fn itztli(action: u8, i: usize) -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(W, H);
    let c = vec2(AX, AY - 12.0 + if action == 1 { 1.0 } else { 0.0 });
    let spin = i as f32 * 0.4 + if action == 2 { 0.9 } else { 0.0 };
    for n in 0..8 {
        let a = spin + n as f32 * TAU / 8.0;
        let d = vec2(a.cos(), a.sin());
        let tip = c + d * 12.0;
        cv.taper(c + d * 5.0, tip, 2.2, 0.3, &pl.obsidian);
        cv.set_on(tip.x as i32, tip.y as i32, pl.obsidian.l());
    }
    cv.ellipse_shaded(c.x, c.y, 6.0, 6.0, &Ramp::hex4(0x2a1a10, 0x4a3020, 0x6e4a30, 0x96704a));
    // ojo del cerro de navajas
    let eye = if action == 1 { hex(0xffe040) } else { hex(0x3ef0a0) };
    cv.ellipse(c.x, c.y, 2.2, 2.2, hex(0x0a0806));
    cv.set(c.x as i32, c.y as i32, eye);
    cv.set(c.x as i32 - 1, c.y as i32, eye);
    sprites::finish(&mut cv, hex(0xc0f0e0));
    cv
}

/// Remolino de viento con la máscara de pico de Ehécatl en el centro (de espaldas, sin máscara).
fn remolino(back: bool, action: u8, i: usize) -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(W, H);
    let c = vec2(AX, AY - 18.0);
    let wind = Ramp::hex4(0x6a8aa8, 0xa8c4dc, 0xd8ecf8, 0xffffff);
    let t = i as f32 * 0.5;
    let grow = if action == 1 { 1.15 } else if action == 2 { 1.3 } else { 1.0 };
    for ring in 0..4 {
        let r0 = (3.0 + ring as f32 * 3.2) * grow;
        for k in 0..18 {
            let a0 = t * (1.0 + ring as f32 * 0.3) + k as f32 * 0.35 + ring as f32;
            if k % 6 > 3 {
                continue;
            }
            let p0 = c + vec2(a0.cos() * r0, a0.sin() * r0 * 0.55 + ring as f32 * 2.5);
            let p1 = c + vec2((a0 + 0.35).cos() * r0, (a0 + 0.35).sin() * r0 * 0.55 + ring as f32 * 2.5);
            cv.taper(p0, p1, 1.1, 0.8, &wind);
        }
    }
    // embudo hacia el suelo
    for k in 0..6 {
        let y = c.y + 10.0 + k as f32 * 2.0;
        let w = (6.0 - k as f32) * grow;
        cv.line(vec2(c.x - w + (t + k as f32).sin(), y), vec2(c.x + w + (t + k as f32).sin(), y), wind.s());
    }
    if !back {
        let mut m = Canvas::new(W, H);
        m.ellipse(c.x, c.y, 3.4, 3.0, pl.red.m());
        m.poly(&[c + vec2(-1.6, 1.0), c + vec2(1.6, 1.0), c + vec2(0.0, 5.0)], pl.red.m());
        volume(&mut m, c.x - 1.0, c.y - 1.0, 4.0, 4.0, &pl.red);
        cv.blit(&m, 0, 0, true);
        let eye = if action == 1 { hex(0xffe040) } else { hex(0x101010) };
        cv.set(c.x as i32 - 1, c.y as i32 - 1, eye);
        cv.set(c.x as i32 + 1, c.y as i32 - 1, eye);
    }
    sprites::finish(&mut cv, hex(0xe0f4ff));
    cv
}

/// Tepetl, el cerro que choca (guardián del nivel 2): gólem de peñascos con ojos de jade. 64×64, ancla en los pies.
/// `action`: 0 caminar, 1 preparar (brazos arriba), 2 golpear (brazos al suelo), 3 daño.
fn golem(back: bool, side: bool, action: u8, i: usize) -> Canvas {
    let mut cv = Canvas::new(64, 64);
    let base = vec2(32.0, 61.0);
    let rock = Ramp::hex4(0x2a2026, 0x4a3a40, 0x6e5a5e, 0x9a8486);
    let moss = Ramp::hex4(0x1a2a1a, 0x2e4a2a, 0x4a6e3a, 0x7a9a5a);
    let sway = if action == 0 { (i as f32 / 4.0 * TAU).sin() * 1.2 } else { 0.0 };
    let lift = match action {
        1 => -12.0,
        2 => 8.0,
        _ => 0.0,
    };
    let boulder = |cv: &mut Canvas, c: Vec2, rx: f32, ry: f32, r: &Ramp| {
        let mut b = Canvas::new(64, 64);
        b.ellipse(c.x, c.y, rx, ry, r.m());
        volume(&mut b, c.x - rx * 0.3, c.y - ry * 0.4, rx * 1.2, ry * 1.2, r);
        // grietas
        b.recolor(|x, y, col| if (x * 3 + y * 5) % 11 == 0 { r.d() } else { col });
        cv.blit(&b, 0, 0, true);
    };
    // piernas
    for s in [-1.0f32, 1.0] {
        let step = if action == 0 && ((s > 0.0) == i.is_multiple_of(2)) { 1.5 } else { 0.0 };
        boulder(&mut cv, base + vec2(s * 9.0, -6.0 - step), 6.0, 6.5, &rock);
    }
    // torso
    let body = base + vec2(sway, -24.0);
    boulder(&mut cv, body, 16.0, 13.0, &rock);
    // musgo encima
    let mut m = Canvas::new(64, 64);
    m.ellipse(body.x - 2.0, body.y - 9.0, 11.0, 4.0, moss.m());
    volume(&mut m, body.x - 4.0, body.y - 11.0, 12.0, 5.0, &moss);
    cv.blit(&m, 0, 0, true);
    // brazos
    for s in [-1.0f32, 1.0] {
        let sh = body + vec2(s * 15.0, -4.0);
        let hand = if side { sh + vec2(s * 4.0 + 6.0, 14.0 + lift) } else { sh + vec2(s * 6.0, 14.0 + lift) };
        boulder(&mut cv, sh.lerp(hand, 0.5), 5.0, 6.0, &rock);
        boulder(&mut cv, hand, 6.5, 6.0, &rock);
    }
    // cabeza
    let head = body + vec2(if side { 6.0 } else { 0.0 }, -15.0);
    boulder(&mut cv, head, 8.0, 7.0, &rock);
    if !back {
        let eye = if action == 1 { hex(0xffe040) } else { hex(0x3ef0a0) };
        for dx in [-3.0f32, 3.0] {
            if side && dx < 0.0 {
                continue;
            }
            cv.ellipse(head.x + dx, head.y, 1.6, 1.3, eye);
        }
        cv.line(head + vec2(-3.0, 3.5), head + vec2(3.0, 3.5), hex(0x140c10));
    }
    sprites::finish(&mut cv, hex(0xe0f0d0));
    cv
}

/// Lienzos de un tipo para una vista: (caminar ×4, preparar, golpear, daño) y su ancla.
pub fn canvases(kind: FoeKind, v: Option<View>) -> (Vec<Canvas>, Canvas, Canvas, Canvas, Vec2) {
    let variant = match kind {
        FoeKind::Escudo => 1,
        FoeKind::Arquero => 2,
        _ => 0,
    };
    match kind {
        // jefes mayores: su figura grande del juego anterior, igual desde todas las vistas (ticket 044)
        FoeKind::Tezcatlipoca => {
            let p = |breath: f32, plume: f32| sprites::P { breath, plume, wang: -1.2, af: (0.5, 1.2), ab: (0.2, 0.4), ..sprites::P::default() };
            let windup = sprites::P { lean: -1.0, af: (-2.5, 0.4), ab: (0.5, 0.5), wang: -2.0, ..sprites::P::default() };
            let strike = sprites::P { lean: 3.0, lf: (0.6, 0.6), lb: (-0.6, 0.6), af: (1.5, 0.1), ab: (-1.2, 0.4), wang: 0.0, plume: -2.0, ..sprites::P::default() };
            let walk = [(0.0, 0.0), (1.5, 1.0), (0.0, 0.0), (1.5, -1.0)].iter().map(|(b, pl)| sprites::boss_canvas(&p(*b, *pl), false)).collect();
            (walk, sprites::boss_canvas(&windup, false), sprites::boss_canvas(&strike, false), sprites::boss_canvas(&sprites::P { plume: 2.0, wang: -1.6, ..sprites::P::default() }, true), vec2(sprites::BOSS_AX, sprites::BOSS_AY))
        }
        FoeKind::Itzpapalotl => {
            let walk = [-1.0, 0.0, 1.0, 0.0].iter().map(|f| sprites::itzpapalotl_canvas(*f, false, false)).collect();
            (walk, sprites::itzpapalotl_canvas(0.6, true, false), sprites::itzpapalotl_canvas(0.3, false, true), sprites::itzpapalotl_canvas(0.0, false, false), vec2(sprites::BOSS_AX, sprites::BOSS_AY))
        }
        FoeKind::Mictlantecuhtli => {
            let m = |breath: f32, arms: f32| sprites::mictlantecuhtli_canvas(&sprites::P { breath, ..sprites::P::default() }, arms);
            ((0..4).map(|i| m(if i % 2 == 1 { 1.5 } else { 0.0 }, 0.0)).collect(), m(0.0, 0.5), m(0.0, 1.0), m(1.5, 0.0), vec2(sprites::BOSS_AX, sprites::BOSS_AY))
        }
        FoeKind::GuardianCerro => {
            let (back, side) = (v == Some(View::Espaldas), v.is_none());
            ((0..4).map(|i| golem(back, side, 0, i)).collect(), golem(back, side, 1, 0), golem(back, side, 2, 0), golem(back, side, 3, 1), vec2(32.0, 61.0))
        }
        FoeKind::Perro | FoeKind::Jaguar | FoeKind::Ahuizotl => ((0..4).map(|i| beast(kind, v, 0, i)).collect(), beast(kind, v, 1, 0), beast(kind, v, 2, 0), beast(kind, v, 3, 1), vec2(AX, AY)),
        FoeKind::Itztli => ((0..4).map(|i| itztli(0, i)).collect(), itztli(1, 0), itztli(2, 2), itztli(3, 1), vec2(AX, AY)),
        FoeKind::Remolino => {
            let back = v == Some(View::Espaldas);
            ((0..4).map(|i| remolino(back, 0, i)).collect(), remolino(back, 1, 0), remolino(back, 2, 1), remolino(back, 3, 2), vec2(AX, AY))
        }
        FoeKind::Murcielago | FoeKind::Tzitzimitl => {
            let back = v == Some(View::Espaldas);
            let f = |i: usize| match (kind, back) {
                (FoeKind::Murcielago, false) => sprites::bat_canvas(i),
                (FoeKind::Murcielago, true) => bat_back(i),
                (_, false) => sprites::tzitzi_canvas(i),
                (_, true) => tzitzi_back(i),
            };
            let anchor = if kind == FoeKind::Murcielago { vec2(20.0, 26.0) } else { vec2(24.0, 44.0) };
            ((0..4).map(f).collect(), f(1), f(3), f(2), anchor)
        }
        _ => match v {
            Some(view) => ((0..4).map(|i| skeleton_view(variant, view, 0, i)).collect(), skeleton_view(variant, view, 1, 0), skeleton_view(variant, view, 2, 0), skeleton_view(variant, view, 3, 1), vec2(AX, AY)),
            None => (
                (0..4).map(|i| sprites::skeleton_canvas(i, variant, 0)).collect(),
                sprites::skeleton_canvas(0, variant, 1),
                sprites::skeleton_canvas(0, variant, if variant == 2 { 1 } else { 2 }),
                sprites::skeleton_canvas(1, variant, 3),
                vec2(20.0, 42.0),
            ),
        },
    }
}

pub struct FoeDir {
    pub walk: Vec<Spr>,
    pub windup: Spr,
    pub strike: Spr,
    pub hurt: Spr,
}

/// Sprites de un tipo: de frente, de espaldas y de lado (derecha; la izquierda es espejo).
pub struct FoeSprites {
    pub frente: FoeDir,
    pub espaldas: FoeDir,
    pub lado: FoeDir,
}

fn dir_sprites(kind: FoeKind, v: Option<View>) -> FoeDir {
    let (walk, w, s, h, a) = canvases(kind, v);
    let spr = |c: &Canvas| Spr::new(c, a.x, a.y);
    FoeDir { walk: walk.iter().map(spr).collect(), windup: spr(&w), strike: spr(&s), hurt: spr(&h) }
}

impl FoeSprites {
    pub fn new(kind: FoeKind) -> FoeSprites {
        FoeSprites { frente: dir_sprites(kind, Some(View::Frente)), espaldas: dir_sprites(kind, Some(View::Espaldas)), lado: dir_sprites(kind, None) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpg::foe::ENEMY_KINDS;

    #[test]
    fn every_enemy_has_non_empty_frames_in_every_view() {
        for k in ENEMY_KINDS {
            for v in [Some(View::Frente), Some(View::Espaldas), None] {
                let (walk, w, s, h, _) = canvases(k, v);
                assert_eq!(walk.len(), 4);
                for c in walk.iter().chain([&w, &s, &h]) {
                    assert!(c.data.iter().filter(|p| p.a > 0.5).count() > 120, "{k:?} {v:?}: cuadro casi vacío");
                }
            }
            // de frente y de espaldas se ven distintos (la rueda de navajas es igual por todos lados)
            let f = canvases(k, Some(View::Frente)).0;
            let b = canvases(k, Some(View::Espaldas)).0;
            if k != FoeKind::Itztli {
                assert_ne!(f[0].data, b[0].data, "{k:?}: frente y espalda iguales");
            }
            // los cuadros de caminar cambian
            assert_ne!(f[0].data, f[1].data, "{k:?}: no se anima");
        }
    }

    #[test]
    fn the_major_bosses_have_their_art_with_distinct_poses() {
        for k in [FoeKind::Tezcatlipoca, FoeKind::Itzpapalotl, FoeKind::Mictlantecuhtli] {
            let (walk, w, st, h, _) = canvases(k, None);
            for c in walk.iter().chain([&w, &st, &h]) {
                assert!(c.data.iter().filter(|p| p.a > 0.5).count() > 1500, "{k:?}");
            }
            assert_ne!(w.data, st.data, "{k:?}: preparar y golpear se distinguen");
        }
    }

    #[test]
    fn the_hill_guardian_has_its_own_art() {
        for v in [Some(View::Frente), Some(View::Espaldas), None] {
            let (walk, w, st, h, a) = canvases(FoeKind::GuardianCerro, v);
            assert_eq!(a, vec2(32.0, 61.0));
            for c in walk.iter().chain([&w, &st, &h]) {
                assert!(c.data.iter().filter(|p| p.a > 0.5).count() > 600);
            }
            assert_ne!(walk[0].data, walk[1].data);
        }
    }

    #[test]
    fn skeleton_eyes_turn_yellow_while_winding_up() {
        let yellow = hex(0xffe040);
        let count = |c: &Canvas| c.data.iter().filter(|p| **p == yellow).count();
        assert!(count(&skeleton_view(0, View::Frente, 1, 0)) >= 2);
        assert_eq!(count(&skeleton_view(0, View::Frente, 0, 0)), 0);
    }
}
