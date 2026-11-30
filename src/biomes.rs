//! Arte de los 9 biomas del Mictlán (ticket 009, tabla de contenido mitológico de
//! `docs/definiciones/roguelite-mictlan.md`). Cada nivel tiene paleta, tiles, plataformas,
//! decoraciones y fondo propios; ninguno usa pasto ni cielo azul (eso queda para el prólogo).
//! Se generan al arrancar y se agregan a `Scenery` como zonas 4..=12 (`rooms::zone_for_level`).


use macroquad::prelude::*;

use crate::art::{hex, mix, VH};
use crate::canvas::{bayer, Canvas, Ramp};
use crate::scenery::{bricks, fbm, h01, layer, mountain, obsidian, pick, sky, Layer};

/// Estilo de la roca del bioma.
#[derive(Clone, Copy, PartialEq)]
enum Rock {
    /// Roca natural con grietas.
    Natural,
    /// Sillares labrados.
    Labrada,
    /// Obsidiana vítrea.
    Vidrio,
}

#[derive(Clone, Copy, PartialEq)]
enum Plat {
    Hueso,
    Losa,
    Obsidiana,
    Madera,
}

pub struct Biome {
    pub name: &'static str,
    sky: [(f32, u32); 4],
    rock: [u32; 4],
    top: [u32; 4],
    accent: u32,
    rock_style: Rock,
    plat: Plat,
    /// Probabilidad (de 100) de decoración sobre un tile de superficie.
    pub deco_chance: u32,
}

/// Los 9 biomas, en orden de nivel (1 = Itzcuintlan).
pub const BIOMES: [Biome; 9] = [
    Biome {
        name: "Río Apanohuaya",
        sky: [(0.0, 0x050c12), (0.4, 0x0c1e28), (0.75, 0x16343c), (1.0, 0x24504e)],
        rock: [0x0a1216, 0x162428, 0x24383a, 0x3a5452],
        top: [0x1a2a22, 0x2a4434, 0x3e6248, 0x6a8a6a],
        accent: 0x5ad0c0,
        rock_style: Rock::Natural,
        plat: Plat::Hueso,
        deco_chance: 30,
    },
    Biome {
        name: "Cerros que chocan",
        sky: [(0.0, 0x07040a), (0.4, 0x1a0a10), (0.75, 0x3a1410), (1.0, 0x6a2a10)],
        rock: [0x100a14, 0x221826, 0x3a2a3a, 0x5c4656],
        top: [0x3a2412, 0x5e3a1c, 0x8a5a2e, 0xc08a4a],
        accent: 0xff7a20,
        rock_style: Rock::Natural,
        plat: Plat::Losa,
        deco_chance: 26,
    },
    Biome {
        name: "Cerro de navajas",
        sky: [(0.0, 0x030206), (0.4, 0x0e0818), (0.75, 0x1e1032), (1.0, 0x34184a)],
        rock: [0x07060c, 0x110e1a, 0x1c1828, 0x4a4468],
        top: [0x0a1a16, 0x14402e, 0x22805a, 0x5af0b0],
        accent: 0x3ef0a0,
        rock_style: Rock::Vidrio,
        plat: Plat::Obsidiana,
        deco_chance: 40,
    },
    Biome {
        name: "Viento de obsidiana",
        sky: [(0.0, 0x03040e), (0.4, 0x0a0e2a), (0.75, 0x182252), (1.0, 0x2e3a72)],
        rock: [0x1e1e26, 0x34343e, 0x4e4e5a, 0x76768a],
        top: [0x2a2a34, 0x484856, 0x6a6a7c, 0xa8a8bc],
        accent: 0xd8e0f0,
        rock_style: Rock::Natural,
        plat: Plat::Losa,
        deco_chance: 22,
    },
    Biome {
        name: "Donde ondean las banderas",
        sky: [(0.0, 0x120818), (0.4, 0x3a1430), (0.75, 0x7a2a30), (1.0, 0xc0582a)],
        rock: [0x24100a, 0x441c12, 0x6a2e1c, 0x98482c],
        top: [0x5a1a10, 0x8a2a18, 0xb84020, 0xe8a040],
        accent: 0xf2c14e,
        rock_style: Rock::Labrada,
        plat: Plat::Madera,
        deco_chance: 30,
    },
    Biome {
        name: "Lugar de las flechas",
        sky: [(0.0, 0x06080a), (0.4, 0x10161a), (0.75, 0x1c262c), (1.0, 0x2e3c42)],
        rock: [0x14181e, 0x262e38, 0x3e4856, 0x667284],
        top: [0x384250, 0x586474, 0x8894a4, 0xc0c8d4],
        accent: 0xe8d8b0,
        rock_style: Rock::Labrada,
        plat: Plat::Hueso,
        deco_chance: 34,
    },
    Biome {
        name: "Donde se comen los corazones",
        sky: [(0.0, 0x080204), (0.4, 0x1e060c), (0.75, 0x3a0c18), (1.0, 0x5e1424)],
        rock: [0x12060c, 0x260c16, 0x3e1222, 0x60202e],
        top: [0x3a0c14, 0x6a1420, 0x9a2030, 0xd84a50],
        accent: 0xff6a3a,
        rock_style: Rock::Natural,
        plat: Plat::Hueso,
        deco_chance: 34,
    },
    Biome {
        name: "Aguas oscuras",
        sky: [(0.0, 0x010205), (0.4, 0x040a14), (0.75, 0x081624), (1.0, 0x0e2234)],
        rock: [0x03060c, 0x08101c, 0x0e1a2c, 0x1e3048],
        top: [0x081420, 0x102638, 0x1a3c54, 0x3a7890],
        accent: 0x4ae0d0,
        rock_style: Rock::Natural,
        plat: Plat::Losa,
        deco_chance: 30,
    },
    Biome {
        name: "Sin salida para el humo",
        sky: [(0.0, 0x040606), (0.4, 0x0e1614), (0.75, 0x1a2624), (1.0, 0x2c3a36)],
        rock: [0x0e1210, 0x1c2220, 0x30383a, 0x4e5a58],
        top: [0x2a302c, 0x4a524c, 0x707a72, 0xb0bab0],
        accent: 0x8affc0,
        rock_style: Rock::Labrada,
        plat: Plat::Hueso,
        deco_chance: 30,
    },
];

