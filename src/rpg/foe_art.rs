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

/// Lienzos de un tipo para una vista: (caminar ×4, preparar, golpear, daño) y su ancla.
pub fn canvases(kind: FoeKind, v: Option<View>) -> (Vec<Canvas>, Canvas, Canvas, Canvas, Vec2) {
    let variant = match kind {
        FoeKind::Escudo => 1,
        FoeKind::Arquero => 2,
        _ => 0,
    };
    match kind {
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
            // de frente y de espaldas se ven distintos
            let f = canvases(k, Some(View::Frente)).0;
            let b = canvases(k, Some(View::Espaldas)).0;
            assert_ne!(f[0].data, b[0].data, "{k:?}: frente y espalda iguales");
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
