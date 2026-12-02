//! Personajes en vóxeles finos, horneados a sprites (tickets 060 y 065). Los modelos salen del piloto aprobado
//! (`tools/piloto-iso/src/chars.rs`) y se animan por **poses**: piernas y brazos se giran sobre la cadera y el hombro,
//! y el modelo entero se gira en 8 direcciones antes de hornearse.
#![allow(clippy::too_many_arguments)]
use super::hash3;

/// Tipo del héroe (Ehécatl-Quetzalcóatl).
pub const HERO: i32 = 999;
/// Tipo de Xólotl, el gemelo, compañero desde el prólogo.
pub const XOLOTL: i32 = 998;
/// Vóxeles finos por vóxel del mundo: el héroe se dibuja algo más grande que la gente (065: todos más grandes que en
/// el piloto, que se veían pequeños).
pub const HERO_SCALE: f32 = 2.5;
pub const PEOPLE_SCALE: f32 = 2.85;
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
pub const XOLO: u8 = 28;
pub const ROPE: u8 = 29;
pub const BONE: u8 = 30;
pub const STARRY: u8 = 31;
pub const DUST: u8 = 32;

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
    // fleco sobre la frente (la cara queda libre: el piloto la borraba con todo y ojos, hallazgo del 065)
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
        // el Mictlán (072)
        200..=202 => esqueleto(&mut m, k - 200),
        203 => volador(&mut m, false),
        204 => volador(&mut m, true),
        205..=207 => bestia(&mut m, k - 205),
        208 => rueda(&mut m),
        209 => remolino(&mut m),
        210 => mictlantecuhtli(&mut m),
        211 => tezcatlipoca(&mut m),
        212 => itzpapalotl(&mut m),
        213..=215 => objeto(&mut m, k - 213),
        1001..=1009 => {
            heroe(&mut m);
            atuendo(&mut m, (k - 1000) as u8);
        }
        998 => xolotl(&mut m),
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
    // gorro más bajo y angosto que en el piloto (pesaba mucho), con banda roja y una pluma de quetzal
    for z in 35..44 {
        let r = if z < 38 { 2 } else if z < 41 { 1 } else { 0 };
        m.fill(9 - r, 8 - r, z, 10 + r, 9 + r, z + 1, JAG);
    }
    m.fill(7, 7, 34, 12, 12, 35, RED); // banda
    m.fill(9, 8, 44, 10, 9, 47, QUETZAL);
    // máscara bucal roja (pico) cubriendo boca y nariz
    m.fill(8, 12, 27, 11, 14, 30, RED);
    m.fill(9, 14, 27, 10, 15, 29, RED);
    m.fill(8, 11, 27, 11, 12, 30, RED);
    // ojos blancos y grandes sobre la cara negra (se leían poco de lejos), con cejas doradas
    m.fill(7, 11, 31, 9, 12, 32, WHITE);
    m.fill(10, 11, 31, 12, 12, 32, WHITE);
    m.fill(7, 11, 32, 12, 12, 33, GOLD);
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

// ---------------------------------------------------------------- el Mictlán (ticket 072)

/// Esqueleto: 0 lancero, 1 con chimalli, 2 arquero.
fn esqueleto(m: &mut Model, v: i32) {
    let b = Body { skin: BONE, legs: BONE, loin: HAIR, torso: BONE, arms: BONE, feet: BONE };
    humano(m, &b);
    // costillas y cuencas vacías
    for z in (17..25).step_by(2) {
        m.fill(6, 10, z, 12, 11, z + 1, HAIR);
    }
    m.fill(7, 11, 30, 9, 12, 32, EYE);
    m.fill(10, 11, 30, 12, 12, 32, EYE);
    m.fill(8, 11, 27, 11, 12, 28, EYE);
    match v {
        0 => {
            m.fill(15, 9, 2, 16, 10, 40, WOOD);
            m.fill(15, 9, 40, 16, 11, 44, OBSID);
        }
        1 => {
            chimalli(m, RED, BONE);
            macuahuitl(m);
        }
        _ => {
            for z in 14..34 {
                let y = 12 + ((z as f32 - 24.0).abs() * -0.3 + 3.0) as i32;
                m.set(15, y, z, WOOD);
            }
            m.fill(15, 12, 14, 16, 13, 34, CREAM);
        }
    }
}