fn ramp(c: [u32; 4]) -> Ramp {
    Ramp::hex4(c[0], c[1], c[2], c[3])
}

/// Relleno de roca de 32×`h` (o desde `y0`).
fn rock(cv: &mut Canvas, b: &Biome, y0: i32, v: i32) {
    let r = ramp(b.rock);
    match b.rock_style {
        Rock::Vidrio => obsidian(cv, y0, v),
        Rock::Labrada => {
            let rows = (cv.h - y0 + 7) / 8;
            bricks(cv, y0, rows, 8, &r, 200 + v);
        }
        Rock::Natural => {
            for y in y0..cv.h {
                for x in 0..32 {
                    let n = fbm(x as f32 / 7.0, (y + v * 37) as f32 / 6.0, 210 + v, 5);
                    // estratos inclinados
                    let strata = (((y as f32 + x as f32 * 0.3) / 5.0).sin() * 0.5 + 0.5) * 0.25;
                    cv.set(x, y, pick(&r, n * 0.7 + strata, x, y));
                }
            }
            // grietas
            let mut p = vec2(4.0 + h01(v, 3, 211) * 24.0, y0 as f32);
            for _ in 0..24 {
                cv.fp(p, r.d());
                p += vec2((h01(p.y as i32, v, 212) - 0.5) * 2.0, 1.0);
            }
        }
    }
}

/// Tile de superficie: 32×40 con 8 px de saliente arriba (ancla en y = 8), como los de las zonas viejas.
fn top_tile(b: &Biome, li: usize, v: i32) -> Canvas {
    let mut cv = Canvas::new(32, 40);
    rock(&mut cv, b, 8, v);
    let t = ramp(b.top);
    for x in 0..32 {
        let d = 2 + (h01(x, v, 220 + li as i32) * 3.0) as i32;
        for y in 8..8 + d {
            cv.set(x, y, pick(&t, 0.95 - (y - 8) as f32 / d as f32 * 0.6, x, y));
        }
        cv.set(x, 8, t.l());
    }
    let acc = hex(b.accent);
    match li {
        0 => {
            // piedras de río mojadas y gotas
            for k in 0..3 {
                let x = 4.0 + h01(v, k, 230) * 24.0;
                cv.ellipse_shaded(x, 8.0, 2.6, 1.6, &Ramp::of(0x4a6a6a));
                cv.set(x as i32 - 1, 7, acc);
            }
        }
        1 => {
            // guijarros
            for k in 0..4 {
                let x = 3.0 + h01(v, k, 231) * 26.0;
                cv.ellipse_shaded(x, 7.5, 1.6, 1.2, &Ramp::of(0x9a6a3a));
            }
        }
        2 => {
            // navajitas de obsidiana que asoman
            for k in 0..4 {
                let x = 3.0 + h01(v, k, 232) * 26.0;
                let h = 2.0 + h01(v, k, 233) * 5.0;
                cv.poly(&[vec2(x - 1.5, 9.0), vec2(x, 9.0 - h), vec2(x + 1.5, 9.0)], hex(0x241e36));
                cv.set(x as i32, (9.0 - h) as i32 + 1, acc);
            }
        }
        3 => {
            // borde erosionado por el viento: vetas horizontales claras
            for k in 0..3 {
                let y = 10 + k * 3;
                let x0 = (h01(v, k, 234) * 16.0) as i32;
                for x in x0..x0 + 12 {
                    cv.set(x, y, t.l());
                }
            }
        }
        4 => {
            // franja de estuco rojo con greca escalonada
            for x in 0..32 {
                let step = [0, 0, 1, 2, 2, 1][(x / 2 % 6) as usize];
                cv.set(x, 11 + step, acc);
            }
        }
        5 => {
            // flechas rotas clavadas
            for k in 0..2 {
                let x = 6.0 + h01(v, k, 235) * 20.0;
                let lean = (h01(v, k, 236) - 0.5) * 4.0;
                cv.line(vec2(x, 9.0), vec2(x + lean, 2.0), hex(0x8a6a3a));
                cv.set((x + lean) as i32, 1, hex(0xd84a3a));
                cv.set((x + lean) as i32 - 1, 2, hex(0xd84a3a));
            }
        }
        6 => {
            // cráneos incrustados
            for k in 0..2 {
                let x = 8.0 + k as f32 * 16.0 + h01(v, k, 237) * 4.0;
                cv.ellipse_shaded(x, 13.0, 2.6, 2.2, &Ramp::of(0xd8c8b8));
                cv.set(x as i32 - 1, 13, hex(0x14060a));
                cv.set(x as i32 + 1, 13, hex(0x14060a));
            }
        }
        7 => {
            // algas luminosas
            for k in 0..5 {
                let x = 2.0 + h01(v, k, 238) * 28.0;
                cv.set(x as i32, 9, acc);
                cv.set(x as i32, 10, mix(acc, hex(0x081420), 0.5));
            }
        }
        _ => {
            // ceniza con brasas
            for k in 0..4 {
                let x = 2.0 + h01(v, k, 239) * 28.0;
                cv.set(x as i32, 9 + (k % 2), acc);
            }
        }
    }
    cv
}

