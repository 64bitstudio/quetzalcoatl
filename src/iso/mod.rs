//! Motor isométrico de vóxeles (ticket 060, `docs/definiciones/mundo-abierto-mexica.md` D7).
//!
//! El mundo se describe con vóxeles (1 casilla = 8 vóxeles de lado). No se traza en vivo: cada **unidad** de 8×8
//! casillas se hornea una vez, en hilos de fondo, a una imagen de color y otra de profundidad (con sol, sombras,
//! oclusión ambiental y agua). Los personajes se hornean igual a sprites. Cada cuadro, el compositor junta unidades y
//! sprites comparando profundidad y sube una sola textura.
//!
//! **Proyección** (2:1, en píxeles internos de 960×540): un punto del mundo `(x, y, z)` en vóxeles cae en
//! `X = 4·(x − y)`, `Y = 2·(x + y) − 4·z`. Los rayos de la cámara van en la dirección `(−1, −1, −1)`.
//! **Profundidad:** la clave `x + y + z` del punto visible; mayor es más cerca de la cámara.

pub mod bake;
pub mod compose;
pub mod demo;
pub mod hud;
pub mod inventario;
pub mod lamina;
pub mod vista;
pub mod zona;
pub mod model;

use std::sync::Arc;

/// Vóxeles por casilla (de lado).
pub const VOX: i32 = 8;
/// Casillas de lado de una unidad de horneado.
pub const UNIT_TILES: i32 = 8;
/// Vóxeles de lado de una unidad.
pub const UNIT: i32 = UNIT_TILES * VOX;
/// Altura máxima del mundo en vóxeles.
pub const ZMAX: i32 = 96;
/// Resolución interna del render isométrico.
pub const IW: i32 = 960;
pub const IH: i32 = 540;

/// Materiales del mundo (un byte por vóxel; 0 es aire).
pub mod mat {
    pub const AIR: u8 = 0;
    pub const GRASS: u8 = 1;
    pub const DIRT: u8 = 2;
    pub const SAND: u8 = 3;
    pub const MUD: u8 = 4;
    pub const STUCCO: u8 = 5;
    pub const STONE: u8 = 6;
    pub const RED: u8 = 7;
    pub const BLUE: u8 = 8;
    pub const WHITE: u8 = 9;
    pub const THATCH: u8 = 10;
    pub const WOOD: u8 = 11;
    pub const LEAF: u8 = 12;
    pub const TRUNK: u8 = 13;
    pub const MAIZE: u8 = 14;
    pub const SOIL: u8 = 15;
    pub const WATER: u8 = 16;
    pub const REED: u8 = 20;
    pub const MAGUEY: u8 = 21;
    pub const FIRE: u8 = 22;
    pub const ADOBE: u8 = 25;
    pub const PATH: u8 = 26;
    pub const FLOWER: u8 = 27;
    pub const DOOR: u8 = 28;
    pub const STAIR: u8 = 29;
    pub const TASSEL: u8 = 30;
    pub const LEAF2: u8 = 31;
    pub const POT: u8 = 32;
    pub const MAT: u8 = 33;
    pub const RING: u8 = 34;
    // suelos de los biomas (ticket 061)
    pub const DRY: u8 = 35;
    pub const NEEDLES: u8 = 36;
    pub const JUNGLE: u8 = 37;
    pub const ROCK: u8 = 38;
    // flora (ticket 062)
    pub const OAK: u8 = 39;
    pub const JUNGLE_LEAF: u8 = 40;
    pub const NOPAL: u8 = 41;
    pub const TUNA: u8 = 42;
    pub const PINE: u8 = 43;
    pub const MESQUITE: u8 = 44;
    pub const BARK: u8 = 45;
    // cuenca (ticket 063)
    pub const SNOW: u8 = 46;
    // ruinas (ticket 064)
    pub const STONE_DARK: u8 = 47;
    pub const BASALT: u8 = 48;
    pub const SHELL: u8 = 49;
    pub const GOLD_DULL: u8 = 50;
    pub const FEATHER_GREEN: u8 = 51;
    /// La oscuridad de una boca de cueva (072).
    pub const VOID: u8 = 52;
}

