//! Habitantes de Tamoanchan en vista cenital (ticket 031): de frente, con 2 cuadros de respiración.
//!
//! - **Cihuacóatl:** mujer serpiente, madre de los dioses. Huipil y enagua blancos con escamas, mandíbula
//!   descarnada pintada y tocado de plumas de águila.
//! - **Los primeros humanos (macehualtin):** campesino con tilma anudada al hombro, braguero y coa.
//! - **Eco de Ehécatl:** el propio Quetzalcóatl con los atavíos del viento, translúcido (se tiñe al dibujar).
//! - **Xólotl:** el xoloitzcuintle del juego de plataformas, de pie y de lado.

use macroquad::prelude::*;

use super::hero_art::{self, arm, leg, View};
use crate::art::hex;
use crate::canvas::{Canvas, Ramp, Spr};
use crate::items::{Equip, Set};
use crate::sprites::{feather, pal, scales, volume, Pal};

const W: i32 = 64;
const H: i32 = 64;
const AX: f32 = 32.0;
const AY: f32 = 60.0;

fn face_front(cv: &mut Canvas, pl: &Pal, hc: Vec2, skull_jaw: bool) {
    let mut h = Canvas::new(cv.w, cv.h);
    h.ellipse(hc.x, hc.y + 0.4, 4.8, 5.4, pl.skin.m());
    volume(&mut h, hc.x - 0.6, hc.y - 0.6, 5.6, 6.2, &pl.skin);
    cv.blit(&h, 0, 0, true);
    if skull_jaw {
        // mandíbula descarnada pintada de blanco con dientes (iconografía de Cihuacóatl)
        let mut j = Canvas::new(cv.w, cv.h);
        j.ellipse(hc.x, hc.y + 3.0, 3.8, 2.6, pl.bone.l());
        cv.blit(&j, 0, 0, false);
        for dx in [-2, -1, 0, 1, 2] {
            cv.set((hc.x + dx as f32) as i32, (hc.y + 2.6) as i32, pl.bone.s());
            cv.set((hc.x + dx as f32) as i32, (hc.y + 3.6) as i32, hex(0x2a1a1a));
        }
    } else {
        cv.line(hc + vec2(-1.2, 2.8), hc + vec2(1.2, 2.8), pl.skin.d());
    }
    for s in [-1.0f32, 1.0] {
        cv.set((hc.x + s * 1.8) as i32, (hc.y - 0.2) as i32, hex(0x1a1010));
        cv.set((hc.x + s * 1.8) as i32, (hc.y - 1.0) as i32, pl.skin.d());
    }
    // cabello negro con fleco recto
    let mut hair = Canvas::new(cv.w, cv.h);
    hair.ellipse(hc.x, hc.y - 2.4, 5.2, 3.6, pl.hair.m());
    hair.poly(&[hc + vec2(-5.2, -2.0), hc + vec2(5.2, -2.0), hc + vec2(5.0, -0.8), hc + vec2(-5.0, -0.8)], pl.hair.m());
    hair.bevel(&pl.hair);
    cv.blit(&hair, 0, 0, true);
}