fn fill_tile(b: &Biome, li: usize, v: i32) -> Canvas {
    let mut cv = Canvas::new(32, 32);
    rock(&mut cv, b, 0, v + 5);
    if v == 2 {
        // bloque especial raro: glifo del nivel tallado
        let r = ramp(b.rock);
        let mut g = Canvas::new(32, 32);
        match li % 3 {
            0 => {
                g.ellipse(16.0, 16.0, 8.0, 8.0, r.l());
                g.ellipse(16.0, 16.0, 5.0, 5.0, r.s());
                g.ellipse(16.0, 16.0, 2.0, 2.0, hex(b.accent));
            }
            1 => {
                // cráneo
                g.ellipse(16.0, 14.0, 6.0, 5.5, r.l());
                g.ellipse(16.0, 19.0, 3.8, 2.4, r.l());
                for ex in [13.5, 18.5] {
                    g.ellipse(ex, 14.5, 1.6, 1.8, r.d());
                }
            }
            _ => {
                // greca escalonada (xicalcoliuhqui)
                for k in 0..6 {
                    g.rect(6 + k * 3, 22 - k * 2, 3, 2 + k * 2, r.l());
                }
                g.rect(22, 10, 4, 3, r.l());
            }
        }
        g.bevel(&r);
        cv.blit(&g, 0, 0, true);
    }
    cv
}

fn plat_tile(b: &Biome) -> Canvas {
    let mut cv = Canvas::new(32, 26);
    match b.plat {
        Plat::Hueso => {
            // puente de huesos: vértebras atadas
            let bone = Ramp::hex4(0x6a5e50, 0xa89a84, 0xd8ccb4, 0xf8f0dc);
            cv.rect(0, 2, 32, 2, hex(0x5e3618));
            for k in 0..4 {
                let x = 4.0 + k as f32 * 8.0;
                cv.ellipse_shaded(x, 4.0, 3.6, 3.0, &bone);
                cv.ellipse_shaded(x, 4.0, 1.4, 3.8, &bone);
                cv.set(x as i32, 4, bone.s());
            }
            cv.rect(0, 0, 32, 1, bone.l());
        }
        Plat::Losa => {
            let st = ramp(b.top);
            cv.rect(0, 0, 32, 8, st.m());
            cv.bevel(&st);
            for x in [10, 21] {
                cv.rect(x, 1, 1, 6, st.d());
            }
            // estalactitas bajo la losa
            for (x, h) in [(5.0, 5.0), (16.0, 8.0), (26.0, 4.0)] {
                cv.poly(&[vec2(x - 2.0, 8.0), vec2(x, 8.0 + h), vec2(x + 2.0, 8.0)], st.s());
            }
        }
        Plat::Obsidiana => {
            let ob = Ramp::hex4(0x07060c, 0x15121e, 0x2a2438, 0x8a80c0);
            cv.poly(&[vec2(0.0, 0.0), vec2(32.0, 0.0), vec2(28.0, 8.0), vec2(20.0, 12.0), vec2(10.0, 9.0), vec2(3.0, 8.0)], ob.m());
            cv.bevel(&ob);
            cv.rect(0, 0, 32, 1, hex(b.accent));
        }
        Plat::Madera => {
            let wood = Ramp::hex4(0x2a1208, 0x4a2410, 0x6e3a1a, 0x9a5a2e);
            for y in 0..7 {
                for x in 0..32 {
                    let c = if y == 0 { wood.l() } else if y == 6 { wood.d() } else if x % 8 == 0 { wood.s() } else { wood.m() };
                    cv.set(x, y, c);
                }
            }
            // banderín colgando
            let red = hex(b.accent);
            cv.poly(&[vec2(12.0, 7.0), vec2(20.0, 7.0), vec2(16.0, 16.0)], red);
            cv.poly(&[vec2(14.0, 7.0), vec2(18.0, 7.0), vec2(16.0, 11.0)], hex(0xa83a2a));
        }
    }
    cv
}

