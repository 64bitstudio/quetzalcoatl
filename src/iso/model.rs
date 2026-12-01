//! Personajes en vóxeles finos, horneados a sprites (ticket 060; las 8 direcciones y la animación llegan en el 065).
//! Los modelos son los del piloto aprobado (`tools/piloto-iso/src/chars.rs`).
#![allow(clippy::too_many_arguments)]
use super::hash3;

/// Tipo del héroe (Ehécatl-Quetzalcóatl).
pub const HERO: i32 = 999;
/// Vóxeles finos por vóxel del mundo: el héroe se dibuja algo más grande que la gente.
pub const HERO_SCALE: f32 = 2.7;
pub const PEOPLE_SCALE: f32 = 3.2;
pub const DX: i32 = 18;
pub const DY: i32 = 18;
pub const DZ: i32 = 60;

// materiales de personaje
pub const SKIN: u8 = 1;
pub const HAIR: u8 = 2;
pub const WHITE: u8 = 3;
pub const CREAM: u8 = 4;
pub const RED: u8 = 5;
pub const BLUE: u8 = 6;
pub const TURQ: u8 = 7;
pub const JADE: u8 = 8;
pub const GOLD: u8 = 9;
pub const QUETZAL: u8 = 10;
pub const QUETZAL_D: u8 = 11;
pub const JAG: u8 = 12;
pub const EAGLE: u8 = 13;
pub const BEAK: u8 = 14;
pub const PAINT: u8 = 15;
pub const WOOD: u8 = 16;
pub const OBSID: u8 = 17;
pub const SANDAL: u8 = 18;
pub const SHELL: u8 = 19;
pub const INDIGO: u8 = 20;
pub const BASKET: u8 = 21;
pub const LIP: u8 = 22;
pub const ROBE: u8 = 23;
pub const ORANGE: u8 = 24;
pub const EYE: u8 = 25;
pub const POT: u8 = 26;
pub const MAIZE: u8 = 27;

pub struct Model {
    pub m: Vec<u8>,
}
impl Model {
    fn new() -> Model {
        Model { m: vec![0; (DX * DY * DZ) as usize] }
    }
    pub fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        if x < 0 || y < 0 || z < 0 || x >= DX || y >= DY || z >= DZ {
            return 0;
        }
        self.m[((z * DY + y) * DX + x) as usize]
    }
    fn set(&mut self, x: i32, y: i32, z: i32, v: u8) {
        if x < 0 || y < 0 || z < 0 || x >= DX || y >= DY || z >= DZ {
            return;
        }
        self.m[((z * DY + y) * DX + x) as usize] = v;
    }
    fn fill(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, v: u8) {
        for z in z0..z1 {
            for y in y0..y1 {
                for x in x0..x1 {
                    self.set(x, y, z, v);
                }
            }
        }
    }
    /// borra (para tallar)
    fn clear(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32) {
        self.fill(x0, y0, z0, x1, y1, z1, 0);
    }
    /// disco vertical en el plano x = cte (mira hacia +x)
    fn disk_x(&mut self, x0: i32, x1: i32, cy: f32, cz: f32, r: f32, f: impl Fn(f32) -> u8) {
        for z in 0..DZ {
            for y in 0..DY {
                let d = ((y as f32 + 0.5 - cy).powi(2) + (z as f32 + 0.5 - cz).powi(2)).sqrt();
                if d <= r {
                    for x in x0..x1 {
                        self.set(x, y, z, f(d / r));
                    }
                }
            }
        }
    }
}

// Coordenadas: el cuerpo mira hacia +y (la cara visible a la izquierda de la pantalla); +x es su derecha.
// Centro del cuerpo en x ≈ 9, y ≈ 9.
struct Body {
    skin: u8,
    legs: u8,
    loin: u8,
    torso: u8,
    arms: u8,
    feet: u8,
}