/// Cihuacóatl de frente.
fn cihuacoatl(i: usize) -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(W, H);
    let breath = i as f32;
    let hip = vec2(AX, AY - 18.0);
    let sh = vec2(AX, hip.y - 11.0 + breath * 0.5);
    let hc = vec2(AX, sh.y - 7.0);
    // tocado de plumas de águila (blancas con punta gris) detrás de la cabeza
    let eagle = Ramp::hex4(0x8a8490, 0xc8c4cc, 0xeeeaf0, 0xffffff);
    let tip = Ramp::hex4(0x2a2630, 0x4a4652, 0x6a6672, 0x8a8692);
    for k in 0..7i32 {
        let th = -2.6 + k as f32 * 0.34;
        feather(&mut cv, hc + vec2(0.0, -3.0), th, 12.0 + (3 - (k - 3).abs()) as f32 * 1.5, 1.0, 1.7, &eagle, &tip, 0.3);
    }
    // enagua blanca hasta los tobillos con escamas de serpiente
    let white = Ramp::hex4(0x8a8478, 0xc4bcae, 0xe8e2d4, 0xfffaf0);
    let mut sk = Canvas::new(W, H);
    sk.poly(&[hip + vec2(-5.5, -2.0), hip + vec2(5.5, -2.0), vec2(AX + 7.5, AY - 1.0), vec2(AX - 7.5, AY - 1.0)], white.m());
    volume(&mut sk, AX - 1.0, hip.y + 6.0, 9.0, 14.0, &white);
    scales(&mut sk, hip.y as i32, 4, 3);
    cv.blit(&sk, 0, 0, true);
    // borde rojo de la enagua y pies
    for x in (AX - 7.5) as i32..=(AX + 7.5) as i32 {
        cv.set(x, AY as i32 - 2, pl.red.m());
    }
    for s in [-1.0f32, 1.0] {
        cv.ellipse_shaded(AX + s * 2.8, AY - 0.5, 1.8, 1.0, &pl.sandal);
    }
    // huipil con cenefa roja
    let mut t = Canvas::new(W, H);
    t.poly(&[sh + vec2(-6.0, 0.0), sh + vec2(6.0, 0.0), hip + vec2(6.5, 0.0), hip + vec2(-6.5, 0.0)], white.m());
    volume(&mut t, sh.x - 1.0, sh.y + 5.0, 8.0, 9.0, &white);
    cv.blit(&t, 0, 0, true);
    for x in (hip.x - 6.5) as i32..=(hip.x + 6.5) as i32 {
        cv.set(x, hip.y as i32 - 1, pl.red.m());
        cv.set(x, hip.y as i32, pl.red.s());
    }
    for k in 0..5 {
        cv.set((sh.x - 4.0 + k as f32 * 2.0) as i32, (sh.y + 1.5) as i32, pl.red.l());
    }
    // brazos con las manos juntas al frente
    for s in [-1.0f32, 1.0] {
        let mut l = Canvas::new(W, H);
        arm(&mut l, sh + vec2(s * 6.0, 1.0), sh + vec2(s * 2.0, 11.0), &pl.skin, &pl.gold, &pl.jade);
        cv.blit(&l, 0, 0, true);
    }
    face_front(&mut cv, &pl, hc, true);
    // diadema de jade
    for x in -4..=4 {
        cv.set((hc.x + x as f32) as i32, (hc.y - 3.6) as i32, pl.jade.m());
    }
    cv.outline_lit();
    cv.rim(vec2(0.0, -1.0), Color::new(1.0, 0.95, 0.85, 1.0), 0.3);
    cv
}

/// Campesino de los primeros humanos, de frente.
fn macehual(i: usize) -> Canvas {
    let pl = pal();
    let mut cv = Canvas::new(W, H);
    let hip = vec2(AX, AY - 18.0 + i as f32 * 0.0);
    let sh = vec2(AX, hip.y - 11.0 + i as f32 * 0.5);
    let hc = vec2(AX, sh.y - 7.0);
    // coa (bastón para sembrar) en la mano izquierda de la pantalla
    cv.taper(vec2(AX - 9.0, sh.y - 6.0), vec2(AX - 9.0, AY - 1.0), 0.9, 0.9, &pl.wood);
    cv.taper(vec2(AX - 9.0, AY - 3.0), vec2(AX - 7.0, AY - 1.0), 1.2, 0.6, &pl.wood);
    let mut l = Canvas::new(W, H);
    leg(&mut l, &pl, hip + vec2(-3.0, 0.0), vec2(AX - 3.4, AY - 2.0), 0.0, &pl.skin, false);
    leg(&mut l, &pl, hip + vec2(3.0, 0.0), vec2(AX + 3.4, AY - 2.0), 0.0, &pl.skin, false);
    cv.blit(&l, 0, 0, true);
    // torso desnudo y braguero blanco
    let mut t = Canvas::new(W, H);
    t.ellipse(sh.x, sh.y + 5.0, 6.0, 6.0, pl.skin.m());
    t.ellipse(hip.x, hip.y - 4.0, 4.6, 5.0, pl.skin.m());
    volume(&mut t, sh.x - 1.0, sh.y + 5.0, 7.0, 9.0, &pl.skin);
    cv.blit(&t, 0, 0, true);
    let white = Ramp::hex4(0x8a8478, 0xc4bcae, 0xe8e2d4, 0xfffaf0);
    cv.poly(&[hip + vec2(-4.8, -1.0), hip + vec2(4.8, -1.0), hip + vec2(4.8, 2.0), hip + vec2(-4.8, 2.0)], white.m());
    cv.poly(&[hip + vec2(-1.8, 1.0), hip + vec2(1.8, 1.0), hip + vec2(1.4, 8.0), hip + vec2(-1.4, 8.0)], white.s());
    // tilma de fibra anudada al hombro derecho de la pantalla, cayendo por detrás del brazo
    let tilma = Ramp::hex4(0x6a5a3a, 0x9a8456, 0xc8b07a, 0xe8d4a0);
    let mut c = Canvas::new(W, H);
    c.poly(&[sh + vec2(-6.5, -0.5), sh + vec2(4.0, -0.5), hip + vec2(7.5, 6.0), hip + vec2(1.0, 7.0)], tilma.m());
    volume(&mut c, sh.x + 2.0, sh.y + 6.0, 8.0, 12.0, &tilma);
    cv.blit(&c, 0, 0, true);
    cv.ellipse_shaded(sh.x + 4.5, sh.y + 0.5, 1.4, 1.4, &tilma);
    for s in [-1.0f32, 1.0] {
        let mut l = Canvas::new(W, H);
        let hand = if s < 0.0 { sh + vec2(-8.8, 9.0) } else { sh + vec2(8.0, 12.5) };
        arm(&mut l, sh + vec2(s * 6.2, 1.2), hand, &pl.skin, &pl.skin, &pl.skin);
        cv.blit(&l, 0, 0, true);
    }
    face_front(&mut cv, &pl, hc, false);
    cv.outline_lit();
    cv.rim(vec2(0.0, -1.0), Color::new(1.0, 0.95, 0.8, 1.0), 0.3);
    cv
}