fn deco(b: &Biome, li: usize, i: usize) -> Canvas {
    let mut cv = Canvas::new(40, 32);
    let acc = hex(b.accent);
    let bone = Ramp::of(0xd8d0c0);
    let skull = |cv: &mut Canvas, x: f32, y: f32| {
        cv.ellipse_shaded(x, y, 4.0, 3.6, &bone);
        for ex in [-1.5, 1.5] {
            cv.ellipse(x + ex, y + 0.3, 1.0, 1.2, hex(0x140a10));
        }
        cv.set(x as i32, y as i32 + 2, hex(0x140a10));
    };
    match (li, i) {
        (0, 0) => {
            // juncos del río
            for k in 0..6 {
                let x = 12.0 + k as f32 * 3.0;
                let h = 10.0 + (k % 3) as f32 * 5.0;
                cv.line(vec2(x, 31.0), vec2(x + 1.0, 31.0 - h), hex(0x2e5a4a));
                cv.ellipse(x + 1.0, 31.0 - h, 0.8, 2.0, hex(0x6a4a2a));
            }
        }
        (0, _) => {
            // cráneo de perro (Itzcuintlan: lugar de los perros)
            cv.ellipse_shaded(20.0, 26.0, 6.0, 4.0, &bone);
            cv.ellipse_shaded(26.0, 27.0, 3.5, 2.4, &bone);
            cv.poly(&[vec2(15.0, 24.0), vec2(16.0, 18.0), vec2(19.0, 23.0)], bone.m());
            cv.ellipse(19.0, 26.0, 1.2, 1.2, hex(0x140a10));
        }
        (1, 2) => {
            // grieta de lava en la roca (emite luz, ticket 019)
            let st = ramp(b.rock);
            cv.ellipse_shaded(20.0, 27.0, 11.0, 6.0, &st);
            for (k, c) in [(0, 0xff8a1a), (1, 0xffe070)] {
                let mut p = vec2(12.0 + k as f32, 27.0);
                for _ in 0..16 {
                    cv.fp(p, hex(c));
                    p += vec2(1.0, (h01(p.x as i32, k, 416) - 0.5) * 1.6);
                }
            }
        }
        (1, _) => {
            // peñascos
            let st = ramp(b.top);
            cv.ellipse_shaded(18.0, 26.0, 9.0, 6.0, &st);
            if i == 1 {
                cv.ellipse_shaded(27.0, 28.0, 5.0, 4.0, &st);
            }
        }
        (2, _) => {
            // cristales de obsidiana
            let ob = Ramp::hex4(0x07060c, 0x241e36, 0x4a4068, 0xb8b0e0);
            for (x, h, lean) in [(14.0, 18.0, -2.0), (20.0, 26.0, 1.0), (26.0, 14.0, 3.0)] {
                let mut c = Canvas::new(40, 32);
                c.poly(&[vec2(x - 3.0, 32.0), vec2(x + lean, 32.0 - h), vec2(x + 3.0, 32.0)], ob.m());
                c.bevel(&ob);
                cv.blit(&c, 0, 0, true);
            }
        }
        (3, _) => {
            // poste con tiras de tela rasgadas por el viento
            cv.rect(18, 6, 2, 26, hex(0x3a3040));
            for k in 0..3 {
                let y = 8.0 + k as f32 * 5.0;
                let len = 10.0 + k as f32 * 3.0;
                cv.line(vec2(20.0, y), vec2(20.0 + len, y + 2.0), mix(acc, hex(0x6a6a80), k as f32 * 0.3));
            }
        }
        (4, 2) => {
            // brasero de piedra (emite luz, ticket 020)
            cv.rect(14, 22, 12, 10, hex(0x3a1a14));
            cv.rect(12, 20, 16, 3, hex(0x5a2a1c));
            cv.ellipse(20.0, 19.0, 5.0, 2.0, hex(0xff8a1a));
            cv.ellipse(20.0, 18.0, 3.0, 1.5, hex(0xffe070));
        }
        (4, _) => {
            // pantli: estandarte de papel en un asta
            cv.rect(19, 2, 2, 30, hex(0x4a2410));
            cv.rect(21, 3, 10, 14, acc);
            for y in (5..15).step_by(3) {
                cv.rect(22, y, 8, 1, hex(0xa83a2a));
            }
            cv.poly(&[vec2(21.0, 17.0), vec2(31.0, 17.0), vec2(26.0, 21.0)], acc);
        }
        (5, 2) => {
            // antorcha de pared sobre un poste de piedra (emite luz, ticket 020)
            cv.rect(18, 12, 4, 20, hex(0x262e38));
            cv.rect(17, 10, 6, 3, hex(0x3e4856));
            cv.ellipse(20.0, 8.0, 3.0, 4.0, hex(0x6ad0ff));
            cv.ellipse(20.0, 9.0, 1.5, 2.0, hex(0xe0f8ff));
        }
        (5, _) => {
            // flechas clavadas en el suelo
            for (x, lean) in [(14.0, -3.0), (19.0, 1.0), (25.0, 4.0)] {
                cv.line(vec2(x, 31.0), vec2(x + lean, 14.0), hex(0x8a6a3a));
                cv.poly(&[vec2(x + lean - 2.0, 15.0), vec2(x + lean, 11.0), vec2(x + lean + 2.0, 15.0)], hex(0xd84a3a));
                cv.set((x + lean) as i32, 13, hex(0xf0e4c0));
            }
        }
        (6, 0) => {
            // tzompantli pequeño
            cv.rect(10, 8, 2, 24, hex(0x2a0c10));
            cv.rect(28, 8, 2, 24, hex(0x2a0c10));
            cv.rect(10, 10, 20, 2, hex(0x2a0c10));
            for k in 0..3 {
                skull(&mut cv, 14.0 + k as f32 * 6.0, 15.0);
            }
        }
        (6, _) => {
            // ofrenda: corazón en un cuauhxicalli
            cv.ellipse_shaded(20.0, 28.0, 7.0, 3.0, &Ramp::of(0x6a5a50));
            cv.ellipse_shaded(20.0, 24.0, 3.5, 3.0, &Ramp::of(0xc02030));
            cv.set(19, 23, hex(0xff8a8a));
        }
        (7, _) => {
            // hongos luminosos
            for (x, h) in [(14.0, 6.0), (19.0, 10.0), (24.0, 5.0)] {
                cv.rect(x as i32, 31 - h as i32, 1, h as i32, hex(0x9ab0c0));
                cv.ellipse_shaded(x + 0.5, 31.0 - h, 3.0, 1.8, &Ramp::hex4(0x0a4a50, 0x1a8a8a, 0x4ae0d0, 0xd0fff8));
            }
        }
        (_, 0) => {
            // brasero de humo
            cv.poly(&[vec2(12.0, 20.0), vec2(28.0, 20.0), vec2(24.0, 31.0), vec2(16.0, 31.0)], hex(0x3a3030));
            cv.rect(12, 20, 16, 2, hex(0x6a5a50));
            for k in 0..4 {
                cv.set(15 + k * 3, 19, acc);
            }
        }
        _ => {
            skull(&mut cv, 16.0, 27.0);
            skull(&mut cv, 24.0, 28.0);
            skull(&mut cv, 20.0, 22.0);
        }
    }
    cv.outline();
    cv
}