fn humano(m: &mut Model, b: &Body) {
    // pies con sandalias (cactli)
    m.fill(6, 8, 0, 8, 12, 1, b.feet);
    m.fill(10, 8, 0, 12, 12, 1, b.feet);
    // piernas
    m.fill(6, 8, 1, 8, 10, 13, b.legs);
    m.fill(10, 8, 1, 12, 10, 13, b.legs);
    // correas de la sandalia
    m.fill(6, 8, 1, 8, 10, 2, b.feet);
    m.fill(10, 8, 1, 12, 10, 2, b.feet);
    // cadera
    m.fill(6, 7, 12, 12, 11, 16, b.loin);
    // torso: cintura y pecho
    m.fill(6, 7, 16, 12, 11, 20, b.torso);
    m.fill(5, 7, 20, 13, 11, 26, b.torso);
    // brazos y manos
    m.fill(3, 8, 15, 5, 10, 26, b.arms);
    m.fill(13, 8, 15, 15, 10, 26, b.arms);
    m.fill(3, 8, 13, 5, 10, 15, b.skin);
    m.fill(13, 8, 13, 15, 10, 15, b.skin);
    m.fill(3, 7, 24, 5, 11, 26, b.torso);
    m.fill(13, 7, 24, 15, 11, 26, b.torso);
    // cuello y cabeza
    m.fill(8, 8, 26, 10, 10, 27, b.skin);
    m.fill(7, 7, 27, 12, 12, 34, b.skin);
    // nariz, ojos, boca
    m.set(9, 12, 30, b.skin);
    m.set(8, 11, 31, EYE);
    m.set(10, 11, 31, EYE);
    m.set(9, 11, 28, LIP);
}

fn pelo(m: &mut Model, largo: bool) {
    m.fill(7, 7, 32, 12, 12, 35, HAIR); // coronilla
    m.fill(7, 7, 27, 12, 8, 34, HAIR); // nuca
    m.fill(7, 8, 30, 8, 11, 34, HAIR); // lados
    m.fill(11, 8, 30, 12, 11, 34, HAIR);
    // fleco: deja libre la cara
    m.clear(8, 11, 27, 11, 12, 32);
    m.fill(8, 11, 33, 11, 12, 34, HAIR);
    if largo {
        m.fill(7, 6, 18, 12, 8, 34, HAIR);
    }
}

fn orejeras(m: &mut Model, c: u8) {
    m.set(6, 9, 30, c);
    m.set(12, 9, 30, c);
}

/// tilmatli anudado al hombro derecho, cae por la espalda
fn tilma(m: &mut Model, c: u8, borde: u8) {
    m.fill(4, 6, 12, 14, 7, 26, c);
    m.fill(4, 7, 22, 6, 10, 26, c);
    m.fill(12, 7, 22, 14, 10, 26, c);
    m.fill(4, 6, 12, 14, 7, 14, borde);
    for x in (4..14).step_by(3) {
        m.set(x, 6, 14, borde);
    }
    m.fill(12, 10, 24, 14, 11, 26, c); // nudo
}

fn maxtlatl(m: &mut Model, c: u8, franja: u8) {
    m.fill(6, 7, 12, 12, 11, 16, c);
    m.fill(8, 11, 8, 10, 12, 16, c); // faldón delantero
    m.fill(8, 6, 8, 10, 7, 16, c);
    m.fill(8, 11, 8, 10, 12, 9, franja);
}

fn chimalli(m: &mut Model, a: u8, b: u8) {
    // escudo redondo en la mano izquierda... visible por la cara +x
    m.disk_x(15, 17, 10.5, 19.0, 6.5, |r| if r > 0.82 { GOLD } else if r > 0.55 { a } else if r > 0.3 { b } else { a });
    // fleco de plumas colgando
    for y in 6..16 {
        let l = 3 + (y % 2);
        m.fill(16, y, 12 - l, 17, y + 1, 13, if y % 3 == 0 { RED } else { QUETZAL });
    }
}

fn macuahuitl(m: &mut Model) {
    // en la mano derecha (lado -x... la sostiene al frente, vertical)
    m.fill(3, 9, 6, 4, 10, 34, WOOD);
    for z in (16..34).step_by(2) {
        m.set(3, 8, z, OBSID);
        m.set(3, 10, z, OBSID);
    }
}