/// Fuente de vóxeles del mundo. Debe ser pura (mismo resultado para la misma consulta) para que el horneado sea
/// determinista y se pueda repartir entre hilos.
pub trait Voxels: Send + Sync {
    fn get(&self, x: i32, y: i32, z: i32) -> u8;
    /// Distancia (Chebyshev, en vóxeles, tope 99) de una columna de agua a la tierra; para espuma y lirios.
    fn to_land(&self, x: i32, y: i32) -> i32;
    /// Altura máxima (exclusiva) de los vóxeles en la columna; acota el horneado.
    fn top(&self, x: i32, y: i32) -> i32 {
        let mut z = ZMAX - 1;
        while z >= 0 && self.get(x, y, z) == mat::AIR {
            z -= 1;
        }
        z + 1
    }
}

/// Coordenada de pantalla (interna, global) de un punto del mundo.
pub fn project(x: f32, y: f32, z: f32) -> (f32, f32) {
    (4.0 * (x - y), 2.0 * (x + y) - 4.0 * z)
}

/// Del píxel global `(sx, sy)` al punto del suelo que se ve ahí (077): se invierte la proyección suponiendo una
/// altura, se lee la del suelo en ese punto y se repite hasta que no cambia. Devuelve vóxeles `(x, y)`.
pub fn desproyectar(sx: f32, sy: f32, suelo: &dyn Fn(f32, f32) -> f32) -> [f32; 2] {
    let a = sx / 4.0; // x − y
    let mut z = suelo(0.0, 0.0).min(0.0);
    let mut p = [0.0, 0.0];
    for _ in 0..12 {
        let b = (sy + 4.0 * z) / 2.0; // x + y
        p = [(a + b) / 2.0, (b - a) / 2.0];
        let nz = suelo(p[0], p[1]);
        if (nz - z).abs() < 0.25 {
            break;
        }
        // medio paso: en las laderas el punto fijo oscila si se salta de golpe
        z = if (nz - z).abs() > 8.0 { nz } else { (z + nz) / 2.0 };
    }
    p
}

/// Rayo de cámara que pasa por el píxel global `(sx, sy)` (su centro), empezando en `z = z0`.
pub fn ray_origin(sx: f32, sy: f32, z0: f32) -> [f32; 3] {
    let (u, v) = (sx / 4.0, sy / 2.0); // u = x − y, v = x + y − 2z
    [(v + 2.0 * z0 + u) / 2.0, (v + 2.0 * z0 - u) / 2.0, z0]
}

/// Dirección de los rayos de cámara.
pub const VIEW: [f32; 3] = [-1.0, -1.0, -1.0];

pub fn hash3(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ (z as u32).wrapping_mul(2147483647);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h & 0xffff) as f32 / 65535.0
}