/// Volador: murciélago (alas oscuras) o tzitzimitl (falda de estrellas).
fn volador(m: &mut Model, tzitzimitl: bool) {
    if tzitzimitl {
        let b = Body { skin: BONE, legs: BONE, loin: STARRY, torso: BONE, arms: BONE, feet: BONE };
        humano(m, &b);
        m.fill(4, 6, 2, 14, 12, 16, STARRY);
        m.fill(7, 11, 30, 9, 12, 32, EYE);
        m.fill(10, 11, 30, 12, 12, 32, EYE);
        m.fill(6, 6, 34, 13, 12, 38, RED);
    } else {
        // cuerpo pequeño y alas abiertas a la altura del pecho
        m.fill(7, 7, 20, 11, 11, 28, HAIR);
        m.fill(7, 10, 28, 11, 12, 31, HAIR);
        m.set(7, 12, 30, RED);
        m.set(10, 12, 30, RED);
        for x in 0..DX {
            let d = (x - 9).abs();
            let alto = 26 - d / 2;
            m.fill(x, 8, alto - 6, x + 1, 10, alto, if d > 6 { ROBE } else { HAIR });
        }
    }
}

/// Bestia de cuatro patas: 0 perro del Apanohuaya, 1 jaguar, 2 ahuízotl.
fn bestia(m: &mut Model, v: i32) {
    let (piel, mancha) = match v {
        0 => (XOLO, XOLO),
        1 => (JAG, JAG),
        _ => (INDIGO, HAIR),
    };
    m.fill(6, 3, 8, 12, 15, 16, piel); // cuerpo a lo largo de y (mira a +y)
    for (x, y) in [(6, 4), (10, 4), (6, 12), (10, 12)] {
        m.fill(x, y, 0, x + 2, y + 2, 9, piel);
    }
    m.fill(7, 13, 12, 11, 18, 19, piel); // cabeza
    m.fill(8, 17, 12, 10, 18, 14, mancha);
    m.set(7, 17, 17, EYE);
    m.set(10, 17, 17, EYE);
    m.fill(7, 13, 19, 8, 15, 22, piel); // orejas
    m.fill(10, 13, 19, 11, 15, 22, piel);
    m.fill(8, 0, 12, 10, 3, 14, piel); // cola
    if v == 2 {
        // la mano en la punta de la cola del ahuízotl
        m.fill(7, 0, 14, 11, 1, 18, HAIR);
    }
}

fn rueda(m: &mut Model) {
    // Itztli: rueda de obsidiana con navajas, de canto
    for z in 0..24 {
        for y in 0..DY {
            let (dy, dz) = (y as f32 + 0.5 - 9.0, z as f32 + 0.5 - 12.0);
            let r = (dy * dy + dz * dz).sqrt();
            if r < 11.0 {
                let c = if r > 9.0 { WHITE } else if r < 3.0 { RED } else { OBSID };
                m.fill(8, y, z, 11, y + 1, z + 1, c);
            }
        }
    }
}

fn remolino(m: &mut Model) {
    // Remolino de viento: columna de polvo en espiral, más ancha arriba
    for z in 0..44 {
        let r = 2.0 + z as f32 * 0.14;
        let a = z as f32 * 0.5;
        for k in 0..6 {
            let t = a + k as f32 * 1.05;
            let (x, y) = (9.0 + t.cos() * r, 9.0 + t.sin() * r);
            m.set(x as i32, y as i32, z, if k % 2 == 0 { DUST } else { CREAM });
        }
    }
}

fn mictlantecuhtli(m: &mut Model) {
    esqueleto(m, 0);
    m.clear(14, 0, 0, DX, DY, DZ);
    // tocado de plumas de búho y abanicos de papel
    m.fill(5, 6, 34, 14, 11, 37, CREAM);
    for x in (5..14).step_by(2) {
        m.fill(x, 6, 37, x + 1, 8, 44 + (x % 3), HAIR);
    }
    m.fill(3, 8, 24, 5, 12, 30, WHITE);
    m.fill(13, 8, 24, 15, 12, 30, WHITE);
    m.fill(7, 11, 20, 12, 12, 23, RED); // el hígado colgando, como en los códices, sin gore: una mancha roja
}

fn tezcatlipoca(m: &mut Model) {
    let b = Body { skin: PAINT, legs: PAINT, loin: RED, torso: PAINT, arms: PAINT, feet: OBSID };
    humano(m, &b);
    pelo(m, true);
    // franjas amarillas en el rostro y el espejo humeante en lugar de un pie
    m.fill(7, 11, 29, 12, 12, 30, GOLD);
    m.fill(7, 11, 31, 12, 12, 32, GOLD);
    m.fill(8, 11, 30, 9, 12, 31, WHITE);
    m.fill(10, 11, 30, 11, 12, 31, WHITE);
    m.fill(9, 8, 0, 13, 12, 3, OBSID);
    m.fill(10, 9, 3, 12, 11, 7, DUST);
    m.fill(15, 9, 0, 16, 10, 36, WOOD);
}

