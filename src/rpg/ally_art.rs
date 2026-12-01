//! Arte de los compañeros humanos en 4 direcciones (ticket 047, D de arte de `docs/definiciones/rpg-cenital.md`).
//!
//! Una sola figura procedural con tres vistas (frente, espaldas y lado; el otro lado es el espejo) que se viste
//! según el personaje:
//!
//! - **Cihuacóatl:** huipil y enagua blancos con escamas de serpiente, mandíbula descarnada pintada, tocado de
//!   plumas de águila y bastón de hueso para moler.
//! - **Guerrero águila:** traje de plumas pardas, yelmo de cabeza de águila con el pico abierto, rodela con
//!   flecos de plumas y átlatl.
//! - **Mictecacíhuatl:** la señora del Mictlán: rostro de calavera, cabello negro largo con ornamentos de hueso
//!   y falda negra con huesos cruzados.
//!
//! También hace los **retratos de diálogo** (64×64): la cabeza de la vista de frente, ampliada sobre un fondo
//! del color del personaje.

use macroquad::prelude::*;

use super::hero_art::{arm, leg};
use super::party::AllyKind;
use crate::art::hex;
use crate::canvas::{Canvas, Ramp, Spr};
use crate::sprites::{feather, pal, scales, volume, Pal};

const W: i32 = 64;
const H: i32 = 64;
pub const AX: f32 = 32.0;
pub const AY: f32 = 60.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Frente,
    Espaldas,
    /// Mirando a la derecha de la pantalla.
    Lado,
}

/// Pose de un cuadro.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub bob: f32,
    pub breath: f32,
    /// Zancada: + adelanta el pie de la derecha de la pantalla (o el de enfrente, de lado).
    pub stride: f32,
    /// Golpe: 0 en reposo, 1 con el brazo extendido.
    pub strike: f32,
}

pub fn idle(i: usize) -> Pose {
    Pose { breath: (i % 2) as f32 * 0.6, ..Default::default() }
}

pub fn walk(i: usize) -> Pose {
    let s = [1.0, 0.0, -1.0, 0.0][i % 4];
    Pose { bob: if i % 2 == 1 { -0.8 } else { 0.0 }, stride: s, ..Default::default() }
}