pub fn noise(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (fx, fy) = (x - xi as f32, y - yi as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (a, b, c, d) = (hash3(xi, yi, 7), hash3(xi + 1, yi, 7), hash3(xi, yi + 1, 7), hash3(xi + 1, yi + 1, 7));
    let (u, v) = (s(fx), s(fy));
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

pub fn fbm(x: f32, y: f32) -> f32 {
    noise(x, y) * 0.55 + noise(x * 2.1 + 5.0, y * 2.1) * 0.3 + noise(x * 4.3, y * 4.3 + 9.0) * 0.15
}

pub type C3 = [f32; 3];
pub fn mix(a: C3, b: C3, t: f32) -> C3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
pub fn mul(a: C3, k: f32) -> C3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// Horneado en hilos de fondo: se piden unidades y llegan cuando están listas.
pub struct Baker {
    tx: std::sync::mpsc::Sender<(i32, i32)>,
    rx: std::sync::mpsc::Receiver<bake::Baked>,
    pending: std::collections::HashSet<(i32, i32)>,
}

impl Baker {
    pub fn new(src: Arc<dyn Voxels>) -> Baker {
        let (tx, jobs) = std::sync::mpsc::channel::<(i32, i32)>();
        let jobs = Arc::new(std::sync::Mutex::new(jobs));
        let (done_tx, rx) = std::sync::mpsc::channel();
        // deja libres dos núcleos: el hilo principal y la precarga de trozos
        let n = std::thread::available_parallelism().map_or(2, |n| n.get()).saturating_sub(2).max(1);
        for _ in 0..n {
            let (jobs, done_tx, src) = (jobs.clone(), done_tx.clone(), src.clone());
            std::thread::spawn(move || loop {
                let job = jobs.lock().ok().and_then(|j| j.recv().ok());
                let Some((ux, uy)) = job else { return };
                if done_tx.send(bake::bake_unit(src.as_ref(), ux, uy)).is_err() {
                    return;
                }
            });
        }
        Baker { tx, rx, pending: Default::default() }
    }
    /// Pide una unidad (si no se pidió ya).
    pub fn request(&mut self, ux: i32, uy: i32) {
        if self.pending.insert((ux, uy)) {
            let _ = self.tx.send((ux, uy));
        }
    }
    /// Unidades terminadas desde la última llamada.
    pub fn collect(&mut self) -> Vec<bake::Baked> {
        let out: Vec<bake::Baked> = self.rx.try_iter().collect();
        for b in &out {
            self.pending.remove(&(b.ux, b.uy));
        }
        out
    }
    pub fn busy(&self) -> usize {
        self.pending.len()
    }
}

/// Un día de 1325 (20 de junio, calendario juliano) para el reloj de la escena hasta que llegue el del mundo (069).
const JDN_1325: i64 = 2_205_185;

/// Mueve los pies de `pos` por `delta` (vóxeles) con la colisión del mundo.
pub type Mover = Box<dyn Fn([f32; 2], [f32; 2]) -> [f32; 2]>;

/// Hoja de personajes para revisión (`QZ_HOJA=iso`, ticket 065): cada fila es un personaje; las columnas, las 8
/// direcciones quieto y después caminar, atacar, capturar y rendido mirando en diagonal. Escribe `QZ_SHOT` (o
/// `hoja_iso.png`) y sale.
pub fn hoja() {
    use macroquad::prelude::*;
    struct Vacio;
    impl Voxels for Vacio {
        fn get(&self, _: i32, _: i32, _: i32) -> u8 {
            mat::AIR
        }
        fn to_land(&self, _: i32, _: i32) -> i32 {
            99
        }
    }
    let tipos = [model::HERO, model::XOLOTL, 0, 100, 101, 5, 3, 6, 1];
    let pjs: Vec<model::Personaje> = std::thread::scope(|s| {
        let hs: Vec<_> = tipos.iter().map(|&k| s.spawn(move || model::Personaje::new(k, if k == model::HERO { model::HERO_SCALE } else { model::PEOPLE_SCALE }))).collect();
        hs.into_iter().map(|h| h.join().expect("hilo de horneado")).collect()
    });
    let (cw, ch) = (72, 112);
    let cols: Vec<(model::Anim, f32, i32)> = (0..8)
        .map(|d| (model::Anim::Quieto, 0.0, d))
        .chain((0..4).map(|i| (model::Anim::Caminar, i as f32 / 8.0, 1)))
        .chain((0..3).map(|i| (model::Anim::Atacar, i as f32 / 6.0, 1)))
        .chain((0..2).map(|i| (model::Anim::Capturar, i as f32 / 6.0, 1)))
        .chain(std::iter::once((model::Anim::Rendido, 0.0, 1)))
        .collect();
    let (w, h) = (cw * cols.len() as i32 + 20, ch * tipos.len() as i32 + 20);
    let mut f = compose::Frame::new(w, h);
    f.clear([0.80, 0.77, 0.68]);
    for (r, p) in pjs.iter().enumerate() {
        for (c, &(anim, t, d)) in cols.iter().enumerate() {
            // el punto del mundo cuyo píxel es (x, y): con la cámara en (0, 0), project da la posición en pantalla
            let (px, py) = (10 + c as i32 * cw + cw / 2, 10 + r as i32 * ch + ch - 14);
            let (u, v) = (px as f32 / 4.0, py as f32 / 2.0);
            let pos = [(v + u) / 2.0, (v - u) / 2.0, 0.0];
            f.blit_sprite(p.sprite(anim, t, d), pos, (0, 0), 2 + r as u32, &Vacio);
        }
    }
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    f.post(&mut rgba);
    // export_png invierte las filas: se entregan de abajo arriba
    let fila = (w * 4) as usize;
    let mut invertida = Vec::with_capacity(rgba.len());
    for y in (0..h as usize).rev() {
        invertida.extend_from_slice(&rgba[y * fila..(y + 1) * fila]);
    }
    let img = Image { bytes: invertida, width: w as u16, height: h as u16 };
    img.export_png(&std::env::var("QZ_SHOT").unwrap_or_else(|_| "hoja_iso.png".into()));
}

/// Lo que la escena de prueba necesita de un mundo.
pub struct Escena {
    pub src: Arc<dyn Voxels>,
    /// Altura del suelo bajo un punto (vóxeles).
    pub ground: Box<dyn Fn(f32, f32) -> f32>,
    pub mover: Mover,
    /// Se llama cada cuadro con la posición del héroe: prepara en segundo plano lo que viene (trozos vecinos).
    pub prefetch: Box<dyn FnMut([f32; 2])>,
    pub start: [f32; 2],
    pub people: Vec<(i32, i32, i32, bool)>,
    /// Unidades de lado del mundo.
    pub units: i32,
    /// Rótulos sobre puntos del mundo (láminas de revisión).
    pub rotulos: Vec<(String, [f32; 3])>,
    /// Cámara fija (láminas); si no, sigue al héroe.
    pub camara: Option<[f32; 3]>,
    /// El mundo abierto, si la escena es del mundo (activa la interfaz, 066).
    pub mundo: Option<Arc<crate::mundo::Mundo>>,
}

fn escena_demo() -> Escena {
    let world = Arc::new(demo::build());
    let (g, n) = (world.clone(), demo::N as f32);
    Escena {
        src: world.clone(),
        ground: Box::new(move |x, y| g.ground(x as i32, y as i32) as f32),
        mover: Box::new(move |p, d| [(p[0] + d[0]).clamp(4.0, n - 4.0), (p[1] + d[1]).clamp(4.0, n - 4.0)]),
        start: [demo::HERO.0 as f32 + 0.5, demo::HERO.1 as f32 + 0.5],
        people: world.people.clone(),
        units: (demo::N + UNIT - 1) / UNIT,
        prefetch: Box::new(|_| {}),
        rotulos: vec![],
        camara: None,
        mundo: None,
    }
}

/// El mundo abierto generado (ticket 061), con colisión por alturas. Empieza en la tierra más cercana al centro.
fn escena_mundo(semilla: u64) -> Escena {
    use crate::mundo::{Mundo, Pisada, LADO, VOX};
    let _ = LADO;
    use crate::rpg::motion::{move_and_slide, TS};
    use macroquad::prelude::vec2;
    let mut m = Mundo::new(semilla);
    // QZ_BANDERAS=a,b: banderas de la era (obras de la cuenca)
    if let Ok(b) = std::env::var("QZ_BANDERAS") {
        m = m.con_banderas(b.split(',').filter(|s| !s.is_empty()).map(String::from).collect());
    }
    let m = Arc::new(m);
    // toda partida empieza en Tenochtitlan, frente a su templo
    let t = m.inicio();
    let mut start = (t.0 + 1, t.1 + 5);
    // QZ_LUGAR=nombre: aparecer junto a un lugar de la cuenca o un ancla (revisión de ruinas y ciudades)
    if let Ok(n) = std::env::var("QZ_LUGAR") {
        let c = crate::mundo::cuenca::cuenca();
        if let Some(p) = c.lugar(&n).map(crate::mundo::cuenca::Cuenca::en_mundo).or_else(|| m.red.anclas.iter().find(|a| a.nombre == n).map(|a| (a.tx, a.ty))) {
            start = (p.0 + 2, p.1 + 14);
        }
    }
    // QZ_INICIO=tx,ty: aparecer en otra casilla (revisión de biomas)
    if let Some((a, b)) = std::env::var("QZ_INICIO").ok().and_then(|v| v.split_once(',').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))) {
        start = (a, b);
    }
    let (g, mv, pf) = (m.clone(), m.clone(), m.clone());
    let mut last_chunk = (-1, -1);
    // la colisión trabaja en píxeles de casilla (TS = 16 por casilla = 2 por vóxel); la caja es de los pies
    let px = TS / VOX as f32;
    let size = vec2(10.0, 8.0);
    Escena {
        src: m.clone(),
        ground: Box::new(move |x, y| g.suelo_en(x, y)),
        mover: Box::new(move |p, d| {
            let pos = vec2(p[0] * px, p[1] * px) - size / 2.0;
            let desde = mv.casilla((p[0] / VOX as f32) as i32, (p[1] / VOX as f32) as i32).alt as i32;
            let (np, _) = move_and_slide(&Pisada { mundo: &mv, desde }, pos, size, vec2(d[0] * px, d[1] * px));
            let c = np + size / 2.0;
            [c.x / px, c.y / px]
        }),
        start: [(start.0 * VOX + VOX / 2) as f32, (start.1 * VOX + VOX / 2) as f32],
        // Tenoch espera frente al templo de 1325
        people: vec![((t.0 - 3) * VOX + VOX / 2, (t.1 + 4) * VOX + VOX / 2, 0, false)],
        units: LADO * VOX / UNIT,
        rotulos: vec![],
        camara: None,
        mundo: Some(m.clone()),
        // al cambiar de trozo, un hilo genera los vecinos (radio 2) para que ni la colisión ni el horneado esperen
        prefetch: Box::new(move |p| {
            use crate::mundo::{TROZO, TROZOS};
            let c = ((p[0] as i32) / (TROZO * VOX), (p[1] as i32) / (TROZO * VOX));
            if c != last_chunk {
                last_chunk = c;
                let m = pf.clone();
                std::thread::spawn(move || {
                    for r in 0..=2 {
                        for dy in -r..=r {
                            for dx in -r..=r {
                                let (x, y) = (c.0 + dx, c.1 + dy);
                                if (0..TROZOS).contains(&x) && (0..TROZOS).contains(&y) {
                                    m.trozo(x, y);
                                }
                            }
                        }
                    }
                });
            }
        }),
    }
}