fn bg(b: &Biome, li: usize) -> Vec<Layer> {
    let mut s = Canvas::new(640, 360);
    sky(&mut s, &b.sky);
    let acc = hex(b.accent);
    // bruma o resplandor del inframundo
    for y in 0..360 {
        for x in 0..640 {
            let n = fbm(x as f32 / 80.0, y as f32 / 30.0, 300 + li as i32, 1000);
            if n > 0.64 {
                s.set(x, y, Color::new(acc.r, acc.g, acc.b, (n - 0.64) * 0.5));
            }
        }
    }
    let r = ramp(b.rock);
    let (far_lit, far_dark) = (mix(hex(b.rock[2]), hex(b.sky[2].1), 0.5), mix(hex(b.rock[0]), hex(b.sky[1].1), 0.4));
    let mut far = Canvas::wrapped(640, 220);
    let mut near = Canvas::wrapped(640, 200);
    match li {
        0 => {
            // cañón y río de las almas
            mountain(&mut far, 120.0, 40.0, 200.0, 220.0, far_lit, far_dark, None, 401);
            mountain(&mut far, 460.0, 60.0, 220.0, 220.0, far_lit, far_dark, None, 402);
            // cráneos gigantes tallados en los acantilados (moodboard 5)
            let carved = Ramp::hex4(0x0a161c, 0x12262e, 0x1c3a44, 0x2e5a64);
            for k in 0..3 {
                let x = 100.0 + k as f32 * 210.0 + h01(k, 5, 405) * 30.0;
                let y = 34.0 + h01(k, 6, 405) * 16.0;
                // columna de roca que sostiene el cráneo hasta el fondo
                far.rect((x - 22.0) as i32, y as i32, 44, 220 - y as i32, carved.d());
                far.ellipse_shaded(x, y, 30.0, 26.0, &carved);
                far.ellipse_shaded(x, y + 24.0, 19.0, 12.0, &carved);
                for ex in [-12.0, 12.0] {
                    far.ellipse(x + ex, y + 2.0, 7.0, 8.0, hex(0x03080a));
                    far.ellipse(x + ex, y + 3.0, 2.0, 2.0, Color::new(1.0, 0.25, 0.2, 0.8));
                }
                far.poly(&[vec2(x - 4.0, y + 15.0), vec2(x, y + 7.0), vec2(x + 4.0, y + 15.0)], hex(0x03080a));
                for t in 0..6 {
                    far.rect((x - 13.0 + t as f32 * 4.5) as i32, (y + 27.0) as i32, 3, 6, carved.l());
                }
            }
            // río de sangre con calaveras flotando
            let blood = [0x1a0204, 0x3a0608, 0x6a0c10, 0xb02020];
            for y in 150..200 {
                for x in 0..640 {
                    let n = fbm(x as f32 / 24.0, y as f32 / 4.0, 403, 27);
                    let c = if n > 0.66 { blood[3] } else if n > 0.5 { blood[2] } else if n > 0.36 { blood[1] } else { blood[0] };
                    near.set(x, y, hex(c));
                }
            }
            let bone = Ramp::of(0xd8d0c0);
            for k in 0..9 {
                let x = k as f32 * 72.0 + h01(k, 1, 404) * 30.0;
                let y = 158.0 + h01(k, 2, 404) * 30.0;
                near.ellipse_shaded(x, y, 4.0, 3.4, &bone);
                for ex in [-1.5, 1.5] {
                    near.ellipse(x + ex, y + 0.3, 1.0, 1.1, hex(0x140a10));
                }
            }
            for k in 0..8 {
                let x = k as f32 * 80.0 + h01(k, 1, 406) * 30.0;
                near.ellipse_shaded(x, 150.0, 14.0 + h01(k, 2, 406) * 10.0, 8.0, &r);
            }
        }
        1 => {
            // dos cordilleras enormes que se miran
            mountain(&mut far, 100.0, 10.0, 160.0, 220.0, far_lit, far_dark, None, 411);
            mountain(&mut far, 540.0, 10.0, 160.0, 220.0, far_lit, far_dark, None, 412);
            // cascadas de lava entre los cerros (moodboard 1)
            lava_falls(&mut far, 4, 414, 60.0);
            mountain(&mut near, 320.0, 40.0, 180.0, 200.0, hex(b.rock[2]), hex(b.rock[0]), None, 413);
        }
        2 => {
            // agujas de obsidiana
            let ob = Ramp::hex4(0x030205, 0x0a0810, 0x16121e, 0x6a5a9a);
            for (cv, n, hmax, seed) in [(&mut far, 12, 200.0, 421), (&mut near, 9, 170.0, 422)] {
                let hh = cv.h as f32;
                for k in 0..n {
                    let x = k as f32 * (640.0 / n as f32) + h01(k, 1, seed) * 30.0;
                    let h = 60.0 + h01(k, 2, seed) * hmax;
                    let w = 8.0 + h01(k, 3, seed) * 12.0;
                    cv.poly(&[vec2(x - w, hh), vec2(x, hh - h), vec2(x + w, hh)], ob.s());
                    cv.line(vec2(x - 1.0, hh - h + 4.0), vec2(x - w * 0.5, hh), ob.l());
                    // filo de jade luminoso (moodboard 3)
                    cv.line(vec2(x, hh - h), vec2(x - w, hh), Color::new(0.24, 0.94, 0.63, 0.55));
                }
            }
        }
        3 => {
            // noche estrellada y mar de nubes (moodboard 2)
            for k in 0..140 {
                let x = h01(k, 1, 432) * 640.0;
                let y = h01(k, 2, 432) * 230.0;
                let c = if k % 9 == 0 { Color::new(1.0, 1.0, 0.9, 1.0) } else { Color::new(0.7, 0.75, 1.0, 0.5 + h01(k, 3, 432) * 0.5) };
                s.set(x as i32, y as i32, c);
                if k % 13 == 0 {
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        s.set(x as i32 + dx, y as i32 + dy, Color::new(0.8, 0.85, 1.0, 0.5));
                    }
                }
            }
            let cloud = Ramp::hex4(0x2a3260, 0x4a5490, 0x8a92c8, 0xd8dcf4);
            for k in 0..7 {
                let x = k as f32 * 95.0 + h01(k, 4, 433) * 40.0;
                let y = 120.0 + h01(k, 5, 433) * 50.0;
                for b in 0..4 {
                    let bx = x + b as f32 * 14.0 - 20.0;
                    far.ellipse_shaded(bx, y - (b % 2) as f32 * 6.0, 16.0, 11.0, &cloud);
                }
                far.rect((x - 36.0) as i32, y as i32 + 4, 80, 220 - y as i32, cloud.d());
            }
            for k in 0..30 {
                let y = 20.0 + h01(k, 1, 431) * 180.0;
                let x = h01(k, 2, 431) * 640.0;
                near.line(vec2(x, y), vec2(x + 30.0 + h01(k, 3, 431) * 40.0, y + 1.0), Color::new(0.85, 0.88, 0.95, 0.35));
            }
        }
        4 => {
            // pirámides lejanas al atardecer, con el portal encendido (moodboard 6): en el cielo fijo,
            // para que asomen por encima de los muros
            let pyr = mix(hex(b.sky[1].1), hex(0x10040c), 0.55);
            for (cx, w, h) in [(210.0, 300.0, 150.0), (520.0, 170.0, 90.0)] {
                let tiers = 7;
                let base = 300.0;
                for t in 0..tiers {
                    let tw = w * (1.0 - t as f32 / tiers as f32 * 0.82);
                    let y = base - (t + 1) as f32 * h / tiers as f32;
                    s.rect((cx - tw / 2.0) as i32, y as i32, tw as i32, (h / tiers as f32) as i32 + 1, pyr);
                    s.rect((cx - tw / 2.0) as i32, y as i32, tw as i32, 1, mix(pyr, acc, 0.3));
                }
                let (dw, dh) = (w * 0.06, h * 0.3);
                s.ellipse(cx, base - dh / 2.0, dw * 2.5, dh, Color::new(1.0, 0.6, 0.2, 0.25));
                s.rect((cx - dw / 2.0) as i32, (base - dh) as i32, dw as i32, dh as i32, hex(0xffb040));
                s.rect((cx - dw / 4.0) as i32, (base - dh) as i32 + 3, (dw / 2.0) as i32, dh as i32 - 3, hex(0xfff0b0));
            }
            // filas de estandartes en lo alto de muros
            for k in 0..10 {
                let x = k as f32 * 64.0 + 10.0;
                far.rect(x as i32, 40, 3, 180, far_dark);
                far.rect(x as i32 + 3, 44, 22, 34, mix(acc, far_dark, 0.45));
                far.poly(&[vec2(x + 3.0, 78.0), vec2(x + 25.0, 78.0), vec2(x + 14.0, 90.0)], mix(acc, far_dark, 0.45));
            }
            // llanura oscura con pasto seco
            for x in 0..640 {
                let top = 150 + (fbm(x as f32 / 30.0, 0.0, 441, 21) * 14.0) as i32;
                for y in top..200 {
                    near.set(x, y, if y < top + 2 { hex(b.rock[1]) } else { hex(b.rock[0]) });
                }
                if x % 3 == 0 {
                    near.line(vec2(x as f32, top as f32), vec2(x as f32 + 1.0, top as f32 - 3.0 - h01(x, 1, 442) * 4.0), hex(b.rock[1]));
                }
            }
        }
        5 => {
            // muralla de sillares acribillada de flechas, con pilares de cráneos (moodboard 4)
            for x in 0..640 {
                for y in 60..220 {
                    let row = y / 14;
                    let mortar = y % 14 == 0 || (x + row * 13) % 30 == 0;
                    far.set(x, y, if mortar { mix(far_dark, BLACK, 0.4) } else if (row + x / 30) % 3 == 0 { mix(far_dark, far_lit, 0.25) } else { far_dark });
                }
            }
            let skull_c = Ramp::hex4(0x2a3038, 0x4a5460, 0x7a8490, 0xb0b8c0);
            for k in 0..4 {
                let px = k as f32 * 160.0 + 70.0;
                far.rect(px as i32 - 12, 40, 24, 180, mix(far_dark, far_lit, 0.15));
                for row in 0..6 {
                    let y = 52.0 + row as f32 * 26.0;
                    far.ellipse_shaded(px, y, 8.0, 7.0, &skull_c);
                    for ex in [-3.0, 3.0] {
                        far.ellipse(px + ex, y + 1.0, 2.0, 2.2, hex(0x05070a));
                    }
                    far.rect(px as i32 - 3, y as i32 + 6, 6, 2, skull_c.s());
                }
            }
            for k in 0..70 {
                let x = h01(k, 1, 451) * 640.0;
                let y = 100.0 + h01(k, 2, 451) * 110.0;
                far.line(vec2(x, y), vec2(x - 8.0, y - 6.0), mix(acc, far_dark, 0.3));
            }
        }
        6 => {
            // cueva de lava y sangre (moodboard 1): cascadas entre jaguares de piedra
            lava_falls(&mut far, 5, 461, 30.0);
            for k in 0..4 {
                let x = k as f32 * 160.0 + 20.0;
                // jaguar sentado
                let jx = x + 130.0;
                near.ellipse(jx, 170.0, 14.0, 24.0, hex(b.rock[1]));
                near.ellipse(jx + 4.0, 140.0, 9.0, 8.0, hex(b.rock[1]));
                near.set(jx as i32 + 7, 139, acc);
            }
        }
        7 => {
            // lago subterráneo y estalactitas
            for k in 0..22 {
                let x = k as f32 * 30.0 + h01(k, 1, 471) * 14.0;
                let len = 30.0 + h01(k, 2, 471) * 110.0;
                far.taper(vec2(x, 0.0), vec2(x + 1.0, len), 8.0 + h01(k, 3, 471) * 6.0, 1.0, &r);
            }
            for y in 160..200 {
                for x in 0..640 {
                    let n = fbm(x as f32 / 30.0, y as f32 / 3.0, 472, 21);
                    near.set(x, y, if n > 0.66 { mix(acc, hex(0x02060c), 0.6) } else { hex(0x02060c) });
                }
            }
        }
        _ => {
            // palacio de Mictlantecuhtli entre tzompantlis y columnas de humo (moodboard 4)
            let mid = mix(far_dark, far_lit, 0.4);
            for x in [30.0, 450.0] {
                for px in [x, x + 140.0] {
                    far.rect(px as i32, 60, 6, 160, far_dark);
                }
                for row in 0..5 {
                    let y = 74.0 + row as f32 * 26.0;
                    far.rect(x as i32, y as i32, 146, 3, far_dark);
                    for k in 0..12 {
                        let sx = x + 9.0 + k as f32 * 11.5;
                        far.ellipse(sx, y + 8.0, 4.2, 3.8, mix(hex(0xc8d0c0), far_dark, 0.45));
                        far.set(sx as i32 - 1, (y + 8.0) as i32, hex(0x050806));
                        far.set(sx as i32 + 1, (y + 8.0) as i32, hex(0x050806));
                    }
                }
            }
            far.rect(220, 60, 200, 160, far_dark);
            far.rect(250, 30, 140, 30, far_dark);
            far.rect(300, 140, 40, 80, hex(0x020202));
            for k in 0..9 {
                far.rect(225 + k * 22, 70, 6, 150, mid);
            }
            for k in 0..6 {
                let x = 40.0 + k as f32 * 110.0;
                for j in 0..30 {
                    let y = 200.0 - j as f32 * 7.0;
                    let wob = (j as f32 * 0.6 + k as f32).sin() * 6.0;
                    near.ellipse(x + wob, y, 8.0 + j as f32 * 0.5, 6.0, Color::new(0.3, 0.28, 0.28, 0.35));
                }
            }
        }
    }
    let mid = mid_layer(b, li, far_dark);
    vec![
        layer(s, 0.0, 0.0, 0.0),
        layer(far, 0.12, VH - 110.0, 0.0),
        layer(mid, 0.2, VH - 104.0, 0.0),
        layer(near, 0.3, VH - 100.0, if li == 3 { 30.0 } else { 0.0 }),
    ]
}