pub fn build(kind: i32) -> Model {
    let mut m = Model::new();
    let k = kind;
    match k {
        999 => heroe(&mut m),
        0 => tenoch(&mut m),
        _ if k >= 100 && k % 2 == 0 => jaguar(&mut m),
        _ if k >= 100 => aguila(&mut m),
        _ if k % 5 == 0 => sacerdote(&mut m),
        _ if k % 3 == 0 => mujer(&mut m, k),
        _ => macehual(&mut m, k),
    }
    m
}

fn heroe(m: &mut Model) {
    // Ehécatl-Quetzalcóatl: cuerpo pintado de negro, máscara bucal roja, gorro cónico de ocelote,
    // joyel de caracol cortado, capa de plumas de quetzal y bastón curvo.
    let b = Body { skin: PAINT, legs: PAINT, loin: WHITE, torso: PAINT, arms: PAINT, feet: GOLD };
    // capa de quetzal (detrás)
    for x in 3..16 {
        let bajo = 6 + ((x * 7) % 3);
        m.fill(x, 5, bajo, x + 1, 7, 26, if x % 2 == 0 { QUETZAL } else { QUETZAL_D });
        m.set(x, 5, bajo, if x % 3 == 0 { RED } else { BLUE });
    }
    humano(m, &b);
    maxtlatl(m, WHITE, RED);
    // brazaletes y ajorcas de oro
    m.fill(3, 8, 17, 5, 10, 18, GOLD);
    m.fill(13, 8, 17, 15, 10, 18, GOLD);
    m.fill(6, 8, 3, 8, 10, 4, GOLD);
    m.fill(10, 8, 3, 12, 10, 4, GOLD);
    // joyel de viento (caracol cortado) sobre el pecho
    m.fill(8, 11, 19, 11, 12, 24, SHELL);
    m.set(9, 11, 21, PAINT);
    m.set(9, 12, 22, SHELL);
    // collar de jade
    m.fill(7, 11, 25, 12, 12, 26, JADE);
    // pelo y gorro cónico (copilli) de piel de ocelote
    pelo(m, true);
    for z in 35..50 {
        let r = 2 - (z - 35) / 6;
        m.fill(9 - r, 8 - r, z, 10 + r, 9 + r, z + 1, JAG);
    }
    m.fill(7, 7, 34, 12, 12, 35, RED); // banda
    m.fill(7, 7, 35, 12, 8, 36, WHITE);
    // máscara bucal roja (pico) cubriendo boca y nariz
    m.fill(8, 12, 27, 11, 14, 30, RED);
    m.fill(9, 14, 27, 10, 15, 29, RED);
    m.fill(8, 11, 27, 11, 12, 30, RED);
    // ojos blancos sobre la cara negra
    m.set(8, 11, 31, WHITE);
    m.set(10, 11, 31, WHITE);
    orejeras(m, GOLD);
    // abanico de plumas de quetzal detrás de la cabeza
    for i in -3i32..=3 {
        let (mut fx, mut fz) = (9.5f32, 31.0f32);
        for s in 0..14 {
            fx += i as f32 * 0.38;
            fz += 1.0;
            let c = if s > 11 { RED } else if s % 4 == 0 { QUETZAL_D } else { QUETZAL };
            m.set(fx as i32, 5, fz as i32, c);
            m.set(fx as i32, 6, fz as i32, c);
        }
    }
    // bastón curvo (en la mano derecha, lado +x)
    m.fill(15, 9, 0, 16, 10, 38, WOOD);
    m.set(15, 10, 38, GOLD);
    m.set(15, 11, 38, GOLD);
    m.set(15, 12, 37, GOLD);
    m.set(15, 12, 36, GOLD);
}