pub fn strike() -> Pose {
    Pose { strike: 1.0, ..Default::default() }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Head {
    Cihua,
    Aguila,
    Calavera,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Held {
    Baston,
    RodelaAtlatl,
    Nada,
}

struct Look {
    skin: Ramp,
    /// Enagua o falda hasta los tobillos (las señoras); si no, braguero y piernas a la vista.
    skirt: Option<Ramp>,
    top: Ramp,
    trim: Ramp,
    head: Head,
    held: Held,
}

fn look(k: AllyKind, pl: &Pal) -> Look {
    let white = Ramp::hex4(0x8a8478, 0xc4bcae, 0xe8e2d4, 0xfffaf0);
    match k {
        AllyKind::Cihuacoatl => Look { skin: pl.skin, skirt: Some(white), top: white, trim: pl.red, head: Head::Cihua, held: Held::Baston },
        AllyKind::Aguila => Look {
            skin: pl.skin,
            skirt: None,
            top: Ramp::hex4(0x3a2414, 0x6a4424, 0x94683a, 0xc49a5e),
            trim: pl.gold,
            head: Head::Aguila,
            held: Held::RodelaAtlatl,
        },
        // Mictecacíhuatl (y cualquier otro): piel de hueso, falda negra
        _ => Look {
            skin: pl.bone,
            skirt: Some(Ramp::hex4(0x0c0a10, 0x1c1822, 0x2e2834, 0x463e4a)),
            top: Ramp::hex4(0x1a1420, 0x2e2436, 0x463a50, 0x62546c),
            trim: pl.bone,
            head: Head::Calavera,
            held: Held::Nada,
        },
    }
}

/// Un cuadro de un compañero.
pub fn canvas(k: AllyKind, v: View, p: Pose) -> Canvas {
    let pl = pal();
    let lk = look(k, &pl);
    let mut cv = Canvas::new(W, H);
    let hip = vec2(AX, AY - 18.0 + p.bob);
    let sh = vec2(AX, hip.y - 11.0 + p.breath * 0.5);
    let hc = vec2(AX, sh.y - 7.0);
    match v {
        View::Lado => side(&mut cv, &pl, &lk, hip, sh, hc, p),
        _ => front_back(&mut cv, &pl, &lk, hip, sh, hc, p, v == View::Espaldas),
    }
    cv.outline_lit();
    cv.rim(vec2(0.0, -1.0), Color::new(1.0, 0.95, 0.85, 1.0), 0.3);
    cv
}

#[allow(clippy::too_many_arguments)]
fn front_back(cv: &mut Canvas, pl: &Pal, lk: &Look, hip: Vec2, sh: Vec2, hc: Vec2, p: Pose, back: bool) {
    let dim = |r: &Ramp| if back { r.dim(0.85) } else { *r };
    let skin = dim(&lk.skin);
    // detrás de todo: tocado de plumas (Cihuacóatl de frente) o cabello largo (Mictecacíhuatl)
    if lk.head == Head::Cihua && !back {
        cihua_feathers(cv, hc);
    }
    if lk.head == Head::Calavera {
        let mut h = Canvas::new(W, H);
        h.poly(&[hc + vec2(-5.5, -2.0), hc + vec2(5.5, -2.0), sh + vec2(6.5, 10.0), sh + vec2(-6.5, 10.0)], pl.hair.m());
        h.bevel(&pl.hair);
        cv.blit(&h, 0, 0, true);
    }
    // piernas y pies
    let lift = |s: f32| (p.stride * s).max(0.0) * 2.0;
    match &lk.skirt {
        Some(sk) => {
            for s in [-1.0f32, 1.0] {
                cv.ellipse_shaded(AX + s * 2.8, AY - 0.5 - lift(s), 1.8, 1.0, &pl.sandal);
            }
            let sk = dim(sk);
            let sway = p.stride * 0.8;
            let mut l = Canvas::new(W, H);
            l.poly(&[hip + vec2(-5.5, -2.0), hip + vec2(5.5, -2.0), vec2(AX + 7.5 + sway, AY - 1.0), vec2(AX - 7.5 + sway, AY - 1.0)], sk.m());
            volume(&mut l, AX - 1.0, hip.y + 6.0, 9.0, 14.0, &sk);
            if lk.head == Head::Cihua {
                scales(&mut l, hip.y as i32, 4, 3);
            }
            cv.blit(&l, 0, 0, true);
            for x in (AX - 7.5 + sway) as i32..=(AX + 7.5 + sway) as i32 {
                cv.set(x, AY as i32 - 2, lk.trim.m());
            }
            if lk.head == Head::Calavera {
                // huesos cruzados bordados en la falda
                for (a, b) in [(vec2(-3.0, 4.0), vec2(3.0, 9.0)), (vec2(3.0, 4.0), vec2(-3.0, 9.0))] {
                    cv.line(hip + a, hip + b, pl.bone.l());
                }
            }
        }
        None => {
            let mut l = Canvas::new(W, H);
            leg(&mut l, pl, hip + vec2(-3.0, 0.0), vec2(AX - 3.4, AY - 2.0 - lift(-1.0)), 0.0, &skin, back);
            leg(&mut l, pl, hip + vec2(3.0, 0.0), vec2(AX + 3.4, AY - 2.0 - lift(1.0)), 0.0, &skin, back);
            cv.blit(&l, 0, 0, true);
        }
    }
    // torso: huipil o traje de plumas
    let top = dim(&lk.top);
    let mut t = Canvas::new(W, H);
    t.poly(&[sh + vec2(-6.0, 0.0), sh + vec2(6.0, 0.0), hip + vec2(6.0, 0.0), hip + vec2(-6.0, 0.0)], top.m());
    volume(&mut t, sh.x - 1.0, sh.y + 5.0, 8.0, 9.0, &top);
    if lk.head == Head::Aguila {
        // plumas del traje: hileras de escamas claras
        for row in 0..3 {
            for k in 0..4 {
                t.set((sh.x - 4.5 + k as f32 * 3.0 + (row % 2) as f32 * 1.5) as i32, (sh.y + 3.0 + row as f32 * 3.0) as i32, top.l());
            }
        }
    }
    cv.blit(&t, 0, 0, true);
    for x in (hip.x - 6.0) as i32..=(hip.x + 6.0) as i32 {
        cv.set(x, hip.y as i32 - 1, lk.trim.m());
    }
    if lk.skirt.is_none() {
        // braguero blanco
        let white = Ramp::hex4(0x8a8478, 0xc4bcae, 0xe8e2d4, 0xfffaf0);
        cv.poly(&[hip + vec2(-1.8, 0.0), hip + vec2(1.8, 0.0), hip + vec2(1.4, 6.0), hip + vec2(-1.4, 6.0)], white.dim(if back { 0.85 } else { 1.0 }).s());
    }
    // brazos: el de la mano del arma golpea hacia arriba y abajo
    let swing = p.stride * 1.5;
    let weapon_hand = if p.strike > 0.0 { sh + vec2(7.0, -6.0 + p.strike * 2.0) } else { sh + vec2(8.0, 12.5 - swing) };
    let other_hand = sh + vec2(-8.0, 12.5 + swing);
    let (wh, oh) = if back { (sh + vec2(-(weapon_hand - sh).x, (weapon_hand - sh).y), sh + vec2(-(other_hand - sh).x, (other_hand - sh).y)) } else { (weapon_hand, other_hand) };
    for (s, hand) in [(-1.0f32, oh), (1.0, wh)] {
        let s = if back { -s } else { s };
        let mut l = Canvas::new(W, H);
        arm(&mut l, sh + vec2(s * 6.0, 1.0), hand, &skin, &dim(&pl.gold), &dim(&pl.jade));
        cv.blit(&l, 0, 0, true);
    }
    // cabeza
    let mut l = Canvas::new(W, H);
    if back {
        head_back(&mut l, pl, lk, hc);
    } else {
        head_front(&mut l, pl, lk, hc);
    }
    cv.blit(&l, 0, 0, true);
    if lk.head == Head::Cihua && back {
        cihua_feathers(cv, hc);
    }
    // lo que llevan en las manos
    held(cv, pl, lk, wh, oh, back, false);
}

fn side(cv: &mut Canvas, pl: &Pal, lk: &Look, hip: Vec2, sh: Vec2, hc: Vec2, p: Pose) {
    let far = lk.skin.dim(0.8);
    // cabello largo de Mictecacíhuatl cae por la espalda
    if lk.head == Head::Calavera {
        let mut h = Canvas::new(W, H);
        h.poly(&[hc + vec2(-5.0, -3.0), hc + vec2(1.0, -4.0), sh + vec2(-1.0, 12.0), sh + vec2(-6.5, 12.0)], pl.hair.m());
        h.bevel(&pl.hair);
        cv.blit(&h, 0, 0, true);
    }
    if lk.head == Head::Cihua {
        // plumas hacia atrás
        let eagle = Ramp::hex4(0x8a8490, 0xc8c4cc, 0xeeeaf0, 0xffffff);
        let tip = Ramp::hex4(0x2a2630, 0x4a4652, 0x6a6672, 0x8a8692);
        for k in 0..4 {
            feather(cv, hc + vec2(-2.0, -3.0), -2.2 - k as f32 * 0.25, 12.0, 1.0, 1.6, &eagle, &tip, 0.3);
        }
    }
    let st = p.stride * 4.0;
    match &lk.skirt {
        Some(sk) => {
            cv.ellipse_shaded(AX + st * 0.5 + 1.5, AY - 0.5, 2.2, 1.0, &pl.sandal);
            cv.ellipse_shaded(AX - st * 0.5 + 0.5, AY - 0.5, 2.2, 1.0, &pl.sandal.dim(0.8));
            let mut l = Canvas::new(W, H);
            l.poly(&[hip + vec2(-3.5, -2.0), hip + vec2(4.0, -2.0), vec2(AX + 5.0 + st * 0.3, AY - 1.0), vec2(AX - 5.0 - st * 0.3, AY - 1.0)], sk.m());
            volume(&mut l, AX, hip.y + 6.0, 6.0, 14.0, sk);
            if lk.head == Head::Cihua {
                scales(&mut l, hip.y as i32, 4, 3);
            }
            cv.blit(&l, 0, 0, true);
            for x in (AX - 5.0 - st * 0.3) as i32..=(AX + 5.0 + st * 0.3) as i32 {
                cv.set(x, AY as i32 - 2, lk.trim.m());
            }
        }
        None => {
            let mut l = Canvas::new(W, H);
            leg(&mut l, pl, hip + vec2(-0.5, 0.0), vec2(AX - st, AY - 2.0), 0.0, &far, false);
            cv.blit(&l, 0, 0, true);
            let mut l = Canvas::new(W, H);
            leg(&mut l, pl, hip + vec2(0.5, 0.0), vec2(AX + st, AY - 2.0), 0.0, &lk.skin, false);
            cv.blit(&l, 0, 0, true);
        }
    }
    // rodela en el brazo lejano (por delante del pecho, vista de canto)
    let mut t = Canvas::new(W, H);
    t.ellipse(sh.x, sh.y + 5.5, 4.2, 6.5, lk.top.m());
    volume(&mut t, sh.x, sh.y + 5.0, 4.5, 8.0, &lk.top);
    cv.blit(&t, 0, 0, true);
    for x in (hip.x - 4.0) as i32..=(hip.x + 4.0) as i32 {
        cv.set(x, hip.y as i32 - 1, lk.trim.m());
    }
    let mut l = Canvas::new(W, H);
    head_side(&mut l, pl, lk, hc);
    cv.blit(&l, 0, 0, true);
    // brazo cercano: se balancea al caminar y se extiende al frente al golpear
    let hand = if p.strike > 0.0 { sh + vec2(11.0, 3.0) } else { sh + vec2(p.stride * 3.0, 12.0) };
    let mut l = Canvas::new(W, H);
    arm(&mut l, sh + vec2(0.5, 1.0), hand, &lk.skin, &pl.gold, &pl.jade);
    cv.blit(&l, 0, 0, true);
    held(cv, pl, lk, hand, sh + vec2(2.5, 9.0), false, true);
}

fn cihua_feathers(cv: &mut Canvas, hc: Vec2) {
    let eagle = Ramp::hex4(0x8a8490, 0xc8c4cc, 0xeeeaf0, 0xffffff);
    let tip = Ramp::hex4(0x2a2630, 0x4a4652, 0x6a6672, 0x8a8692);
    for k in 0..7i32 {
        let th = -2.6 + k as f32 * 0.34;
        feather(cv, hc + vec2(0.0, -3.0), th, 12.0 + (3 - (k - 3).abs()) as f32 * 1.5, 1.0, 1.7, &eagle, &tip, 0.3);
    }
}

fn head_front(cv: &mut Canvas, pl: &Pal, lk: &Look, hc: Vec2) {
    match lk.head {
        Head::Calavera => {
            // calavera: hueso con cuencas negras, nariz y dientes
            cv.ellipse(hc.x, hc.y + 0.4, 4.8, 5.4, pl.bone.m());
            volume(cv, hc.x - 0.6, hc.y - 0.6, 5.6, 6.2, &pl.bone);
            for s in [-1.0f32, 1.0] {
                cv.ellipse(hc.x + s * 2.0, hc.y - 0.2, 1.3, 1.4, hex(0x120a14));
                cv.set((hc.x + s * 2.0) as i32, (hc.y - 0.4) as i32, hex(0xc040ff));
            }
            cv.set(hc.x as i32, (hc.y + 1.8) as i32, hex(0x120a14));
            for dx in [-2, -1, 0, 1, 2] {
                cv.set((hc.x + dx as f32) as i32, (hc.y + 3.4) as i32, if dx % 2 == 0 { pl.bone.l() } else { hex(0x2a1a2a) });
            }
            // cabello con fleco y ornamentos de hueso
            let mut hair = Canvas::new(W, H);
            hair.ellipse(hc.x, hc.y - 4.6, 5.4, 2.2, pl.hair.m());
            hair.bevel(&pl.hair);
            cv.blit(&hair, 0, 0, true);
            for s in [-1.0f32, 1.0] {
                cv.ellipse_shaded(hc.x + s * 5.4, hc.y - 1.0, 1.1, 1.1, &pl.bone);
            }
        }
        Head::Aguila => {
            // rostro dentro del pico abierto del yelmo
            cv.ellipse(hc.x, hc.y + 1.4, 3.8, 4.0, lk.skin.m());
            volume(cv, hc.x - 0.5, hc.y + 0.8, 4.4, 4.6, &lk.skin);
            for s in [-1.0f32, 1.0] {
                cv.set((hc.x + s * 1.6) as i32, (hc.y + 1.0) as i32, hex(0x1a1010));
            }
            let helm = Ramp::hex4(0x3a2414, 0x6a4424, 0x94683a, 0xc49a5e);
            let mut h = Canvas::new(W, H);
            h.ellipse(hc.x, hc.y - 3.0, 6.0, 4.2, helm.m());
            volume(&mut h, hc.x - 1.0, hc.y - 3.5, 6.5, 4.5, &helm);
            cv.blit(&h, 0, 0, true);
            // pico amarillo sobre la frente y ojos del águila
            cv.poly(&[hc + vec2(-2.6, -1.2), hc + vec2(2.6, -1.2), hc + vec2(0.0, 2.2)], pl.gold.m());
            cv.set(hc.x as i32, (hc.y - 0.6) as i32, pl.gold.l());
            for s in [-1.0f32, 1.0] {
                cv.set((hc.x + s * 3.4) as i32, (hc.y - 4.0) as i32, hex(0xfff0a0));
                cv.set((hc.x + s * 3.4) as i32, (hc.y - 3.0) as i32, hex(0x1a1010));
            }
            // cresta de plumas
            let white = Ramp::hex4(0x8a8478, 0xc4bcae, 0xe8e2d4, 0xfffaf0);
            let tip = Ramp::hex4(0x2a2014, 0x4a3a24, 0x6a5434, 0x8a7046);
            for k in 0..3 {
                feather(cv, hc + vec2(0.0, -6.0), -1.9 + k as f32 * 0.4, 7.0, 0.5, 1.4, &white, &tip, 0.35);
            }
        }
        Head::Cihua => {
            cv.ellipse(hc.x, hc.y + 0.4, 4.8, 5.4, lk.skin.m());
            volume(cv, hc.x - 0.6, hc.y - 0.6, 5.6, 6.2, &lk.skin);
            // mandíbula descarnada pintada
            cv.ellipse(hc.x, hc.y + 3.4, 3.4, 1.9, pl.bone.l());
            for dx in [-2, -1, 0, 1, 2] {
                cv.set((hc.x + dx as f32) as i32, (hc.y + 3.0) as i32, pl.bone.s());
                cv.set((hc.x + dx as f32) as i32, (hc.y + 4.0) as i32, hex(0x2a1a1a));
            }
            let mut hair = Canvas::new(W, H);
            hair.ellipse(hc.x, hc.y - 3.4, 5.2, 2.8, pl.hair.m());
            hair.poly(&[hc + vec2(-5.2, -3.0), hc + vec2(5.2, -3.0), hc + vec2(5.0, -1.8), hc + vec2(-5.0, -1.8)], pl.hair.m());
            hair.bevel(&pl.hair);
            cv.blit(&hair, 0, 0, true);
            for x in -4..=4 {
                cv.set((hc.x + x as f32) as i32, (hc.y - 4.4) as i32, pl.jade.m());
            }
            for s in [-1.0f32, 1.0] {
                cv.set((hc.x + s * 1.8) as i32, (hc.y - 0.2) as i32, hex(0x1a1010));
                cv.set((hc.x + s * 1.8) as i32, (hc.y - 1.0) as i32, lk.skin.d());
            }
        }
    }
}

fn head_back(cv: &mut Canvas, pl: &Pal, lk: &Look, hc: Vec2) {
    match lk.head {
        Head::Aguila => {
            let helm = Ramp::hex4(0x3a2414, 0x6a4424, 0x94683a, 0xc49a5e).dim(0.9);
            cv.ellipse(hc.x, hc.y - 1.0, 5.8, 5.6, helm.m());
            volume(cv, hc.x - 1.0, hc.y - 1.5, 6.2, 6.0, &helm);
            // plumas de la nuca
            for k in 0..4 {
                cv.line(hc + vec2(-3.0 + k as f32 * 2.0, 1.0), hc + vec2(-3.5 + k as f32 * 2.2, 5.0), helm.d());
            }
        }
        _ => {
            cv.ellipse(hc.x, hc.y - 0.2, 5.0, 5.4, pl.hair.m());
            volume(cv, hc.x - 0.8, hc.y - 1.0, 5.6, 6.0, &pl.hair);
            if lk.head == Head::Cihua {
                for x in -4..=4 {
                    cv.set((hc.x + x as f32) as i32, (hc.y - 3.6) as i32, pl.jade.s());
                }
            } else {
                for s in [-1.0f32, 1.0] {
                    cv.ellipse_shaded(hc.x + s * 5.2, hc.y - 1.0, 1.1, 1.1, &pl.bone);
                }
            }
        }
    }
}

fn head_side(cv: &mut Canvas, pl: &Pal, lk: &Look, hc: Vec2) {
    let skin = if lk.head == Head::Calavera { &pl.bone } else { &lk.skin };
    cv.ellipse(hc.x + 0.5, hc.y + 0.4, 4.2, 5.2, skin.m());
    volume(cv, hc.x, hc.y - 0.5, 5.0, 6.0, skin);
    // nariz y ojo hacia la derecha
    cv.set((hc.x + 4.6) as i32, (hc.y + 0.8) as i32, skin.m());
    match lk.head {
        Head::Calavera => {
            cv.ellipse(hc.x + 2.4, hc.y - 0.2, 1.2, 1.3, hex(0x120a14));
            cv.set((hc.x + 2.4) as i32, (hc.y - 0.4) as i32, hex(0xc040ff));
            for dy in 0..2 {
                cv.set((hc.x + 3.6) as i32, (hc.y + 3.2 + dy as f32) as i32, if dy == 0 { pl.bone.l() } else { hex(0x2a1a2a) });
            }
            let mut hair = Canvas::new(W, H);
            hair.ellipse(hc.x - 1.2, hc.y - 2.6, 4.8, 3.6, pl.hair.m());
            hair.bevel(&pl.hair);
            cv.blit(&hair, 0, 0, true);
            cv.ellipse_shaded(hc.x - 0.5, hc.y - 0.5, 1.1, 1.1, &pl.bone);
        }
        Head::Aguila => {
            cv.set((hc.x + 2.6) as i32, (hc.y + 0.6) as i32, hex(0x1a1010));
            let helm = Ramp::hex4(0x3a2414, 0x6a4424, 0x94683a, 0xc49a5e);
            let mut h = Canvas::new(W, H);
            h.ellipse(hc.x - 0.5, hc.y - 3.0, 5.6, 4.0, helm.m());
            volume(&mut h, hc.x - 1.0, hc.y - 3.5, 6.0, 4.4, &helm);
            cv.blit(&h, 0, 0, true);
            // pico curvo hacia adelante
            cv.poly(&[hc + vec2(3.5, -4.0), hc + vec2(8.5, -2.0), hc + vec2(6.5, 0.5), hc + vec2(3.5, -1.0)], pl.gold.m());
            cv.set((hc.x + 8.0) as i32, (hc.y - 1.0) as i32, pl.gold.d());
            cv.set((hc.x + 2.6) as i32, (hc.y - 3.4) as i32, hex(0xfff0a0));
            let white = Ramp::hex4(0x8a8478, 0xc4bcae, 0xe8e2d4, 0xfffaf0);
            let tip = Ramp::hex4(0x2a2014, 0x4a3a24, 0x6a5434, 0x8a7046);
            for k in 0..3 {
                feather(cv, hc + vec2(-3.0, -5.0), -2.4 - k as f32 * 0.3, 7.0, 0.5, 1.4, &white, &tip, 0.35);
            }
        }
        Head::Cihua => {
            cv.set((hc.x + 2.4) as i32, (hc.y - 0.2) as i32, hex(0x1a1010));
            cv.ellipse(hc.x + 2.2, hc.y + 3.0, 2.2, 1.8, pl.bone.l());
            cv.set((hc.x + 3.0) as i32, (hc.y + 3.4) as i32, hex(0x2a1a1a));
            let mut hair = Canvas::new(W, H);
            hair.ellipse(hc.x - 1.0, hc.y - 2.4, 4.6, 3.6, pl.hair.m());
            hair.bevel(&pl.hair);
            cv.blit(&hair, 0, 0, true);
        }
    }
}

/// Bastón de hueso, rodela y átlatl.
fn held(cv: &mut Canvas, pl: &Pal, lk: &Look, weapon: Vec2, other: Vec2, back: bool, side_view: bool) {
    match lk.held {
        Held::Baston => {
            let top = weapon + vec2(0.0, -14.0);
            cv.taper(top, weapon + vec2(0.0, 6.0), 0.9, 0.8, &pl.bone);
            cv.ellipse_shaded(top.x, top.y, 1.6, 1.6, &pl.bone);
        }
        Held::RodelaAtlatl => {
            // átlatl con un dardo listo
            cv.taper(weapon + vec2(-1.0, 2.0), weapon + vec2(3.0, -8.0), 0.7, 0.6, &pl.wood);
            cv.line(weapon + vec2(2.0, -5.0), weapon + vec2(5.0, -14.0), pl.obsidian.l());
            if !side_view || back {
                // rodela en el otro brazo: disco con flecos de plumas y greca
                let c = other + vec2(0.0, -1.0);
                let ramp = if back { lk.top.dim(0.8) } else { lk.top };
                cv.ellipse_shaded(c.x, c.y, 4.6, 4.6, &ramp);
                if !back {
                    cv.ellipse(c.x, c.y, 2.6, 2.6, pl.gold.m());
                    cv.ellipse(c.x, c.y, 1.2, 1.2, pl.red.m());
                }
                for k in 0..5 {
                    let x = c.x - 3.0 + k as f32 * 1.5;
                    cv.line(vec2(x, c.y + 4.0), vec2(x, c.y + 6.5), hex(0xeeeaf0));
                }
            }
        }
        Held::Nada => {
            // Mictecacíhuatl: llamas moradas en la mano del golpe
            let c = weapon + vec2(0.0, -1.5);
            cv.ellipse(c.x, c.y, 1.6, 2.2, hex(0x9a40e0));
            cv.set(c.x as i32, (c.y - 1.0) as i32, hex(0xe8c0ff));
        }
    }
}

/// Los cuadros de una dirección: 2 de reposo, 4 de paso y el golpe.
pub struct DirFrames {
    pub idle: Vec<Spr>,
    pub walk: Vec<Spr>,
    pub strike: Spr,
}

pub fn frames(k: AllyKind, v: View) -> DirFrames {
    let s = |p: Pose| Spr::new(&canvas(k, v, p), AX, AY);
    DirFrames { idle: (0..2).map(|i| s(idle(i))).collect(), walk: (0..4).map(|i| s(walk(i))).collect(), strike: s(strike()) }
}

/// Sprites de un compañero en el grupo. Xólotl solo tiene vista de lado (`side_only`): mira a donde va.
pub struct AllySprites {
    pub frente: DirFrames,
    pub espaldas: DirFrames,
    pub lado: DirFrames,
    pub down: Spr,
    pub side_only: bool,
}

impl AllySprites {
    pub fn new(kind: AllyKind) -> AllySprites {
        if kind == AllyKind::Xolotl {
            // el xoloitzcuintle del juego anterior
            let s = |i: usize| Spr::new(&crate::sprites::xolotl_canvas(i), 15.0, 22.0);
            let dir = || DirFrames { idle: vec![s(6)], walk: (0..4).map(s).collect(), strike: s(5) };
            return AllySprites { frente: dir(), espaldas: dir(), lado: dir(), down: s(6), side_only: true };
        }
        AllySprites { frente: frames(kind, View::Frente), espaldas: frames(kind, View::Espaldas), lado: frames(kind, View::Lado), down: Spr::new(&canvas(kind, View::Lado, idle(0)), AX, AY), side_only: false }
    }
}

// ---------------------------------------------------------------- retratos

/// Fondo de retrato de cada personaje.
fn portrait_bg(name: &str) -> Ramp {
    match name {
        "Cihuacóatl" => Ramp::hex4(0x2a1418, 0x4a2228, 0x6a3038, 0x8a4048),
        "Guerrero águila" => Ramp::hex4(0x2a2010, 0x4a3818, 0x6a5020, 0x8a6a2c),
        "Mictecacíhuatl" => Ramp::hex4(0x140a1c, 0x24122e, 0x3a1c48, 0x522a64),
        "Xólotl" => Ramp::hex4(0x1a1214, 0x2e2024, 0x463034, 0x604248),
        "Quetzalcóatl" => Ramp::hex4(0x0e2418, 0x163a26, 0x1e5034, 0x286844),
        "Viejo tolteca" => Ramp::hex4(0x2a2418, 0x3e3624, 0x544a32, 0x6e6244),
        "Tlaloque" => Ramp::hex4(0x0a2430, 0x103848, 0x184e62, 0x226a80),
        "Sacerdote del fuego" => Ramp::hex4(0x2a1008, 0x40180c, 0x5a2410, 0x783418),
        "Pochteca" => Ramp::hex4(0x2a2008, 0x40300c, 0x5a4412, 0x785c1a),
        "Artesano de obsidiana" => Ramp::hex4(0x101016, 0x1a1a24, 0x262634, 0x343446),
        "Tonalpouhqui" => Ramp::hex4(0x1a1028, 0x281840, 0x382258, 0x4a2e74),
        "Tezcatlipoca" => Ramp::hex4(0x0a0a10, 0x16161e, 0x24242e, 0x343444),
        "Mictlantecuhtli" => Ramp::hex4(0x140808, 0x241010, 0x3a1818, 0x522222),
        "Itzpapálotl" => Ramp::hex4(0x120a1a, 0x1e122c, 0x2e1c42, 0x42285a),
        _ => Ramp::hex4(0x10202a, 0x183444, 0x224a5e, 0x2e6078),
    }
}

/// Retrato de 64×64: el recuadro de 32×32 alrededor de `head` en `src`, ampliado ×2 sobre su fondo y con marco.
pub fn portrait(name: &str, src: &Canvas, head: Vec2) -> Canvas {
    portrait_zoom(name, src, head, 2)
}

/// Retrato con el recuadro de (64 / `zoom`) píxeles alrededor de `head`, ampliado ×`zoom` (los jefes, grandes,
/// usan ×1).
pub fn portrait_zoom(name: &str, src: &Canvas, head: Vec2, zoom: i32) -> Canvas {
    let bg = portrait_bg(name);
    let mut cv = Canvas::new(64, 64);
    for y in 0..64 {
        for x in 0..64 {
            let k = y as f32 / 63.0;
            let c = if k < 0.33 { bg.l() } else if k < 0.66 { bg.m() } else { bg.s() };
            cv.set(x, y, c);
        }
    }
    let half = 32 / zoom;
    let (x0, y0) = ((head.x - half as f32).round() as i32, (head.y - half as f32 + 2.0).round() as i32);
    for y in 0..64 {
        for x in 0..64 {
            let c = src.get(x0 + x / zoom, y0 + y / zoom);
            if c.a > 0.5 {
                cv.set(x, y, c);
            }
        }
    }
    // marco dorado de dos pixeles
    for i in 0..64 {
        for t in 0..2 {
            for (x, y) in [(i, t), (i, 63 - t), (t, i), (63 - t, i)] {
                cv.set(x, y, if t == 0 { hex(0x6a4a1a) } else { hex(0xf2c14e) });
            }
        }
    }
    cv
}

/// Retratos de los personajes con nombre: (nombre, retrato).
pub fn portraits() -> Vec<(&'static str, Canvas)> {
    let head = |hc_y: f32| vec2(AX, hc_y);
    // centro de la cabeza en la pose de reposo (ver `canvas`): hombros en AY − 29, cabeza 7 más arriba
    let hy = AY - 18.0 - 11.0 - 7.0;
    let mut v: Vec<(&'static str, Canvas)> = [AllyKind::Cihuacoatl, AllyKind::Aguila, AllyKind::Mictecacihuatl].iter().map(|k| (k.name(), portrait(k.name(), &canvas(*k, View::Frente, idle(0)), head(hy)))).collect();
    // Xólotl: de lado, su cabeza está al frente del lienzo
    let x = crate::sprites::xolotl_canvas(6);
    let hx = (0..x.w).rev().find(|&c| (0..x.h).any(|r| x.opaque(c, r))).unwrap_or(x.w / 2) as f32 - 6.0;
    let hy_x = (0..x.h).find(|&r| (0..x.w).any(|c| x.opaque(c, r))).unwrap_or(0) as f32 + 6.0;
    v.push(("Xólotl", portrait("Xólotl", &x, vec2(hx, hy_x))));
    // Quetzalcóatl, con su atavío de quetzal (ticket 049: habla en las escenas)
    let eq = crate::items::Equip { head: crate::items::Set::Quetzal, cape: crate::items::Set::Quetzal, weapon: crate::items::Set::Quetzal };
    let q = super::hero_art::hero_canvas(&eq, super::hero_art::View::Frente, &super::hero_art::f_idle(super::hero_art::View::Frente, 0));
    v.push(("Quetzalcóatl", portrait("Quetzalcóatl", &q, vec2(super::hero_art::FAX, super::hero_art::FAY - 41.0))));
    // los jefes que hablan en las escenas (ticket 051), desde su arte de frente: la cabeza es lo más alto del lienzo
    for (name, kind) in [("Tezcatlipoca", super::foe::FoeKind::Tezcatlipoca), ("Mictlantecuhtli", super::foe::FoeKind::Mictlantecuhtli), ("Itzpapálotl", super::foe::FoeKind::Itzpapalotl)] {
        let (walk, ..) = super::foe_art::canvases(kind, Some(super::hero_art::View::Frente));
        let c = &walk[0];
        let top = (0..c.h).find(|&r| (0..c.w).any(|x| c.opaque(x, r))).unwrap_or(0);
        let xs: Vec<i32> = (top..(top + 14).min(c.h)).flat_map(|r| (0..c.w).filter(move |&x| c.opaque(x, r))).collect();
        let cx = xs.iter().sum::<i32>() as f32 / xs.len().max(1) as f32;
        v.push((name, portrait_zoom(name, c, vec2(cx, top as f32 + 34.0), 1)));
    }
    // el eco de Ehécatl y los macehualtin, desde su arte de habitante
    let (e, ea) = super::npc_art::canvases(b'e');
    v.push(("Eco de Ehécatl", portrait("Eco de Ehécatl", &e[0], vec2(ea.x, ea.y - 38.5))));
    let (m, ma) = super::npc_art::canvases(b'm');
    v.push(("Los primeros humanos", portrait("Los primeros humanos", &m[0], vec2(ma.x, ma.y - 36.0))));
    // los de las misiones secundarias (ticket 054): la figura del macehual con su tinte
    for (name, k) in [("Viejo tolteca", b'q'), ("Tlaloque", b'l'), ("Sacerdote del fuego", b'y'), ("Pochteca", b'r'), ("Artesano de obsidiana", b'i'), ("Tonalpouhqui", b'k')] {
        let t = super::npc_art::tint_of(k);
        let mut c = m[0].clone();
        c.recolor(|_, _, p| if p.a > 0.0 { Color::new(p.r * t.r, p.g * t.g, p.b * t.b, p.a) } else { p });
        v.push((name, portrait(name, &c, vec2(ma.x, ma.y - 36.0))));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(c: &Canvas) -> usize {
        c.data.iter().filter(|p| p.a > 0.5).count()
    }

    #[test]
    fn every_companion_has_three_distinct_views_and_a_walk_cycle() {
        for k in [AllyKind::Cihuacoatl, AllyKind::Aguila, AllyKind::Mictecacihuatl] {
            let views: Vec<Canvas> = [View::Frente, View::Espaldas, View::Lado].iter().map(|v| canvas(k, *v, idle(0))).collect();
            for c in &views {
                assert!(filled(c) > 250, "{k:?}: vista casi vacía ({})", filled(c));
            }
            assert_ne!(views[0].data, views[1].data, "{k:?}: frente y espaldas son distintas");
            assert_ne!(views[0].data, views[2].data, "{k:?}: frente y lado son distintas");
            for v in [View::Frente, View::Espaldas, View::Lado] {
                let w: Vec<Canvas> = (0..4).map(|i| canvas(k, v, walk(i))).collect();
                assert_ne!(w[0].data, w[2].data, "{k:?} {v:?}: los pasos se alternan");
                assert_ne!(canvas(k, v, strike()).data, canvas(k, v, idle(0)).data, "{k:?} {v:?}: el golpe se ve");
            }
        }
    }

    #[test]
    fn portraits_are_64_square_framed_and_show_a_face() {
        let ps = portraits();
        assert!(ps.len() >= 6);
        for (name, p) in &ps {
            assert_eq!((p.w, p.h), (64, 64), "{name}");
            assert_eq!(p.get(0, 0), hex(0x6a4a1a), "{name}: marco");
            // el centro no es solo fondo: hay más de 6 colores distintos
            let mut colors: Vec<[u8; 3]> = (16..48).flat_map(|y| (16..48).map(move |x| (x, y))).map(|(x, y)| {
                let c = p.get(x, y);
                [(c.r * 255.0) as u8, (c.g * 255.0) as u8, (c.b * 255.0) as u8]
            }).collect();
            colors.sort();
            colors.dedup();
            assert!(colors.len() > 6, "{name}: retrato sin rostro ({} colores)", colors.len());
        }
    }
}