fn itzpapalotl(m: &mut Model) {
    let b = Body { skin: SKIN, legs: JAG, loin: WHITE, torso: WHITE, arms: SKIN, feet: JAG };
    humano(m, &b);
    pelo(m, true);
    // alas de mariposa con navajas de obsidiana
    for (x0, x1) in [(0, 5), (13, DX)] {
        m.fill(x0, 5, 16, x1, 6, 40, ORANGE);
        m.fill(x0, 5, 16, x1, 6, 18, OBSID);
        m.fill(x0, 5, 38, x1, 6, 40, OBSID);
        m.fill(x0, 5, 26, x1, 6, 28, HAIR);
    }
}

/// Objetos del suelo: 0 cofre, 1 llave de jade, 2 ofrenda.
fn objeto(m: &mut Model, v: i32) {
    match v {
        0 => {
            m.fill(5, 6, 0, 13, 12, 8, WOOD);
            m.fill(5, 6, 3, 13, 12, 4, GOLD);
            m.fill(8, 11, 4, 10, 12, 6, GOLD);
        }
        1 => {
            m.fill(8, 8, 0, 10, 10, 10, JADE);
            m.fill(7, 8, 10, 11, 10, 14, JADE);
        }
        _ => {
            m.fill(6, 6, 0, 12, 12, 4, POT);
            m.fill(7, 7, 4, 11, 11, 6, ORANGE);
            m.fill(8, 8, 6, 10, 10, 8, WHITE);
        }
    }
}

/// Modelo, escala y cuánto flota cada enemigo del Mictlán (072).
pub fn modelo_de(kind: crate::rpg::foe::FoeKind) -> (i32, f32, f32) {
    use crate::rpg::foe::FoeKind as F;
    let g = PEOPLE_SCALE * 0.7; // los guardianes y los dioses, más grandes
    match kind {
        F::Muneco => (1, PEOPLE_SCALE, 0.0),
        F::Esqueleto => (200, PEOPLE_SCALE, 0.0),
        F::Escudo => (201, PEOPLE_SCALE, 0.0),
        F::Arquero => (202, PEOPLE_SCALE, 0.0),
        F::Murcielago => (203, PEOPLE_SCALE, 6.0),
        F::Tzitzimitl => (204, PEOPLE_SCALE, 8.0),
        F::Perro => (205, PEOPLE_SCALE, 0.0),
        F::Jaguar => (206, PEOPLE_SCALE, 0.0),
        F::Ahuizotl => (207, PEOPLE_SCALE, 0.0),
        F::Itztli => (208, PEOPLE_SCALE, 0.0),
        F::Remolino => (209, PEOPLE_SCALE, 0.0),
        F::GuardianPerro => (205, g, 0.0),
        F::GuardianCerro => (201, g, 0.0),
        F::GuardianViento => (209, g, 0.0),
        F::GuardianBandera => (202, g, 0.0),
        F::GuardianJaguar => (206, g, 0.0),
        F::GuardianAhuizotl => (207, g, 0.0),
        F::Tezcatlipoca => (211, g, 0.0),
        F::Itzpapalotl => (212, g, 6.0),
        F::Mictlantecuhtli => (210, g, 0.0),
    }
}

/// El tipo de modelo del héroe con el atuendo de un rango (071).
pub fn heroe_con_rango(atuendo: u8) -> i32 {
    if atuendo == 0 {
        HERO
    } else {
        1000 + atuendo as i32
    }
}

/// Lo que cada rango suma al héroe (071): manta, traje rojo y negro, estandarte de mariposa, yelmo de águila, pintura
/// de cuachic. Se acumula.
fn atuendo(m: &mut Model, a: u8) {
    if a >= 1 {
        // manta blanca con borde rojo sobre los hombros (tlamanih)
        m.fill(5, 7, 24, 13, 8, 26, WHITE);
        m.fill(5, 7, 23, 13, 8, 24, RED);
    }
    if a >= 2 {
        // rayas rojas y negras en las piernas (cuextécatl)
        for z in (2..12).step_by(2) {
            m.fill(6, 8, z, 8, 10, z + 1, RED);
            m.fill(10, 8, z, 12, 10, z + 1, RED);
        }
    }
    if a >= 3 {
        // estandarte de mariposa a la espalda (papálotl)
        m.fill(9, 4, 20, 10, 5, 52, WOOD);
        m.fill(5, 4, 46, 9, 5, 53, ORANGE);
        m.fill(10, 4, 46, 14, 5, 53, ORANGE);
        m.fill(6, 4, 48, 8, 5, 51, HAIR);
        m.fill(11, 4, 48, 13, 5, 51, HAIR);
    }
    if a >= 4 {
        // plumas de águila en el tocado
        m.fill(6, 6, 37, 7, 9, 41, EAGLE);
        m.fill(12, 6, 37, 13, 9, 41, EAGLE);
    }
    if a >= 5 {
        // cuachic: el rostro mitad azul, mitad rojo
        m.fill(7, 11, 28, 9, 12, 31, BLUE);
        m.fill(10, 11, 28, 12, 12, 31, RED);
    }
}