/// Lámina de piezas (ticket 062): cámara fija en el centro, el héroe a un lado como escala.
fn escena_lamina(d: lamina::Denso) -> Escena {
    let d = Arc::new(d);
    let (g, n) = (d.clone(), lamina::N as f32);
    let c = n / 2.0;
    Escena {
        src: d.clone(),
        ground: Box::new(move |x, y| g.ground(x, y)),
        mover: Box::new(move |p, dd| [(p[0] + dd[0]).clamp(4.0, n - 4.0), (p[1] + dd[1]).clamp(4.0, n - 4.0)]),
        start: [c + 75.0, c + 75.0],
        people: vec![],
        units: (lamina::N + UNIT - 1) / UNIT,
        prefetch: Box::new(|_| {}),
        rotulos: d.rotulos.clone(),
        camara: Some([c, c, 8.0]),
        mundo: None,
    }
}

/// Escena de prueba del motor. `QZ_ISO=1`: Tenochtitlan junto al lago, como el piloto aprobado. `QZ_ISO=mundo`: el
/// mundo abierto generado con `QZ_SEED` (061). El héroe se mueve con las flechas. Respeta `QZ_SHOT` y `QZ_FRAMES`.
pub async fn run_demo() {
    use macroquad::prelude::*;
    let t0 = std::time::Instant::now();
    let modo = std::env::var("QZ_ISO").unwrap_or_default();
    let mut scene = match modo.as_str() {
        "mundo" => escena_mundo(std::env::var("QZ_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(21)),
        "piezas" => escena_lamina(lamina::flora()),
        "obras" => escena_lamina(lamina::obras()),
        "agua" => escena_lamina(lamina::agua()),
        _ => escena_demo(),
    };
    let build_ms = t0.elapsed().as_secs_f32() * 1000.0;
    let mut baker = Baker::new(scene.src.clone());
    let mut units: std::collections::HashMap<(i32, i32), bake::Baked> = Default::default();
    let hero_pj = model::Personaje::new(model::HERO, model::HERO_SCALE);
    let mut hero_dir = 1;
    let mut paso_t = 0.0f32;
    // un sprite por tipo y orientación, compartido por la gente de la escena
    let mut sprites: std::collections::HashMap<(i32, bool), model::Sprite> = Default::default();
    let mut cast: Vec<((i32, bool), [f32; 3])> = vec![];
    for &(x, y, k, rot) in &scene.people {
        sprites.entry((k, rot)).or_insert_with(|| model::bake_sprite(&model::build(k), model::PEOPLE_SCALE, rot));
        cast.push(((k, rot), [x as f32 + 0.5, y as f32 + 0.5, (scene.ground)(x as f32 + 0.5, y as f32 + 0.5)]));
    }
    let mut hero = scene.start;
    let mut frame = compose::Frame::new(IW, IH);
    // interfaz del mundo abierto (066)
    let mut ui = hud::Hud::new();
    let mut explorado = hud::Explorado::default();
    ui.retrato(hero_pj.sprite(model::Anim::Quieto, 0.0, 1));
    let mut aviso_tenoch = false;
    let mut img = Image::gen_image_color(IW as u16, IH as u16, BLACK);
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    let shot = std::env::var("QZ_SHOT").ok();
    let shot_frame: u32 = std::env::var("QZ_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(90);
    let mut frames = 0u32;
    let (mut bake_ms, mut baked_n, mut comp_ms_sum, mut comp_n) = (0.0f32, 0u32, 0.0f32, 0u32);
    let started = std::time::Instant::now();
    let mut first_full: Option<f32> = None;
    // QZ_AUTO=1: el héroe camina solo en un circuito; QZ_SEGUNDOS=n: sale tras n segundos (medición de fps)
    let auto = std::env::var("QZ_AUTO").is_ok();
    // QZ_AUTO=recto: camina en línea recta (cruza varios trozos)
    let straight = std::env::var("QZ_AUTO").is_ok_and(|v| v == "recto");
    let seconds: Option<f32> = std::env::var("QZ_SEGUNDOS").ok().and_then(|v| v.parse().ok());
    let (mut ft_sum, mut ft_n, mut ft_max, mut slow) = (0.0f32, 0u32, 0.0f32, 0u32);
    loop {
        let real_dt = get_frame_time();
        if frames > 30 {
            ft_sum += real_dt;
            ft_n += 1;
            ft_max = ft_max.max(real_dt);
            if real_dt > 1.0 / 50.0 {
                slow += 1;
            }
        }
        let dt = if shot.is_some() { 1.0 / 60.0 } else { get_frame_time().min(1.0 / 30.0) };
        // movimiento: arriba en pantalla es (−1, −1) en el mundo
        let mut d = [0.0f32, 0.0];
        if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
            d[0] -= 1.0;
            d[1] -= 1.0;
        }
        if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
            d[0] += 1.0;
            d[1] += 1.0;
        }
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            d[0] -= 1.0;
            d[1] += 1.0;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            d[0] += 1.0;
            d[1] -= 1.0;
        }
        if straight {
            // recto hacia la derecha de la pantalla (cruza trozos)
            d = [1.0, -1.0];
        } else if auto {
            // circuito: abajo, derecha, arriba, izquierda; 2 s por tramo
            let leg = ((started.elapsed().as_secs_f32() / 2.0) as i32) % 4;
            d = [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]][leg as usize];
        }
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len > 0.0 {
            let sp = 40.0 * dt / len;
            hero = (scene.mover)(hero, [d[0] * sp, d[1] * sp]);
            hero_dir = model::direccion(d[0], d[1]);
            paso_t += dt;
        } else {
            paso_t = 0.0;
        }
        (scene.prefetch)(hero);
        let hz = (scene.ground)(hero[0], hero[1]);
        // cámara centrada en el héroe
        let (hx, hy) = match scene.camara {
            Some(c) => project(c[0], c[1], c[2]),
            None => project(hero[0], hero[1], hz + 6.0),
        };
        let cam = ((hx - IW as f32 / 2.0).round() as i32, (hy - IH as f32 / 2.0).round() as i32);
        // unidades visibles: se piden las que faltan, de la más cercana a la más lejana
        let foco = scene.camara.map_or(hero, |c| [c[0], c[1]]);
        let (hux, huy) = ((foco[0] as i32) / UNIT, (foco[1] as i32) / UNIT);
        let mut want = compose::visible_units(cam, IW, IH, (hux, huy), scene.units);
        // se olvidan las unidades lejanas (el mundo abierto no cabe entero en memoria)
        units.retain(|&(ux, uy), _| (ux - hux).abs() + (uy - huy).abs() <= 16);
        want.sort_by_key(|&(ux, uy)| (ux - hux).abs() + (uy - huy).abs());
        for &(ux, uy) in &want {
            if !units.contains_key(&(ux, uy)) {
                baker.request(ux, uy);
            }
        }
        for b in baker.collect() {
            bake_ms += b.ms;
            baked_n += 1;
            units.insert((b.ux, b.uy), b);
        }
        if first_full.is_none() && want.iter().all(|k| units.contains_key(k)) {
            first_full = Some(started.elapsed().as_secs_f32());
        }
        // composición
        let c0 = std::time::Instant::now();
        frame.clear([0.20, 0.32, 0.16]);
        for k in &want {
            if let Some(u) = units.get(k) {
                frame.blit_unit(u, cam);
            }
        }
        frame.ring([hero[0], hero[1], hz], cam);
        for (i, (k, p)) in cast.iter().enumerate() {
            frame.blit_sprite(&sprites[k], *p, cam, i as u32 + 2, scene.src.as_ref());
        }
        let anim = if paso_t > 0.0 { model::Anim::Caminar } else { model::Anim::Quieto };
        frame.blit_sprite(hero_pj.sprite(anim, paso_t, hero_dir), [hero[0], hero[1], hz], cam, 1, scene.src.as_ref());
        frame.post(&mut img.bytes);
        comp_ms_sum += c0.elapsed().as_secs_f32() * 1000.0;
        comp_n += 1;
        tex.update(&img);
        clear_background(BLACK);
        let s = (screen_width() / IW as f32).min(screen_height() / IH as f32);
        let (w, h) = (IW as f32 * s, IH as f32 * s);
        let (ox, oy) = ((screen_width() - w) / 2.0, (screen_height() - h) / 2.0);
        draw_texture_ex(&tex, ox, oy, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        if let Some(m) = &scene.mundo {
            let vx = crate::mundo::VOX as f32;
            let hc = ((hero[0] / vx) as i32, (hero[1] / vx) as i32);
            explorado.marcar(hc.0, hc.1, 14);
            ui.actualizar(m, hc, dt, &explorado);
            // el lugar más cercano (cuenca o ancla) a menos de 10 casillas
            let cu = crate::mundo::cuenca::cuenca();
            let mut lugares: Vec<(String, (i32, i32))> = cu.lugares.iter().filter(|l| !matches!(l.tipo, crate::mundo::cuenca::TipoLugar::Puerta)).map(|l| (l.nombre.clone(), crate::mundo::cuenca::Cuenca::en_mundo(l))).collect();
            lugares.extend(m.red.anclas.iter().map(|a| (a.nombre.clone(), (a.tx, a.ty))));
            let cerca = lugares.iter().filter(|(_, p)| (p.0 - hc.0).pow(2) + (p.1 - hc.1).pow(2) < 100).min_by_key(|(_, p)| (p.0 - hc.0).pow(2) + (p.1 - hc.1).pow(2));
            ui.lugar(cerca.map(|(n, _)| n.as_str()));
            // Tenoch: objetivo del rastreador y etiqueta cuando está cerca
            let tenoch = scene.people.first().map(|&(x, y, ..)| (x / crate::mundo::VOX, y / crate::mundo::VOX));
            let mut etiqueta = None;
            if let Some(tc) = tenoch {
                if (tc.0 - hc.0).pow(2) + (tc.1 - hc.1).pow(2) <= 16 {
                    let (tx, ty) = ((tc.0 * crate::mundo::VOX) as f32 + 4.0, (tc.1 * crate::mundo::VOX) as f32 + 4.0);
                    let (px, py) = project(tx, ty, (scene.ground)(tx, ty) + 22.0);
                    etiqueta = Some(("Tenoch", "Hablar", vec2(ox + (px - cam.0 as f32) * s, oy + (py - cam.1 as f32) * s)));
                    if !aviso_tenoch {
                        ui.aviso("Nueva entrada: Tenoch, guía de los mexicas.");
                        aviso_tenoch = true;
                    }
                }
            }
            // en los mapas, solo los lugares ya explorados
            let mut marcas: Vec<((i32, i32), bool)> = lugares.iter().filter(|(_, p)| explorado.visto(p.0, p.1)).map(|(_, p)| (*p, false)).collect();
            if let Some(tc) = tenoch {
                marcas.push((tc, true));
            }
            let dia = crate::calendar::Tonalli::of(JDN_1325).name();
            let pasos = [("Llega al islote del águila y el nopal", true), ("Habla con Tenoch frente al templo", false), ("Ofrenda al brasero de Huitzilopochtli 0/1", false)];
            let grupo = [("Xólotl", 0.9, Color::new(0.30, 0.28, 0.34, 1.0)), ("Sacerdote", 0.55, Color::new(0.10, 0.10, 0.12, 1.0))];
            let habilidades: Vec<hud::Boton> = [("Q", "Tajo", 0.0), ("W", "Giro", 0.0), ("E", "Embestida", 0.6), ("R", "Frenesí", 0.0), ("D", "Canto", 0.0), ("F", "Ráfaga", 0.0)]
                .iter()
                .map(|&(tecla, nombre, recarga)| hud::Boton { tecla, nombre: nombre.into(), recarga, bloqueada: false, ficha: String::new() })
                .collect();
            ui.dibujar(&hud::Datos {
                nombre: "Ehécatl-Quetzalcóatl",
                vida: (78, 100),
                tonalli: (37, 60),
                cautivos: 1,
                grupo: &grupo,
                // la veintena y el año los da el reloj del mundo (069); por ahora, fijos en 1325
                reloj: (dia, "Tóxcatl · 2 Calli (1325)".into(), 10.0),
                mision: Some(("La fundación", "Era I", &pasos, tenoch.map(|tc| hud::rastreo(hc, tc, "Tenoch")))),
                habilidades: &habilidades,
                etiqueta,
                heroe: hc,
                marcas: &marcas,
            });
        }
        for (t, p) in &scene.rotulos {
            let (px, py) = project(p[0], p[1], p[2]);
            let (sx, sy) = (ox + (px - cam.0 as f32) * s, oy + (py - cam.1 as f32) * s);
            crate::font::draw_centered(t, sx, sy, 2.0 * s, Color::new(1.0, 0.95, 0.8, 1.0));
        }
        frames += 1;
        if let Some(path) = &shot {
            // las capturas esperan a que estén horneadas todas las unidades visibles
            if frames >= shot_frame && baker.busy() == 0 {
                get_screen_data().export_png(path);
                break;
            }
        } else if is_key_pressed(KeyCode::Escape) || seconds.is_some_and(|t| started.elapsed().as_secs_f32() > t) {
            break;
        }
        next_frame().await;
    }
    let mem: usize = units.values().map(|u| u.bytes()).sum();
    println!(
        "[iso] mundo {build_ms:.0} ms · {baked_n} unidades horneadas, {:.0} ms de CPU por unidad · memoria {:.1} MB ({:.2} MB por unidad) · composición {:.2} ms/cuadro · todo visible a los {:.2} s",
        if baked_n > 0 { bake_ms / baked_n as f32 } else { 0.0 },
        mem as f32 / 1e6,
        if units.is_empty() { 0.0 } else { mem as f32 / 1e6 / units.len() as f32 },
        if comp_n > 0 { comp_ms_sum / comp_n as f32 } else { 0.0 },
        first_full.unwrap_or(-1.0)
    );
    if ft_n > 0 {
        println!("[iso] cuadro medio {:.2} ms ({:.0} fps) · peor {:.1} ms · {slow} de {ft_n} cuadros sobre 20 ms", ft_sum / ft_n as f32 * 1000.0, ft_n as f32 / ft_sum, ft_max * 1000.0);
    }
}