fn tenoch(m: &mut Model) {
    let b = Body { skin: SKIN, legs: SKIN, loin: WHITE, torso: SKIN, arms: SKIN, feet: SANDAL };
    humano(m, &b);
    maxtlatl(m, WHITE, RED);
    // tilmatli blanco de borde rojo y negro, anudado al frente
    tilma(m, WHITE, RED);
    m.fill(5, 10, 14, 13, 11, 26, WHITE);
    m.fill(5, 10, 14, 13, 11, 15, RED);
    m.fill(5, 10, 15, 13, 11, 16, HAIR);
    m.clear(8, 10, 16, 10, 11, 26); // abertura al frente
    pelo(m, false);
    // cinta roja y pluma de garza (aztatl)
    m.fill(7, 7, 33, 12, 12, 34, RED);
    m.fill(9, 7, 34, 10, 8, 42, WHITE);
    m.fill(9, 8, 39, 10, 9, 42, WHITE);
    orejeras(m, JADE);
    // bastón de mando
    m.fill(2, 9, 0, 3, 10, 36, WOOD);
    m.fill(2, 9, 36, 3, 10, 38, GOLD);
}

fn jaguar(m: &mut Model) {
    let b = Body { skin: SKIN, legs: JAG, loin: JAG, torso: JAG, arms: JAG, feet: SANDAL };
    humano(m, &b);
    // yelmo: cabeza de jaguar con las fauces abiertas; la cara asoma entre ellas
    m.fill(6, 6, 27, 13, 12, 37, JAG);
    m.fill(7, 11, 27, 12, 13, 32, SKIN); // rostro
    m.set(8, 12, 30, EYE);
    m.set(10, 12, 30, EYE);
    m.set(9, 12, 28, LIP);
    m.fill(6, 11, 32, 13, 15, 36, JAG); // hocico superior
    m.fill(7, 14, 31, 12, 15, 32, WHITE); // colmillos
    m.set(7, 14, 30, WHITE);
    m.set(11, 14, 30, WHITE);
    m.fill(7, 12, 25, 12, 14, 27, JAG); // mandíbula
    m.fill(8, 14, 35, 9, 15, 36, EYE); // ojos del jaguar
    m.fill(10, 14, 35, 11, 15, 36, EYE);
    m.set(9, 15, 34, HAIR); // nariz
    m.fill(6, 7, 37, 8, 9, 39, JAG); // orejas
    m.fill(11, 7, 37, 13, 9, 39, JAG);
    // penacho
    for i in 0..4 {
        m.fill(8 + i % 2, 6, 37 + i, 10, 7, 45 - i, if i % 2 == 0 { QUETZAL } else { RED });
    }
    chimalli(m, RED, GOLD);
    macuahuitl(m);
}

fn aguila(m: &mut Model) {
    let b = Body { skin: SKIN, legs: EAGLE, loin: WHITE, torso: EAGLE, arms: EAGLE, feet: SANDAL };
    humano(m, &b);
    // pechera blanca y alas en los brazos
    m.fill(6, 11, 16, 12, 12, 25, WHITE);
    m.fill(2, 7, 14, 3, 11, 26, EAGLE);
    m.fill(15, 7, 14, 16, 11, 26, EAGLE);
    // yelmo de águila con el pico sobre la frente
    m.fill(6, 6, 29, 13, 12, 37, EAGLE);
    m.fill(7, 11, 27, 12, 13, 32, SKIN);
    m.set(8, 12, 30, EYE);
    m.set(10, 12, 30, EYE);
    m.set(9, 12, 28, LIP);
    m.fill(8, 11, 32, 11, 14, 34, BEAK);
    m.fill(9, 14, 31, 10, 15, 33, BEAK);
    m.set(8, 13, 35, EYE);
    m.set(11, 13, 35, EYE);
    m.fill(7, 7, 37, 12, 11, 38, WHITE);
    for i in 0..5 {
        m.fill(7 + i, 6, 37, 8 + i, 7, 41 + (i % 2) * 2, if i % 2 == 0 { WHITE } else { EAGLE });
    }
    chimalli(m, BLUE, WHITE);
    macuahuitl(m);
}