fn xolotl(m: &mut Model) {
    // Xólotl, el gemelo perro: cabeza de xoloitzcuintle con orejas erguidas, cuerpo gris oscuro, máxtlatl blanco y el
    // joyel de viento que comparte con Quetzalcóatl
    let b = Body { skin: XOLO, legs: XOLO, loin: WHITE, torso: XOLO, arms: XOLO, feet: SANDAL };
    humano(m, &b);
    maxtlatl(m, WHITE, RED);
    m.fill(8, 11, 19, 11, 12, 23, SHELL);
    // cabeza de perro: hocico, nariz, ojos rojos, orejas
    m.fill(7, 7, 27, 12, 12, 34, XOLO);
    m.fill(8, 12, 27, 11, 15, 31, XOLO);
    m.fill(9, 15, 29, 10, 16, 31, HAIR);
    m.fill(8, 14, 27, 11, 15, 28, WHITE); // colmillos
    m.set(8, 11, 32, WHITE);
    m.set(10, 11, 32, WHITE);
    m.fill(7, 8, 34, 9, 10, 40, XOLO);
    m.fill(10, 8, 34, 12, 10, 40, XOLO);
    m.fill(7, 9, 35, 9, 10, 39, RED); // interior de las orejas
    m.fill(10, 9, 35, 12, 10, 39, RED);
    // capa corta roja y negra
    for x in 4..15 {
        m.fill(x, 6, 14, x + 1, 7, 26, if x % 2 == 0 { RED } else { HAIR });
    }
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
    // yelmo de águila con el pico sobre la frente: la cabeza blanca la distingue del jaguar amarillo
    m.fill(6, 6, 29, 13, 12, 37, WHITE);
    m.fill(6, 6, 33, 13, 8, 37, EAGLE);
    m.fill(7, 11, 27, 12, 13, 32, SKIN);
    m.set(8, 12, 30, EYE);
    m.set(10, 12, 30, EYE);
    m.set(9, 12, 28, LIP);
    m.fill(7, 11, 32, 12, 15, 35, BEAK);
    m.fill(8, 15, 31, 11, 16, 34, BEAK);
    m.fill(9, 16, 30, 10, 17, 33, BEAK);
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
            if r > 0.72 {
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
        XOLO => [0.24, 0.23, 0.26],
        BONE => [0.90, 0.86, 0.74],
        STARRY => {
            if h > 0.85 {
                [0.95, 0.95, 0.85]
            } else {
                [0.12, 0.10, 0.18]
            }
        }
        DUST => [0.80, 0.72, 0.56],
        ROPE => [0.86, 0.76, 0.46],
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
    if rot {
        return bake_sprite(&girar(m, 2), f, false);
    }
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

// ---------------------------------------------------------------- animación (ticket 065)

/// Las animaciones de un personaje.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Anim {
    Quieto,
    Caminar,
    Atacar,
    Capturar,
    /// Rendido de rodillas (los humanos al perder la vida, D6).
    Rendido,
}

pub const ANIMS: [(Anim, usize); 5] = [(Anim::Quieto, 1), (Anim::Caminar, 4), (Anim::Atacar, 3), (Anim::Capturar, 2), (Anim::Rendido, 1)];

/// Gira en el plano y-z, alrededor de `(py, pz)`, los vóxeles de la región `x0..x1`, `z0..z1`, por `ang` radianes
/// (positivo: hacia el frente, +y, arriba).
fn girar_region(m: &mut Model, x0: i32, x1: i32, z0: i32, z1: i32, py: f32, pz: f32, ang: f32) {
    if ang == 0.0 {
        return;
    }
    let mut src = vec![];
    for z in z0..z1 {
        for y in 0..DY {
            for x in x0..x1 {
                let v = m.get(x, y, z);
                if v != 0 {
                    src.push((x, y, z, v));
                    m.set(x, y, z, 0);
                }
            }
        }
    }
    let (c, s) = (ang.cos(), ang.sin());
    // muestreo inverso sobre la caja que puede ocupar el miembro girado
    let lookup: std::collections::HashMap<(i32, i32, i32), u8> = src.iter().map(|&(x, y, z, v)| ((x, y, z), v)).collect();
    for z in 0..DZ {
        for y in 0..DY {
            let (dy, dz) = (y as f32 + 0.5 - py, z as f32 + 0.5 - pz);
            // rotación inversa: punto original
            let oy = py + dy * c + dz * s;
            let oz = pz - dy * s + dz * c;
            let (iy, iz) = (oy.floor() as i32, oz.floor() as i32);
            if iz < z0 || iz >= z1 {
                continue;
            }
            for x in x0..x1 {
                if let Some(&v) = lookup.get(&(x, iy, iz)) {
                    if m.get(x, y, z) == 0 {
                        m.set(x, y, z, v);
                    }
                }
            }
        }
    }
}

/// Baja todo lo que está entre `z0` y arriba `dz` vóxeles (para ponerse de rodillas).
fn bajar(m: &mut Model, z0: i32, dz: i32) {
    for z in z0..DZ {
        for y in 0..DY {
            for x in 0..DX {
                let v = m.get(x, y, z);
                m.set(x, y, z - dz, v);
                m.set(x, y, z, 0);
            }
        }
    }
}

/// El modelo en una pose. Las regiones son las del cuerpo neutro de `humano`: piernas en x 6..8 y 10..12 (z < 13),
/// brazo izquierdo y lo que sostiene en x < 6, brazo derecho y lo que sostiene en x ≥ 13.
pub fn posar(neutro: &Model, anim: Anim, cuadro: usize) -> Model {
    let mut m = Model { m: neutro.m.clone() };
    let (cadera, hombro) = (13.0, 25.0);
    match anim {
        Anim::Quieto => {}
        Anim::Caminar => {
            // dos pasos: piernas y brazos contrarios
            let fase = [0.45f32, 0.0, -0.45, 0.0][cuadro % 4];
            girar_region(&mut m, 5, 9, 0, 13, 9.0, cadera, fase);
            girar_region(&mut m, 9, 13, 0, 13, 9.0, cadera, -fase);
            girar_region(&mut m, 0, 6, 12, 26, 9.0, hombro, -fase * 0.8);
            girar_region(&mut m, 13, DX, 12, 26, 9.0, hombro, fase * 0.8);
        }
        Anim::Atacar => {
            // el brazo del arma (izquierdo) se alza atrás, golpea al frente y vuelve
            let a = [-0.65f32, 0.85, 0.3][cuadro % 3]; // ángulos moderados: el arma larga no se sale de la caja
            girar_region(&mut m, 0, 6, 0, DZ, 9.0, hombro, a);
            girar_region(&mut m, 5, 9, 0, 13, 9.0, cadera, 0.3);
            girar_region(&mut m, 9, 13, 0, 13, 9.0, cadera, -0.3);
        }
        Anim::Capturar => {
            // los dos brazos al frente con la cuerda
            let a = [0.9f32, 1.2][cuadro % 2];
            girar_region(&mut m, 0, 6, 10, 26, 9.0, hombro, a);
            girar_region(&mut m, 13, DX, 10, 26, 9.0, hombro, a);
            let zc = (hombro - 10.0 * a.cos()) as i32;
            let yc = (9.0 + 10.0 * a.sin()) as i32;
            m.fill(4, yc.min(DY - 1), zc, 14, (yc + 1).min(DY), zc + 1, ROPE);
        }
        Anim::Rendido => {
            // de rodillas: las piernas se doblan hacia atrás y el cuerpo baja
            girar_region(&mut m, 5, 13, 0, 13, 9.0, 6.0, -1.4);
            bajar(&mut m, 13, 6);
            girar_region(&mut m, 0, 6, 0, DZ, 9.0, hombro - 6.0, 0.25);
            girar_region(&mut m, 13, DX, 0, DZ, 9.0, hombro - 6.0, 0.25);
        }
    }
    m
}

/// Gira el modelo `k`·45° alrededor de su eje vertical: con `k = 0` mira a +y; `k = 2`, a +x.
pub fn girar(m: &Model, k: i32) -> Model {
    let k = k.rem_euclid(8);
    if k == 0 {
        return Model { m: m.m.clone() };
    }
    let a = k as f32 * std::f32::consts::FRAC_PI_4;
    let (c, s) = (a.cos(), a.sin());
    let (cx, cy) = (DX as f32 / 2.0, DY as f32 / 2.0);
    let mut out = Model::new();
    for z in 0..DZ {
        for y in 0..DY {
            for x in 0..DX {
                let (tx, ty) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                // inversa de R = [[c, s], [-s, c]]: (x c − y s, x s + y c)
                let (sx, sy) = (tx * c - ty * s + cx, tx * s + ty * c + cy);
                let v = m.get(sx.floor() as i32, sy.floor() as i32, z);
                if v != 0 {
                    out.set(x, y, z, v);
                }
            }
        }
    }
    out
}

/// La dirección (0..8) más cercana a un rumbo en el mundo: 0 = +y, 2 = +x, 4 = −y, 6 = −x.
pub fn direccion(dx: f32, dy: f32) -> i32 {
    let a = dx.atan2(dy);
    ((a / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8)
}

// ---------------------------------------------------------------- iconos de objetos (ticket 082)

/// El modelo de vóxeles de un objeto para su icono: acostado en el suelo, a lo largo de la caja.
pub fn icono(id: &str) -> Model {
    let mut m = Model::new();
    // un palo de `x0` a `x1` sobre la diagonal del suelo
    let palo = |m: &mut Model, x0: i32, x1: i32, c: u8| {
        for x in x0..x1 {
            let y = x;
            m.fill(x, y, 0, x + 1, y + 2, 2, c);
        }
    };
    let disco = |m: &mut Model, r: f32, z0: i32, z1: i32, f: &dyn Fn(f32, i32, i32) -> u8| {
        for y in 0..DY {
            for x in 0..DX {
                let d = ((x as f32 + 0.5 - 9.0).powi(2) + (y as f32 + 0.5 - 9.0).powi(2)).sqrt();
                if d <= r {
                    let c = f(d / r, x, y);
                    if c != 0 {
                        m.fill(x, y, z0, x + 1, y + 1, z1, c);
                    }
                }
            }
        }
    };
    match id {
        "macuahuitl" => {
            palo(&mut m, 1, 17, WOOD);
            for x in (6..17).step_by(2) {
                m.fill(x + 1, x - 1, 0, x + 2, x, 2, OBSID);
                m.fill(x - 1, x + 2, 0, x, x + 3, 2, OBSID);
            }
        }
        "baston-ehecatl" => {
            palo(&mut m, 2, 16, WOOD);
            m.fill(14, 14, 0, 18, 18, 3, TURQ);
            m.fill(15, 15, 3, 17, 17, 5, WHITE);
        }
        "xiuhcoatl" => {
            for x in 1..17 {
                let y = x + ((x as f32 * 0.9).sin() * 2.0) as i32;
                m.fill(x, y, 0, x + 1, y + 2, 2, if x % 3 == 0 { RED } else { ORANGE });
            }
            m.fill(15, 15, 0, 18, 18, 3, RED);
            m.set(16, 17, 3, EYE);
        }
        "lanza-jade" => {
            palo(&mut m, 0, 14, WOOD);
            m.fill(14, 13, 0, 18, 18, 2, JADE);
        }
        "tepoztopilli" => {
            palo(&mut m, 0, 11, WOOD);
            m.fill(11, 9, 0, 18, 18, 2, WOOD);
            for k in 0..7 {
                m.set(11 + k, 8 + k, 1, OBSID);
                m.set(10 + k, 10 + k + 1, 1, OBSID);
            }
        }
        "atlatl" => {
            palo(&mut m, 4, 14, WOOD);
            m.fill(4, 4, 0, 6, 6, 3, BASKET);
            palo(&mut m, 2, 17, CREAM);
            m.fill(16, 16, 0, 18, 18, 2, OBSID);
        }
        "honda" => {
            for k in 0..12 {
                m.fill(3 + k, 9 - (k - 6).abs() / 2, 0, 4 + k, 10 - (k - 6).abs() / 2, 1, ROPE);
            }
            m.fill(7, 9, 0, 11, 13, 2, SANDAL);
            m.fill(8, 10, 2, 10, 12, 3, CREAM);
        }
        "arco" => {
            for k in 0..15 {
                let a = (k as f32 / 14.0 - 0.5) * 2.4;
                let (x, y) = (9.0 + a.sin() * 8.0, 9.0 - a.cos() * 5.0 + 3.0);
                m.fill(x as i32, y as i32, 0, x as i32 + 1, y as i32 + 1, 2, WOOD);
            }
            for x in 1..17 {
                m.set(x, 12, 0, WHITE);
            }
            m.fill(7, 5, 0, 9, 6, 2, RED);
        }
        // tocados
        "penacho-quetzal" => {
            m.fill(5, 5, 0, 13, 13, 4, GOLD);
            for (i, x) in (4..15).step_by(2).enumerate() {
                m.fill(x, 4, 4, x + 1, 6, 10 + (i as i32 % 3) * 2, if i % 2 == 0 { QUETZAL } else { QUETZAL_D });
            }
        }
        "tocado-ehecatl" => {
            for z in 0..12 {
                let r = 7.0 - z as f32 * 0.55;
                disco(&mut m, r, z, z + 1, &|_, _, _| CREAM);
            }
            m.fill(9, 14, 2, 12, 18, 4, RED);
        }
        "yelmo-xiuhcoatl" => {
            disco(&mut m, 7.0, 0, 6, &|d, _, _| if d > 0.8 { RED } else { ORANGE });
            m.fill(8, 2, 6, 10, 16, 10, RED);
            m.set(9, 15, 6, EYE);
        }
        "mascara-jade" => {
            disco(&mut m, 7.5, 0, 2, &|_, _, _| JADE);
            m.fill(5, 6, 2, 8, 8, 3, OBSID);
            m.fill(10, 6, 2, 13, 8, 3, OBSID);
            m.fill(7, 11, 2, 11, 12, 3, SHELL);
        }
        // capas: una manta doblada con su orilla
        "capa-plumas" | "capa-viento" | "capa-ignea" | "manto-jade" => {
            let (fondo, orilla) = match id {
                "capa-plumas" => (QUETZAL, GOLD),
                "capa-viento" => (WHITE, TURQ),
                "capa-ignea" => (ORANGE, RED),
                _ => (JADE, WHITE),
            };
            m.fill(2, 2, 0, 16, 16, 2, fondo);
            m.fill(2, 2, 2, 16, 9, 3, fondo);
            for k in (2..16).step_by(2) {
                m.set(k, 15, 2, orilla);
                m.set(15, k, 2, orilla);
                m.set(k, 2, 3, orilla);
            }
        }
        // pectorales
        "ehecacozcatl" => disco(&mut m, 7.0, 0, 2, &|d, x, y| if d < 0.25 { 0 } else if ((x + y) / 2) % 3 == 0 { SHELL } else { WHITE }),
        "collar-jade" => {
            for k in 0..13 {
                let a = std::f32::consts::PI * k as f32 / 12.0;
                let (x, y) = (9.0 + a.cos() * 7.0, 6.0 + a.sin() * 8.0);
                m.fill(x as i32, y as i32, 0, x as i32 + 2, y as i32 + 2, 2, JADE);
            }
            m.fill(7, 13, 0, 11, 17, 3, GOLD);
        }
        "pectoral-obsidiana" => disco(&mut m, 7.5, 0, 2, &|d, _, _| if d > 0.82 { GOLD } else { OBSID }),
        // sandalias
        "cactli" | "cactli-jade" => {
            let correa = if id == "cactli" { BASKET } else { JADE };
            for x0 in [3, 10] {
                m.fill(x0, 2, 0, x0 + 5, 16, 1, SANDAL);
                for y in [5, 10] {
                    m.fill(x0, y, 1, x0 + 5, y + 1, 2, correa);
                }
            }
        }
        // chimallis: rodela con flecos
        "chimalli-plumas" | "chimalli-jade" | "chimalli-obsidiana" => {
            let (centro, aro) = match id {
                "chimalli-plumas" => (WHITE, QUETZAL),
                "chimalli-jade" => (JADE, GOLD),
                _ => (OBSID, GOLD),
            };
            disco(&mut m, 8.0, 0, 2, &|d, x, _| if d > 0.85 { aro } else if d < 0.3 { RED } else if x % 4 < 2 { centro } else { aro });
            for x in (4..15).step_by(3) {
                m.fill(x, 16, 0, x + 1, 18, 1, QUETZAL);
            }
        }
        // comida y consumibles
        "tamal" => {
            m.fill(4, 6, 0, 14, 12, 3, MAIZE);
            m.fill(3, 7, 0, 15, 11, 2, CREAM);
            m.fill(8, 5, 0, 10, 13, 4, BASKET);
        }
        "atole" | "cacao" | "copal" => {
            disco(&mut m, 6.0, 0, 6, &|d, _, _| if d > 0.7 { POT } else { 0 });
            disco(&mut m, 4.5, 0, 1, &|_, _, _| POT);
            let dentro = match id {
                "atole" => CREAM,
                "cacao" => SANDAL,
                _ => POT,
            };
            disco(&mut m, 4.5, 1, 5, &|_, _, _| dentro);
            if id == "cacao" {
                disco(&mut m, 3.0, 5, 6, &|_, _, _| CREAM);
            }
            if id == "copal" {
                m.fill(8, 8, 5, 10, 10, 11, WHITE);
                m.fill(9, 8, 11, 11, 10, 14, CREAM);
            }
        }
        // materiales
        "obsidiana" => {
            m.fill(5, 6, 0, 12, 12, 3, OBSID);
            m.fill(7, 7, 3, 10, 10, 6, OBSID);
        }
        "pluma" => {
            palo(&mut m, 2, 16, WHITE);
            for x in 5..16 {
                m.fill(x, x - 2, 0, x + 1, x, 1, QUETZAL);
            }
        }
        "jade" => disco(&mut m, 5.0, 0, 5, &|d, _, _| if d > 0.7 { JADE } else { TURQ }),
        _ => disco(&mut m, 5.0, 0, 3, &|_, _, _| DUST),
    }
    m
}

/// El icono de un objeto: su modelo visto en isométrico, girado para que se lea de lado.
pub fn sprite_icono(id: &str) -> Sprite {
    bake_sprite(&girar(&icono(id), 1), 1.0, false)
}

/// Todos los sprites de un personaje: 8 direcciones por cada cuadro de cada animación.
pub struct Personaje {
    sprites: Vec<Sprite>,
}

impl Personaje {
    pub fn new(kind: i32, escala: f32) -> Personaje {
        let neutro = build(kind);
        let mut sprites = vec![];
        for &(anim, n) in &ANIMS {
            for cuadro in 0..n {
                let pose = posar(&neutro, anim, cuadro);
                for d in 0..8 {
                    sprites.push(bake_sprite(&girar(&pose, d), escala, false));
                }
            }
        }
        Personaje { sprites }
    }

    /// El sprite de una animación a los `t` segundos, mirando en la dirección `d`.
    pub fn sprite(&self, anim: Anim, t: f32, d: i32) -> &Sprite {
        let mut base = 0;
        for &(a, n) in &ANIMS {
            if a == anim {
                let fps = if anim == Anim::Caminar { 8.0 } else { 6.0 };
                let cuadro = ((t * fps) as usize) % n;
                return &self.sprites[(base + cuadro) * 8 + d.rem_euclid(8) as usize];
            }
            base += n;
        }
        &self.sprites[0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIPOS: [i32; 9] = [HERO, XOLOTL, 0, 100, 101, 5, 3, 6, 1];

    #[test]
    fn every_item_has_its_own_icon() {
        let ids: Vec<String> = {
            let c = crate::rpg::inventory::catalogo();
            c.equipo.iter().map(|d| d.id.clone()).chain(c.consumibles.iter().map(|d| d.id.clone())).collect()
        };
        let generico = icono("?").m;
        for id in &ids {
            let m = icono(id).m;
            assert!(m.iter().any(|&v| v != 0), "{id}: vacío");
            assert_ne!(m, generico, "{id}: no tiene icono propio");
            let s = sprite_icono(id);
            assert!(s.key.iter().any(|k| k.is_finite()), "{id}: el icono se ve");
        }
    }

    #[test]
    fn every_mictlan_model_is_built_and_fits_its_box() {
        for k in 200..=215 {
            let m = build(k);
            assert!(m.m.iter().any(|&v| v != 0), "{k} vacío");
            assert!((0..DY).all(|y| (0..DX).all(|x| m.get(x, y, DZ - 1) == 0)), "{k}: se sale por arriba");
        }
        for &f in crate::rpg::foe::ENEMY_KINDS.iter() {
            let (k, s, _) = modelo_de(f);
            assert!(s > 0.0 && build(k).m.iter().any(|&v| v != 0), "{f:?}");
        }
    }

    #[test]
    fn every_model_fits_its_box_and_shows_a_face() {
        for k in TIPOS {
            let m = build(k);
            // nada en la cara de arriba de la caja (se saldría del sprite)
            assert!((0..DY).all(|y| (0..DX).all(|x| m.get(x, y, DZ - 1) == 0)), "{k}: se sale por arriba");
            // la cara: algo en la frente de la cabeza (y ≥ 11, z 27..34) y ojos u ojos de yelmo
            let cara = (27..34).any(|z| (6..13).any(|x| (11..DY).any(|y| m.get(x, y, z) != 0)));
            let ojos = (27..34).any(|z| (6..13).any(|x| (11..DY).any(|y| matches!(m.get(x, y, z), EYE | WHITE))));
            assert!(cara && ojos, "{k}: sin cara visible");
        }
    }

    #[test]
    fn turning_four_quarter_turns_gives_back_the_same_model() {
        let m = build(HERO);
        let mut r = Model { m: m.m.clone() };
        for _ in 0..4 {
            r = girar(&r, 2);
        }
        assert_eq!(r.m, m.m);
        assert_ne!(girar(&m, 2).m, m.m, "un cuarto de vuelta cambia el modelo");
    }

    #[test]
    fn animation_frames_differ_and_every_direction_bakes() {
        let m = build(100);
        let (a, b) = (posar(&m, Anim::Caminar, 0), posar(&m, Anim::Caminar, 2));
        assert_ne!(a.m, b.m, "los pasos se mueven");
        assert_ne!(posar(&m, Anim::Atacar, 0).m, posar(&m, Anim::Atacar, 1).m);
        let rendido = posar(&m, Anim::Rendido, 0);
        let alto = |m: &Model| (0..DZ).rev().find(|&z| (0..DY).any(|y| (0..DX).any(|x| m.get(x, y, z) != 0))).unwrap();
        assert!(alto(&rendido) < alto(&m) - 4, "de rodillas es más bajo");
        let p = Personaje::new(HERO, HERO_SCALE);
        for d in 0..8 {
            let s = p.sprite(Anim::Quieto, 0.0, d);
            assert!(s.key.iter().any(|k| k.is_finite()), "dirección {d} vacía");
        }
        assert_eq!(direccion(0.0, 1.0), 0);
        assert_eq!(direccion(1.0, 0.0), 2);
        assert_eq!(direccion(-1.0, -1.0), 5);
    }
}