/// Cascadas de lava con su charco brillante (moodboard 1; niveles 2 y 7).
fn lava_falls(cv: &mut Canvas, n: i32, seed: i32, x_start: f32) {
    let lava = [0x6a1406, 0xc0400c, 0xff8a1a, 0xffe070];
    let hgt = cv.h;
    let step = 640.0 / n as f32;
    for k in 0..n {
        let x0 = x_start + k as f32 * step + h01(k, 1, seed) * 40.0;
        let wid = 5.0 + h01(k, 2, seed) * 6.0;
        for y in 0..hgt {
            let sway = (y as f32 / 18.0 + k as f32).sin() * 1.5;
            for dx in -(wid as i32) - 3..=(wid as i32) + 3 {
                let d = dx as f32 - sway;
                let x = (x0 + dx as f32) as i32;
                if d.abs() <= wid {
                    let core = 1.0 - d.abs() / wid;
                    let nz = fbm(x as f32 / 3.0, y as f32 / 9.0 - k as f32, seed + 1, 213) * 0.4;
                    let i = ((core + nz) * 2.2).clamp(0.0, 3.0) as usize;
                    cv.set(x, y, hex(lava[i]));
                } else if d.abs() <= wid + 3.0 {
                    cv.set(x, y, Color::new(1.0, 0.4, 0.1, 0.25));
                }
            }
        }
        cv.ellipse(x0, hgt as f32 - 6.0, wid * 3.0, 5.0, hex(lava[2]));
        cv.ellipse(x0, hgt as f32 - 6.0, wid * 1.6, 2.5, hex(lava[3]));
    }
}