fn sacerdote(m: &mut Model) {
    let b = Body { skin: SKIN, legs: ROBE, loin: ROBE, torso: ROBE, arms: ROBE, feet: SANDAL };
    humano(m, &b);
    // xicolli negro largo
    m.fill(5, 7, 2, 13, 11, 26, ROBE);
    m.fill(5, 10, 2, 13, 11, 4, RED);
    m.fill(5, 10, 4, 13, 11, 5, WHITE);
    m.fill(8, 10, 6, 10, 11, 24, RED); // franja al frente
    pelo(m, true);
    m.fill(7, 11, 30, 12, 12, 32, PAINT); // antifaz de hollín
    m.fill(7, 6, 10, 12, 8, 34, HAIR); // cabello muy largo
    m.fill(7, 7, 34, 12, 12, 35, HAIR);
    m.set(8, 11, 31, WHITE);
    m.set(10, 11, 31, WHITE);
    orejeras(m, WHITE);
    m.set(9, 12, 30, SKIN);
    // bolsa de copal y sahumador
    m.fill(13, 9, 9, 15, 12, 13, BASKET);
    m.fill(2, 10, 10, 5, 13, 13, POT);
    m.fill(3, 12, 13, 4, 13, 16, WOOD);
}

fn mujer(m: &mut Model, k: i32) {
    let b = Body { skin: SKIN, legs: SKIN, loin: WHITE, torso: WHITE, arms: SKIN, feet: SANDAL };
    humano(m, &b);
    // cueitl (enagua) hasta el tobillo y huipil bordado
    let falda = if k % 2 == 0 { INDIGO } else { WHITE };
    m.fill(5, 7, 2, 13, 12, 17, falda);
    m.fill(5, 11, 2, 13, 12, 3, RED);
    m.fill(5, 7, 15, 13, 12, 26, WHITE);
    for x in 5..13 {
        m.set(x, 11, 22, if x % 2 == 0 { RED } else { BLUE });
        m.set(x, 11, 23, if x % 2 == 0 { TURQ } else { RED });
        m.set(x, 11, 16, RED);
    }
    m.fill(3, 8, 20, 5, 10, 26, WHITE); // mangas cortas
    m.fill(13, 8, 20, 15, 10, 26, WHITE);
    pelo(m, true);
    // peinado de "cuernitos" sobre la frente
    m.fill(7, 10, 34, 9, 12, 37, HAIR);
    m.fill(10, 10, 34, 12, 12, 37, HAIR);
    orejeras(m, if k % 2 == 0 { TURQ } else { JADE });
    if k % 4 == 1 {
        // olla en la cadera
        m.fill(14, 8, 12, 18, 12, 17, POT);
        m.fill(15, 9, 17, 17, 11, 18, POT);
    } else {
        // canasta con mazorcas en la cabeza
        m.fill(6, 7, 37, 13, 12, 40, BASKET);
        m.fill(7, 8, 40, 12, 11, 41, MAIZE);
    }
}

fn macehual(m: &mut Model, k: i32) {
    let b = Body { skin: SKIN, legs: SKIN, loin: WHITE, torso: SKIN, arms: SKIN, feet: SANDAL };
    humano(m, &b);
    maxtlatl(m, WHITE, if k % 2 == 0 { RED } else { BLUE });
    let capa = [CREAM, WHITE, ORANGE, CREAM][(k % 4) as usize];
    tilma(m, capa, if k % 2 == 0 { RED } else { TURQ });
    pelo(m, false);
    orejeras(m, if k % 3 == 1 { JADE } else { CREAM });
    if k % 7 == 4 {
        // cargador: bulto a la espalda y mecapal en la frente
        m.fill(4, 1, 12, 14, 6, 28, BASKET);
        m.fill(7, 11, 33, 12, 12, 34, BASKET);
    } else if k % 2 == 1 {
        // remo / coa
        m.fill(15, 9, 0, 16, 10, 30, WOOD);
    }
}