#[cfg(test)]
mod tests_desproyectar {
    use super::*;

    #[test]
    fn a_point_of_the_ground_comes_back_to_the_same_tile_even_on_slopes() {
        let m = crate::mundo::Mundo::new(21);
        let (mut bien, mut total, mut relieve) = (0, 0, 0);
        // de las afueras de la cuenca a los cerros: un barrido con llano, orillas y laderas
        for ty in (380..680).step_by(7) {
            for tx in (380..680).step_by(7) {
                let (x, y) = (tx as f32 * 8.0 + 3.5, ty as f32 * 8.0 + 3.5);
                let z = m.suelo_en(x, y);
                if (m.suelo_en(x + 8.0, y) - z).abs() >= 2.0 || (m.suelo_en(x, y + 8.0) - z).abs() >= 2.0 {
                    relieve += 1;
                }
                let (sx, sy) = project(x, y, z);
                let p = desproyectar(sx, sy, &|a, b| m.suelo_en(a, b));
                total += 1;
                if (p[0] / 8.0).floor() as i32 == tx && (p[1] / 8.0).floor() as i32 == ty {
                    bien += 1;
                }
            }
        }
        assert!(relieve > 50, "el barrido tiene relieve ({relieve})");
        let tasa = bien as f32 / total as f32;
        eprintln!("[picking] {bien} de {total} con {relieve} en relieve");
        assert!(tasa > 0.97, "vuelven a su casilla {bien} de {total}");
    }
}