/// Capa intermedia de paralaje (ticket 018): siluetas entre el horizonte y la capa cercana.
/// Pilares labrados en los niveles de piedra, agujas en los de obsidiana y peñascos en el resto.
fn mid_layer(b: &Biome, li: usize, far_dark: Color) -> Canvas {
    let mut cv = Canvas::wrapped(640, 200);
    let body = mix(far_dark, hex(b.rock[0]), 0.45);
    let lit = mix(body, hex(b.accent), 0.18);
    let seed = 520 + li as i32;
    match b.rock_style {
        Rock::Labrada => {
            // pilares y dinteles en ruinas
            let mut x = 20.0;
            while x < 640.0 {
                let w = 16.0 + h01(x as i32, 1, seed) * 14.0;
                let top = 60.0 + h01(x as i32, 2, seed) * 70.0;
                cv.rect(x as i32, top as i32, w as i32, 200 - top as i32, body);
                cv.rect(x as i32, top as i32, 2, 200 - top as i32, lit);
                cv.rect(x as i32 - 3, top as i32 - 4, w as i32 + 6, 5, body);
                x += 60.0 + h01(x as i32, 3, seed) * 90.0;
            }
        }
        Rock::Vidrio => {
            // agujas de obsidiana
            let mut x = 0.0;
            while x < 640.0 {
                let hgt = 60.0 + h01(x as i32, 4, seed) * 110.0;
                let half = 6.0 + h01(x as i32, 5, seed) * 10.0;
                cv.poly(&[vec2(x - half, 200.0), vec2(x + 1.0, 200.0 - hgt), vec2(x + half, 200.0)], body);
                cv.line(vec2(x + 1.0, 200.0 - hgt), vec2(x - half * 0.4, 200.0), lit);
                x += 22.0 + h01(x as i32, 6, seed) * 40.0;
            }
        }
        Rock::Natural => {
            for x in 0..640 {
                let n = fbm(x as f32 / 40.0, 0.0, seed, 16);
                let top = (90.0 + n * 90.0) as i32;
                for y in top..200 {
                    cv.set(x, y, if y < top + 2 { lit } else { body });
                }
            }
        }
    }
    cv
}