/// Sprites de un habitante: (cuadros, ancla en el lienzo, tinte al dibujar).
pub struct NpcSprites {
    pub frames: Vec<Spr>,
    pub tint: Color,
    /// El eco de Ehécatl flota.
    pub floats: bool,
}

pub fn canvases(kind: u8) -> (Vec<Canvas>, Vec2) {
    match kind {
        b'c' => ((0..2).map(cihuacoatl).collect(), vec2(AX, AY)),
        b'm' => ((0..2).map(macehual).collect(), vec2(AX, AY)),
        b'x' => (vec![crate::sprites::xolotl_canvas(6), crate::sprites::xolotl_canvas(0)], vec2(15.0, 22.0)),
        _ => {
            let eq = Equip { head: Set::Viento, cape: Set::Viento, weapon: Set::Viento };
            ((0..2).map(|i| hero_art::hero_canvas(&eq, View::Frente, &hero_art::f_idle(View::Frente, i * 2))).collect(), vec2(hero_art::FAX, hero_art::FAY))
        }
    }
}

impl NpcSprites {
    pub fn new(kind: u8) -> NpcSprites {
        let (cvs, a) = canvases(kind);
        NpcSprites {
            frames: cvs.iter().map(|c| Spr::new(c, a.x, a.y)).collect(),
            tint: if kind == b'e' { Color::new(0.75, 0.92, 1.0, 0.62) } else { WHITE },
            floats: kind == b'e',
        }
    }
}

/// Los cuatro habitantes, en el orden de `KINDS`.
pub const KINDS: [u8; 4] = *b"cxem";

/// Compañeros que ya tienen arte de grupo (los demás llegan en el ticket 047).
pub const ALLY_KINDS: [super::party::AllyKind; 1] = [super::party::AllyKind::Xolotl];

/// Sprites de un compañero en el grupo: caminar, quieto, golpe y caído.
pub struct AllySprites {
    pub walk: Vec<Spr>,
    pub idle: Spr,
    pub strike: Spr,
    pub down: Spr,
}

impl AllySprites {
    pub fn new(kind: super::party::AllyKind) -> AllySprites {
        match kind {
            // Xólotl: el xoloitzcuintle del juego anterior (de lado; mira a donde va)
            super::party::AllyKind::Xolotl => {
                let s = |i: usize| Spr::new(&crate::sprites::xolotl_canvas(i), 15.0, 22.0);
                AllySprites { walk: (0..4).map(s).collect(), idle: s(6), strike: s(5), down: s(6) }
            }
            // los demás compañeros tienen su arte de grupo en el ticket 047; mientras, el de habitante
            k => {
                let letter = match k {
                    super::party::AllyKind::Cihuacoatl => b'c',
                    _ => b'm',
                };
                let (cvs, a) = canvases(letter);
                let s = |c: &Canvas| Spr::new(c, a.x, a.y);
                AllySprites { walk: cvs.iter().map(s).collect(), idle: s(&cvs[0]), strike: s(&cvs[1]), down: s(&cvs[0]) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_resident_has_two_distinct_non_empty_frames() {
        for k in KINDS {
            let (cvs, a) = canvases(k);
            assert_eq!(cvs.len(), 2);
            for c in &cvs {
                let n = c.data.iter().filter(|p| p.a > 0.5).count();
                assert!(n > 150, "{}: cuadro casi vacío ({n})", k as char);
                assert!(a.x > 0.0 && a.y > 0.0 && a.y <= c.h as f32);
            }
            if k != b'x' {
                assert_ne!(cvs[0].data, cvs[1].data, "{}: respira", k as char);
            }
        }
    }
}