pub fn albedo(mat: u8, c: [i32; 3], axis: usize) -> [f32; 3] {
    let h = hash3(c[0], c[1], c[2] + 900);
    let v = 0.94 + 0.12 * h;
    let b = match mat {
        SKIN => [0.66, 0.44, 0.29],
        HAIR => [0.08, 0.07, 0.07],
        EYE => [0.05, 0.04, 0.04],
        LIP => [0.48, 0.25, 0.18],
        WHITE => [0.95, 0.93, 0.86],
        CREAM => [0.86, 0.78, 0.60],
        RED => [0.78, 0.16, 0.10],
        BLUE => [0.16, 0.40, 0.78],
        TURQ => [0.18, 0.70, 0.66],
        JADE => [0.20, 0.66, 0.42],
        GOLD => [1.0, 0.80, 0.28],
        QUETZAL => [0.10, 0.70, 0.42],
        QUETZAL_D => [0.05, 0.46, 0.34],
        JAG => {
            // rosetas
            let r = hash3(c[0] / 2, c[1] / 2, c[2] / 2 + 300);
            if r > 0.78 {
                [0.20, 0.13, 0.08]
            } else {
                [0.92, 0.66, 0.22]
            }
        }
        EAGLE => {
            if c[2] % 3 == 0 {
                [0.64, 0.48, 0.30]
            } else {
                [0.44, 0.29, 0.17]
            }
        }
        BEAK => [0.98, 0.74, 0.16],
        PAINT => [0.20, 0.18, 0.23],
        WOOD => [0.48, 0.32, 0.18],
        OBSID => [0.10, 0.10, 0.14],
        SANDAL => [0.56, 0.38, 0.22],
        SHELL => [0.99, 0.97, 0.90],
        INDIGO => [0.22, 0.28, 0.56],
        BASKET => {
            if (c[0] + c[2]) % 2 == 0 {
                [0.82, 0.64, 0.36]
            } else {
                [0.68, 0.50, 0.27]
            }
        }
        ROBE => [0.12, 0.11, 0.13],
        ORANGE => [0.92, 0.56, 0.20],
        POT => [0.70, 0.38, 0.22],
        MAIZE => [0.98, 0.84, 0.30],
        _ => [1.0, 0.0, 1.0],
    };
    let mut out = [b[0] * v, b[1] * v, b[2] * v];
    if axis == 2 && matches!(mat, GOLD | OBSID | JADE | SHELL | QUETZAL) {
        for o in out.iter_mut() {
            *o += 0.10;
        }
    }
    out
}

/// Un personaje horneado: color y profundidad local, anclados en sus pies.
pub struct Sprite {
    pub w: i32,
    pub h: i32,
    /// Píxel del sprite donde caen los pies (el ancla en el mundo).
    pub ax: i32,
    pub ay: i32,
    pub color: Vec<[u8; 3]>,
    /// Clave de profundidad relativa al ancla (`NEG_INFINITY` = vacío).
    pub key: Vec<f32>,
}

/// DDA dentro del modelo; devuelve `(t, celda, eje, material)` del primer vóxel.
pub fn dda_model(m: &Model, o: [f32; 3], d: [f32; 3], tmax: f32) -> Option<(f32, [i32; 3], usize, u8)> {
    let dims = [DX as f32, DY as f32, DZ as f32];
    let (mut t0, mut t1, mut ent) = (f32::NEG_INFINITY, f32::INFINITY, 0usize);
    for a in 0..3 {
        if d[a].abs() < 1e-9 {
            if o[a] < 0.0 || o[a] > dims[a] {
                return None;
            }
            continue;
        }
        let (mut ta, mut tb) = ((0.0 - o[a]) / d[a], (dims[a] - o[a]) / d[a]);
        if ta > tb {
            std::mem::swap(&mut ta, &mut tb);
        }
        if ta > t0 {
            t0 = ta;
            ent = a;
        }
        t1 = t1.min(tb);
    }
    if t0 > t1 || t1 < 0.0 || t0 > tmax {
        return None;
    }
    let ts = t0.max(0.0);
    let p = [o[0] + d[0] * (ts + 1e-4), o[1] + d[1] * (ts + 1e-4), o[2] + d[2] * (ts + 1e-4)];
    let mut cell = [0i32; 3];
    let mut step = [0i32; 3];
    let mut tm = [f32::INFINITY; 3];
    let mut td = [f32::INFINITY; 3];
    for a in 0..3 {
        cell[a] = (p[a].floor() as i32).clamp(0, dims[a] as i32 - 1);
        if d[a] > 0.0 {
            step[a] = 1;
            td[a] = 1.0 / d[a];
            tm[a] = ts + (cell[a] as f32 + 1.0 - p[a]) / d[a];
        } else if d[a] < 0.0 {
            step[a] = -1;
            td[a] = -1.0 / d[a];
            tm[a] = ts + (p[a] - cell[a] as f32) / -d[a];
        }
    }
    let (mut t, mut axis) = (ts, ent);
    loop {
        if t > tmax {
            return None;
        }
        let v = m.get(cell[0], cell[1], cell[2]);
        if v != 0 {
            return Some((t, cell, axis, v));
        }
        let a = if tm[0] <= tm[1] && tm[0] <= tm[2] { 0 } else if tm[1] <= tm[2] { 1 } else { 2 };
        t = tm[a];
        axis = a;
        cell[a] += step[a];
        tm[a] += td[a];
        if cell[a] < 0 || cell[a] >= dims[a] as i32 {
            return None;
        }
    }
}