/// Primer plano (ticket 018): siluetas oscuras y semitransparentes al pie de la pantalla que se mueven
/// más rápido que el mundo. `kind`: 0 peñascos, 1 huesos, 2 picos, 3 plantas.
pub fn foreground(color: Color, kind: u8, seed: i32) -> Canvas {
    let mut cv = Canvas::wrapped(640, 64);
    let c = Color::new(color.r, color.g, color.b, 0.9);
    for x in 0..640 {
        let n = fbm(x as f32 / 26.0, 0.0, seed, 24);
        let top = (40.0 + n * 26.0) as i32;
        for y in top.min(63)..64 {
            cv.set(x, y, c);
        }
    }
    let mut x = 10.0;
    while x < 640.0 {
        let hx = h01(x as i32, 9, seed);
        let base = 48.0;
        match kind {
            1 => {
                // costillas y cráneos
                for k in 0..4 {
                    let a = -0.6 + k as f32 * 0.4;
                    cv.line(vec2(x, base), vec2(x + a.sin() * 14.0, base - 14.0 - hx * 8.0), c);
                }
                cv.ellipse(x + 10.0, base - 2.0, 5.0, 4.0, c);
            }
            2 => {
                let h = 14.0 + hx * 18.0;
                cv.poly(&[vec2(x - 4.0, base + 4.0), vec2(x, base - h), vec2(x + 4.0, base + 4.0)], c);
            }
            3 => {
                for k in 0..5 {
                    let a = -0.9 + k as f32 * 0.45;
                    let tip = vec2(x + a.sin() * 18.0, base - 10.0 - (1.0 - a.abs()) * 16.0 - hx * 6.0);
                    cv.line(vec2(x, base + 4.0), tip, c);
                    cv.line(vec2(x + 1.0, base + 4.0), tip + vec2(1.0, 0.0), c);
                }
            }
            _ => {
                cv.ellipse(x, base, 10.0 + hx * 10.0, 8.0 + hx * 6.0, c);
            }
        }
        x += 70.0 + hx * 110.0;
    }
    cv
}

/// Primer plano de cada nivel: color casi negro de su roca y el tipo de silueta.
pub fn foreground_for(li: usize) -> Canvas {
    let b = &BIOMES[li];
    let kind = match li {
        0 | 8 => 1,
        2 | 3 => 2,
        4 => 3,
        _ => 0,
    };
    let dark = hex(b.rock[0]);
    foreground(Color::new(dark.r * 0.5, dark.g * 0.5, dark.b * 0.6, 1.0), kind, 610 + li as i32)
}

/// Arte generado de un bioma: superficies (3), rellenos (3), plataforma, decoraciones (3) y fondo.
pub struct BiomeArt {
    pub tops: Vec<Canvas>,
    pub fills: Vec<Canvas>,
    pub plat: Canvas,
    pub decos: Vec<Canvas>,
    pub bg: Vec<Layer>,
}

/// Estilo del terreno horneado de cada nivel (ticket 018): roca, lo que cuelga del techo y acento.
pub fn terrain_style(li: usize) -> (crate::terrain::Style, crate::terrain::Hang, Color) {
    use crate::terrain::{Hang, Style};
    let b = &BIOMES[li];
    let style = match b.rock_style {
        Rock::Natural => Style::Natural,
        Rock::Labrada => Style::Labrada,
        Rock::Vidrio => Style::Vidrio,
    };
    let hang = match li {
        0 | 8 => Hang::Huesos,
        2 | 3 => Hang::Astillas,
        6 | 7 => Hang::Goteo,
        _ => Hang::Roca,
    };
    (style, hang, hex(b.accent))
}

pub fn art(li: usize) -> BiomeArt {
    let b = &BIOMES[li];
    BiomeArt {
        tops: (0..3).map(|v| top_tile(b, li, v)).collect(),
        fills: (0..3).map(|v| fill_tile(b, li, v)).collect(),
        plat: plat_tile(b),
        decos: (0..3).map(|i| deco(b, li, i)).collect(),
        bg: bg(b, li),
    }
}

/// Tile de agua (ríos y aguas oscuras): 32×32, superficie animada aparte.
pub fn water_tile(li: usize) -> Canvas {
    let mut cv = Canvas::new(32, 32);
    let deep = match li {
        7 => [0x02060c, 0x061220, 0x0c2236],
        // Apanohuaya: río de sangre (moodboard 5, ticket 019)
        0 => [0x240406, 0x4a0a0e, 0x7a1418],
        _ => [0x0a2a30, 0x14454a, 0x226a6a],
    };
    for y in 0..32 {
        for x in 0..32 {
            let n = fbm(x as f32 / 8.0, y as f32 / 3.0, 500 + li as i32, 4);
            let i = n + bayer(x, y) * 0.1;
            let c = if i > 0.62 { deep[2] } else if i > 0.4 { deep[1] } else { deep[0] };
            let mut c = hex(c);
            c.a = 0.85;
            cv.set(x, y, c);
        }
    }
    cv
}