/// Hornea un modelo a sprite con `f` vóxeles finos por vóxel del mundo. `rot` cambia hacia dónde mira (+y o +x).
pub fn bake_sprite(m: &Model, f: f32, rot: bool) -> Sprite {
    let (hx, hy, hz) = (DX as f32 / f / 2.0, DY as f32 / f / 2.0, DZ as f32 / f);
    // caja del modelo en el mundo local (pies en el origen) y su rectángulo en pantalla
    let (mut l, mut t, mut r, mut b) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for &x in &[-hx, hx] {
        for &y in &[-hy, hy] {
            for &z in &[0.0, hz] {
                let (sx, sy) = super::project(x, y, z);
                l = l.min(sx);
                r = r.max(sx);
                t = t.min(sy);
                b = b.max(sy);
            }
        }
    }
    let (x0, y0) = (l.floor() as i32, t.floor() as i32);
    let (w, h) = (r.ceil() as i32 - x0, b.ceil() as i32 - y0);
    let n = (w * h) as usize;
    let mut color = vec![[0u8; 3]; n];
    let mut key = vec![f32::NEG_INFINITY; n];
    let sun = super::bake::SUN;
    for py in 0..h {
        for px in 0..w {
            let o = super::ray_origin((x0 + px) as f32 + 0.5, (y0 + py) as f32 + 0.5, hz + 1.0);
            // al espacio del modelo
            let mut q = [(o[0] + hx) * f, (o[1] + hy) * f, o[2] * f];
            let mut e = [-f, -f, -f];
            if rot {
                q.swap(0, 1);
                e.swap(0, 1);
            }
            let Some((tt, cell, axis, mat)) = dda_model(m, q, e, 1e6) else { continue };
            let alb = albedo(mat, cell, axis);
            // oclusión ambiental dentro del modelo
            let mut nq = cell;
            nq[axis] += 1;
            let (a1, a2) = match axis {
                0 => (1, 2),
                1 => (0, 2),
                _ => (0, 1),
            };
            let mut occ = 0.0f32;
            for (da, db, wg) in [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, 0.5), (-1, -1, 0.5), (1, -1, 0.5), (-1, 1, 0.5)] {
                let mut rr = nq;
                rr[a1] += da;
                rr[a2] += db;
                if m.get(rr[0], rr[1], rr[2]) != 0 {
                    occ += wg;
                }
            }
            let ao = (1.0 - 0.09 * occ).max(0.4);
            let waxis = if rot && axis < 2 { 1 - axis } else { axis };
            let ndl = sun[waxis].max(0.0);
            let sky = if waxis == 2 { 1.0 } else { 0.85 };
            let amb = [0.55 * sky, 0.60 * sky, 0.72 * sky];
            let sl = [1.05, 0.97, 0.84];
            let mut c = [0.0f32; 3];
            for i in 0..3 {
                c[i] = (alb[i] * (amb[i] * ao + sl[i] * 0.80 * ndl)).clamp(0.0, 1.0);
            }
            let k = (py * w + px) as usize;
            color[k] = [(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8];
            // tt está en unidades del modelo: el punto local es o + VIEW·(tt/f)
            key[k] = o[0] + o[1] + o[2] - 3.0 * tt;
        }
    }
    Sprite { w, h, ax: -x0, ay: -y0, color, key }
}
