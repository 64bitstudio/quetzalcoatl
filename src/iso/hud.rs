//! Interfaz del mundo abierto (ticket 066, `docs/definiciones/mundo-abierto-mexica.md` D8 y HU-2), según la maqueta
//! aprobada (`docs/definiciones/img/piloto-iso-escena.png`): retrato, vida, tonalli y cautivos; grupo; letrero de
//! lugar; minimapa redondo con niebla y los cuatro rumbos de color; reloj; rastreador con distancia; barra de
//! habilidades; avisos del códice; etiqueta "E · Hablar"; mapa completo (tecla M).
use macroquad::prelude::*;

use crate::font;
use crate::mundo::{Mundo, LADO};

/// Lo explorado, una casilla por bit (va en el guardado v3, 068).
#[derive(Clone, PartialEq, Debug)]
pub struct Explorado {
    bits: Vec<u64>,
}

impl Default for Explorado {
    fn default() -> Self {
        Explorado { bits: vec![0; ((LADO * LADO) as usize).div_ceil(64)] }
    }
}

impl Explorado {
    fn i(tx: i32, ty: i32) -> Option<usize> {
        ((0..LADO).contains(&tx) && (0..LADO).contains(&ty)).then_some((ty * LADO + tx) as usize)
    }
    pub fn visto(&self, tx: i32, ty: i32) -> bool {
        Self::i(tx, ty).is_some_and(|i| self.bits[i / 64] >> (i % 64) & 1 == 1)
    }
    /// Marca un círculo de radio `r` casillas.
    pub fn marcar(&mut self, tx: i32, ty: i32, r: i32) {
        for y in ty - r..=ty + r {
            for x in tx - r..=tx + r {
                if (x - tx).pow(2) + (y - ty).pow(2) <= r * r {
                    if let Some(i) = Self::i(x, y) {
                        self.bits[i / 64] |= 1 << (i % 64);
                    }
                }
            }
        }
    }
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn cuantas(&self) -> u32 {
        self.bits.iter().map(|b| b.count_ones()).sum()
    }
    /// Bytes compactos (pares de palabras repetidas: cuántas y cuál), para el guardado v3 (068).
    pub fn a_bytes(&self) -> Vec<u8> {
        let mut out = vec![];
        let mut i = 0;
        while i < self.bits.len() {
            let w = self.bits[i];
            let mut n = 1u32;
            while i + (n as usize) < self.bits.len() && self.bits[i + n as usize] == w && n < u32::MAX {
                n += 1;
            }
            out.extend_from_slice(&n.to_le_bytes());
            out.extend_from_slice(&w.to_le_bytes());
            i += n as usize;
        }
        out
    }
    #[cfg_attr(not(test), allow(dead_code))]
    /// En hexadecimal, para el guardado (JSON).
    pub fn a_hex(&self) -> String {
        self.a_bytes().iter().map(|b| format!("{b:02x}")).collect()
    }
    pub fn de_hex(h: &str) -> Option<Explorado> {
        if !h.len().is_multiple_of(2) {
            return None;
        }
        let b: Option<Vec<u8>> = (0..h.len()).step_by(2).map(|i| u8::from_str_radix(h.get(i..i + 2)?, 16).ok()).collect();
        Explorado::de_bytes(&b?)
    }
    pub fn de_bytes(b: &[u8]) -> Option<Explorado> {
        let mut e = Explorado::default();
        let (mut i, mut k) = (0usize, 0usize);
        while k + 12 <= b.len() {
            let n = u32::from_le_bytes(b[k..k + 4].try_into().ok()?) as usize;
            let w = u64::from_le_bytes(b[k + 4..k + 12].try_into().ok()?);
            if i + n > e.bits.len() {
                return None;
            }
            e.bits[i..i + n].fill(w);
            i += n;
            k += 12;
        }
        (i == e.bits.len() && k == b.len()).then_some(e)
    }
}

/// El rumbo de un desplazamiento, como se dice en México (el norte es −y).
pub fn rumbo(dx: f32, dy: f32) -> &'static str {
    const R: [&str; 8] = ["norte", "nororiente", "oriente", "suroriente", "sur", "surponiente", "poniente", "norponiente"];
    let a = dx.atan2(-dy).to_degrees().rem_euclid(360.0);
    R[((a / 45.0).round() as usize) % 8]
}

/// Distancia en casillas dicha en metros o kilómetros (escala de la cuenca: 2.6 casillas por km).
pub fn distancia(casillas: f32) -> String {
    let km = casillas / crate::mundo::cuenca::KM;
    if km < 1.0 {
        format!("{} m", ((km * 1000.0) / 10.0).round() as i32 * 10)
    } else if km < 10.0 {
        format!("{km:.1} km")
    } else {
        format!("{} km", km.round() as i32)
    }
}

/// La línea del rastreador: "> destino · 3.5 km al nororiente". De cerca (menos de 5 casillas) la escala geográfica
/// de la cuenca no sirve (una casilla son ~385 m del mapa, pero se ve como unos pasos): "a unos pasos al …".
pub fn rastreo(desde: (i32, i32), hasta: (i32, i32), nombre: &str) -> String {
    let (dx, dy) = ((hasta.0 - desde.0) as f32, (hasta.1 - desde.1) as f32);
    let d = (dx * dx + dy * dy).sqrt();
    if d < 2.0 {
        format!("> {nombre} · aquí")
    } else if d < 5.0 {
        format!("> {nombre} · a unos pasos al {}", rumbo(dx, dy))
    } else {
        format!("> {nombre} · {} al {}", distancia(d), rumbo(dx, dy))
    }
}

/// Color de una casilla en los mapas.
pub fn color_casilla(m: &Mundo, tx: i32, ty: i32) -> [u8; 3] {
    m.color_cenital(tx, ty)
}

/// La misión activa en el rastreador: título, era, objetivos (texto, hecho) y la línea de distancia.
pub type Mision<'a> = (&'a str, &'a str, &'a [(&'a str, bool)], Option<String>);

/// Lo que la interfaz muestra en un cuadro.
pub struct Datos<'a> {
    pub nombre: &'a str,
    pub vida: (i32, i32),
    pub tonalli: (i32, i32),
    pub cautivos: u32,
    pub grupo: &'a [(&'a str, f32, Color)],
    /// Día del tonalpohualli, segunda línea (veintena y año) y hora (0..24).
    pub reloj: (String, String, f32),
    /// Título, era y objetivos (texto, hecho) de la misión activa, y la línea del rastreador.
    pub mision: Option<Mision<'a>>,
    /// Los botones de la barra de habilidades (080).
    pub habilidades: &'a [Boton],
    /// Nombre sobre el personaje cercano, la acción ("Hablar", "Capturar") y su posición en pantalla.
    pub etiqueta: Option<(&'a str, &'a str, Vec2)>,
    pub heroe: (i32, i32),
    /// Marcas del minimapa: casilla y si es el objetivo.
    pub marcas: &'a [((i32, i32), bool)],
}

/// Un sprite de vóxeles como textura, recortado a lo que tiene dibujado (iconos, 082).
pub fn textura_recortada(s: &super::model::Sprite) -> Texture2D {
    let (mut x0, mut y0, mut x1, mut y1) = (s.w, s.h, 0, 0);
    for y in 0..s.h {
        for x in 0..s.w {
            if s.key[(y * s.w + x) as usize].is_finite() {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
    }
    if x1 <= x0 || y1 <= y0 {
        return textura_de(s);
    }
    let mut img = Image::gen_image_color((x1 - x0) as u16, (y1 - y0) as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in y0..y1 {
        for x in x0..x1 {
            let i = (y * s.w + x) as usize;
            if s.key[i].is_finite() {
                let c = s.color[i];
                img.set_pixel((x - x0) as u32, (y - y0) as u32, Color::from_rgba(c[0], c[1], c[2], 255));
            }
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Nearest);
    t
}

/// Un sprite de vóxeles como textura (retratos e iconos).
pub fn textura_de(s: &super::model::Sprite) -> Texture2D {
    let mut img = Image::gen_image_color(s.w as u16, s.h as u16, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in 0..s.h {
        for x in 0..s.w {
            let i = (y * s.w + x) as usize;
            if s.key[i].is_finite() {
                let c = s.color[i];
                img.set_pixel(x as u32, y as u32, Color::from_rgba(c[0], c[1], c[2], 255));
            }
        }
    }
    let t = Texture2D::from_image(&img);
    t.set_filter(FilterMode::Nearest);
    t
}

/// Un botón de la barra de habilidades (080): tecla, nombre, recarga (0..1), si no se puede (sin tonalli o sin
/// habilidad) y la ficha que se ve al pasar el mouse.
pub struct Boton {
    pub tecla: &'static str,
    pub nombre: String,
    pub recarga: f32,
    pub bloqueada: bool,
    pub ficha: String,
}

pub const OBS: Color = Color::new(0.086, 0.078, 0.094, 0.85);
pub const GOLD: Color = Color::new(0.91, 0.75, 0.36, 1.0);
pub const CREAM: Color = Color::new(0.96, 0.91, 0.80, 1.0);
pub const MUTED: Color = Color::new(0.75, 0.69, 0.59, 1.0);
pub const JADE: Color = Color::new(0.25, 0.70, 0.55, 1.0);

/// El cursor del juego (079): una punta de flecha de oro con borde de obsidiana; sobre un enemigo se vuelve roja con
/// una navaja cruzada, sobre un rendido lleva una cuerda, sobre una persona o un altar un punto claro.
pub fn cursor(p: Vec2, sobre: Option<crate::rpg::orden::Objetivo>) {
    use crate::rpg::orden::Objetivo;
    let u = (screen_height() / 1080.0).max(0.5) * 1.4;
    let (relleno, marca) = match sobre {
        Some(Objetivo::Enemigo(_)) => (Color::new(0.85, 0.22, 0.18, 1.0), 1),
        Some(Objetivo::Rendido(_)) => (GOLD, 2),
        Some(_) => (CREAM, 3),
        None => (GOLD, 0),
    };
    let (a, b, c) = (p, p + vec2(0.0, 26.0 * u), p + vec2(18.0 * u, 18.0 * u));
    draw_triangle(a + vec2(-2.0, -2.0) * u, b + vec2(-2.0, 3.0) * u, c + vec2(3.0, 2.0) * u, Color::new(0.06, 0.05, 0.07, 1.0));
    draw_triangle(a, b, c, relleno);
    let q = p + vec2(22.0, 26.0) * u;
    match marca {
        1 => {
            draw_line(q.x - 6.0 * u, q.y - 6.0 * u, q.x + 6.0 * u, q.y + 6.0 * u, 3.0 * u, Color::new(0.06, 0.05, 0.07, 1.0));
            draw_line(q.x + 6.0 * u, q.y - 6.0 * u, q.x - 6.0 * u, q.y + 6.0 * u, 3.0 * u, Color::new(0.06, 0.05, 0.07, 1.0));
        }
        2 => draw_circle_lines(q.x, q.y, 6.0 * u, 2.5 * u, GOLD),
        3 => draw_circle(q.x, q.y, 4.0 * u, CREAM),
        _ => {}
    }
}

/// Estado de la interfaz entre cuadros: texturas de los mapas, letrero y avisos.
pub struct Hud {
    minimapa: Option<Texture2D>,
    centro_minimapa: (i32, i32),
    mapa: Option<Texture2D>,
    pub mapa_abierto: bool,
    retrato: Option<Texture2D>,
    letrero: Option<(String, f32)>,
    ultimo_lugar: Option<String>,
    avisos: Vec<(String, f32)>,
}

/// Radio del minimapa en píxeles de su textura y casillas por píxel.
const MR: i32 = 110;
const MK: f32 = 0.55;

impl Hud {
    pub fn new() -> Hud {
        Hud { minimapa: None, centro_minimapa: (-999, -999), mapa: None, mapa_abierto: false, retrato: None, letrero: None, ultimo_lugar: None, avisos: vec![] }
    }

    pub fn retrato(&mut self, s: &super::model::Sprite) {
        self.retrato = Some(textura_de(s));
    }

    /// El retrato del héroe (también lo usa el panel de inventario, 082).
    pub fn retrato_tex(&self) -> Option<&Texture2D> {
        self.retrato.as_ref()
    }

    /// Avisa al llegar a un lugar nuevo (letrero de 3 s).
    pub fn lugar(&mut self, nombre: Option<&str>) {
        if nombre.map(String::from) != self.ultimo_lugar {
            if let Some(n) = nombre {
                self.letrero = Some((n.to_string(), 3.5));
            }
            self.ultimo_lugar = nombre.map(String::from);
        }
    }

    /// El mundo cambió (sus obras): el minimapa se rehace en el próximo cuadro (076).
    pub fn refrescar_minimapa(&mut self) {
        self.minimapa = None;
        self.mapa = None;
    }

    pub fn aviso(&mut self, texto: &str) {
        self.avisos.push((texto.to_string(), 6.0));
    }

    /// Avanza el tiempo, marca lo explorado y rehace el minimapa si el héroe se movió.
    /// Lo explorado lo lleva la partida (se guarda, 068); aquí solo se lee.
    pub fn actualizar(&mut self, m: &Mundo, heroe: (i32, i32), dt: f32, explorado: &Explorado) {
        self.pasar(dt);
        let (cx, cy) = self.centro_minimapa;
        if (heroe.0 - cx).abs() + (heroe.1 - cy).abs() >= 2 || self.minimapa.is_none() {
            self.centro_minimapa = heroe;
            self.minimapa = Some(Self::hacer_minimapa(heroe, |tx, ty| if explorado.visto(tx, ty) { color_casilla(m, tx, ty) } else { Self::niebla(tx, ty) }));
        }
        // QZ_MAPA_ABIERTO=1: el mapa completo abierto desde el inicio (capturas)
        let pedido = self.mapa.is_none() && std::env::var("QZ_MAPA_ABIERTO").is_ok();
        if is_key_pressed(KeyCode::M) || pedido {
            self.mapa_abierto = !self.mapa_abierto;
            if self.mapa_abierto {
                self.mapa = Some(Self::hacer_mapa(m, explorado));
            }
        }
    }

    /// Lo mismo dentro de una dimensión (072): el minimapa es la sala, sin niebla ni mapa del mundo.
    pub fn actualizar_sala(&mut self, z: &crate::rpg::zone::Zone, heroe: (i32, i32), dt: f32) {
        use crate::rpg::zone::Cell;
        self.pasar(dt);
        self.mapa_abierto = false;
        let (cx, cy) = self.centro_minimapa;
        if (heroe.0 - cx).abs() + (heroe.1 - cy).abs() >= 1 || self.minimapa.is_none() {
            self.centro_minimapa = heroe;
            self.minimapa = Some(Self::hacer_minimapa(heroe, |tx, ty| {
                if tx < 0 || ty < 0 || tx as usize >= z.w || ty as usize >= z.h {
                    return [20, 16, 22];
                }
                match z.at(tx, ty) {
                    Cell::Muro | Cell::Casa | Cell::Templo | Cell::Lanzador(_) | Cell::Pilar => [70, 64, 66],
                    Cell::Agua => [40, 70, 110],
                    Cell::Abismo => [10, 8, 12],
                    Cell::Salida(_) => [214, 178, 92],
                    Cell::Candado(_) => [150, 60, 40],
                    Cell::Altar => [70, 170, 130],
                    _ => [132, 120, 104],
                }
            }));
        }
    }

    fn pasar(&mut self, dt: f32) {
        if let Some((_, t)) = &mut self.letrero {
            *t -= dt;
            if *t <= 0.0 {
                self.letrero = None;
            }
        }
        for a in &mut self.avisos {
            a.1 -= dt;
        }
        self.avisos.retain(|a| a.1 > 0.0);
    }

    fn niebla(tx: i32, ty: i32) -> [u8; 3] {
        let n = (crate::iso::hash3(tx / 3, ty / 3, 5) * 18.0) as u8;
        [92 + n, 80 + n, 62 + n]
    }

    fn hacer_minimapa(c: (i32, i32), color: impl Fn(i32, i32) -> [u8; 3]) -> Texture2D {
        let n = (2 * MR) as u16;
        let mut img = Image::gen_image_color(n, n, Color::new(0.0, 0.0, 0.0, 0.0));
        let s2 = std::f32::consts::FRAC_1_SQRT_2;
        for j in 0..2 * MR {
            for i in 0..2 * MR {
                let (dx, dy) = ((i - MR) as f32, (j - MR) as f32);
                if dx * dx + dy * dy > (MR * MR) as f32 {
                    continue;
                }
                // orientado como la cámara isométrica: arriba en pantalla es (−1, −1) en el mundo
                let wx = c.0 as f32 + (dx + dy) * s2 * MK;
                let wy = c.1 as f32 + (dy - dx) * s2 * MK;
                let (tx, ty) = (wx.floor() as i32, wy.floor() as i32);
                let col = color(tx, ty);
                img.set_pixel(i as u32, j as u32, Color::from_rgba(col[0], col[1], col[2], 255));
            }
        }
        let t = Texture2D::from_image(&img);
        t.set_filter(FilterMode::Nearest);
        t
    }

    fn hacer_mapa(m: &Mundo, explorado: &Explorado) -> Texture2D {
        let (n, k) = (512u16, LADO / 512);
        let mut img = Image::gen_image_color(n, n, BLACK);
        for j in 0..n as i32 {
            for i in 0..n as i32 {
                let (tx, ty) = (i * k, j * k);
                let col = if explorado.visto(tx, ty) { color_casilla(m, tx, ty) } else { Self::niebla(tx, ty) };
                img.set_pixel(i as u32, j as u32, Color::from_rgba(col[0], col[1], col[2], 255));
            }
        }
        let t = Texture2D::from_image(&img);
        t.set_filter(FilterMode::Nearest);
        t
    }

    /// Dibuja la interfaz en la pantalla.
    pub fn dibujar(&self, d: &Datos) {
        let (sw, sh) = (screen_width(), screen_height());
        let u = sh / 1080.0; // unidad: un píxel de la maqueta de 1080p
        // texto en coordenadas de la maqueta de 1080p
        let t = |s: &str, x: f32, y: f32, tam: f32, c: Color| font::draw_s(s, x * u, y * u, tam * u / 8.0, c);
        let ancho = |s: &str, tam: f32| font::text_width(s, tam * u / 8.0) / u;
        let panel = |x: f32, y: f32, w: f32, h: f32| {
            draw_rectangle(x * u, y * u, w * u, h * u, OBS);
            draw_rectangle_lines(x * u, y * u, w * u, h * u, 3.0 * u, GOLD);
        };
        let barra = |x: f32, y: f32, w: f32, h: f32, f: f32, c: Color, txt: &str| {
            draw_rectangle(x * u, y * u, w * u, h * u, Color::new(0.04, 0.03, 0.04, 0.9));
            draw_rectangle((x + 3.0) * u, (y + 3.0) * u, ((w - 6.0) * f.clamp(0.0, 1.0)) * u, (h - 6.0) * u, c);
            t(txt, x + 8.0, y + h / 2.0 - 9.0, 20.0, CREAM);
        };
        // ---- héroe
        panel(24.0, 24.0, 496.0, 152.0);
        draw_circle(102.0 * u, 100.0 * u, 62.0 * u, JADE);
        if let Some(r) = &self.retrato {
            let (rw, rh) = (r.width(), r.height());
            let k = 118.0 * u / rh.max(rw);
            draw_texture_ex(r, 102.0 * u - rw * k / 2.0, 100.0 * u - rh * k * 0.62, WHITE, DrawTextureParams { dest_size: Some(vec2(rw * k, rh * k)), ..Default::default() });
        }
        draw_circle_lines(102.0 * u, 100.0 * u, 62.0 * u, 4.0 * u, GOLD);
        // el nombre (con el rango) cabe en el panel: se achica si es largo
        let tam = (36.0 * 316.0 / ancho(d.nombre, 36.0).max(1.0)).min(36.0);
        t(d.nombre, 186.0, 34.0 + (36.0 - tam) / 2.0, tam, GOLD);
        barra(186.0, 88.0, 310.0, 30.0, d.vida.0 as f32 / d.vida.1.max(1) as f32, Color::new(0.77, 0.21, 0.16, 1.0), &format!("Vida {}/{}", d.vida.0, d.vida.1));
        barra(186.0, 126.0, 230.0, 26.0, d.tonalli.0 as f32 / d.tonalli.1.max(1) as f32, Color::new(0.20, 0.67, 0.67, 1.0), &format!("Tonalli {}/{}", d.tonalli.0, d.tonalli.1));
        // rombo de cautivos
        let (rx, ry) = (470.0 * u, 134.0 * u);
        draw_poly(rx, ry, 4, 22.0 * u, 0.0, Color::new(0.75, 0.19, 0.14, 1.0));
        draw_poly_lines(rx, ry, 4, 22.0 * u, 0.0, 2.0 * u, GOLD);
        let ct = d.cautivos.to_string();
        t(&ct, 470.0 - ancho(&ct, 22.0) / 2.0, 124.0, 22.0, CREAM);
        // ---- grupo
        for (i, (n, vida, col)) in d.grupo.iter().enumerate() {
            let y = 194.0 + i as f32 * 62.0;
            panel(24.0, y, 266.0, 52.0);
            draw_circle(52.0 * u, (y + 26.0) * u, 18.0 * u, *col);
            draw_circle_lines(52.0 * u, (y + 26.0) * u, 18.0 * u, 2.0 * u, GOLD);
            t(n, 82.0, y + 6.0, 22.0, CREAM);
            draw_rectangle(82.0 * u, (y + 34.0) * u, 188.0 * u, 8.0 * u, Color::new(0.04, 0.03, 0.04, 0.9));
            draw_rectangle(82.0 * u, (y + 34.0) * u, 188.0 * vida * u, 8.0 * u, Color::new(0.77, 0.21, 0.16, 1.0));
        }
        // ---- letrero de lugar
        if let Some((n, tiempo)) = &self.letrero {
            let a = tiempo.min(1.0);
            let cx = sw / 2.0;
            draw_rectangle(cx - 260.0 * u, 30.0 * u, 520.0 * u, 76.0 * u, Color::new(0.086, 0.078, 0.094, 0.7 * a));
            draw_line(cx - 240.0 * u, 36.0 * u, cx + 240.0 * u, 36.0 * u, 2.0 * u, Color::new(GOLD.r, GOLD.g, GOLD.b, a));
            draw_line(cx - 240.0 * u, 100.0 * u, cx + 240.0 * u, 100.0 * u, 2.0 * u, Color::new(GOLD.r, GOLD.g, GOLD.b, a));
            let up = n.to_uppercase();
            let tw = font::text_width(&up, 40.0 * u / 8.0);
            font::draw_s(&up, cx - tw / 2.0, 48.0 * u, 40.0 * u / 8.0, Color::new(GOLD.r, GOLD.g, GOLD.b, a));
        }
        // ---- minimapa
        let r = 140.0 * u;
        let (mcx, mcy) = (sw - 24.0 * u - r - 10.0 * u, 24.0 * u + r + 10.0 * u);
        draw_circle(mcx, mcy, r + 14.0 * u, Color::new(0.18, 0.16, 0.14, 0.95));
        if let Some(mm) = &self.minimapa {
            draw_texture_ex(mm, mcx - r, mcy - r, WHITE, DrawTextureParams { dest_size: Some(vec2(2.0 * r, 2.0 * r)), ..Default::default() });
        }
        draw_circle_lines(mcx, mcy, r + 4.0 * u, 5.0 * u, GOLD);
        // marcas: objetivo (rombo dorado) y lugares, en el borde si quedan lejos
        let s2 = std::f32::consts::FRAC_1_SQRT_2;
        for &((x, y), objetivo) in d.marcas {
            let (ex, ey) = ((x - d.heroe.0) as f32 / MK, (y - d.heroe.1) as f32 / MK);
            let (mut px, mut py) = ((ex - ey) * s2, (ex + ey) * s2);
            let l = (px * px + py * py).sqrt();
            let lim = MR as f32 - 6.0;
            if l > lim {
                px *= lim / l;
                py *= lim / l;
            }
            let (sx, sy) = (mcx + px * r / MR as f32, mcy + py * r / MR as f32);
            if objetivo {
                draw_poly(sx, sy, 4, 11.0 * u, 0.0, GOLD);
                draw_poly_lines(sx, sy, 4, 11.0 * u, 0.0, 2.0 * u, BLACK);
            } else {
                draw_circle(sx, sy, 5.0 * u, CREAM);
                draw_circle_lines(sx, sy, 5.0 * u, 1.5 * u, BLACK);
            }
        }
        // el héroe: flecha al centro
        draw_triangle(vec2(mcx, mcy - 12.0 * u), vec2(mcx + 9.0 * u, mcy + 9.0 * u), vec2(mcx - 9.0 * u, mcy + 9.0 * u), CREAM);
        // los cuatro rumbos mexicas: oriente rojo, norte negro, poniente blanco, sur azul (norte = −y: arriba a la
        // izquierda de la pantalla en la vista isométrica)
        for (ang, col, l) in [(-135.0f32, Color::new(0.12, 0.12, 0.12, 1.0), "N"), (-45.0, Color::new(0.75, 0.19, 0.14, 1.0), "O"), (45.0, Color::new(0.24, 0.43, 0.78, 1.0), "S"), (135.0, Color::new(0.94, 0.94, 0.92, 1.0), "P")] {
            let a = ang.to_radians();
            let (px, py) = (mcx + a.cos() * (r + 6.0 * u), mcy + a.sin() * (r + 6.0 * u));
            draw_circle(px, py, 15.0 * u, col);
            draw_circle_lines(px, py, 15.0 * u, 3.0 * u, GOLD);
            let tc = if l == "P" { BLACK } else { CREAM };
            font::draw(l, px - font::text_width(l, 20.0 * u / 8.0) / 2.0, py - 9.0 * u, 20.0 * u / 8.0, tc);
        }
        // ---- reloj
        let rx0 = sw / u - 24.0 - 340.0;
        let ry0 = 24.0 + 2.0 * 140.0 + 34.0;
        panel(rx0, ry0, 340.0, 104.0);
        let (acx, acy, ar) = (rx0 + 58.0, ry0 + 82.0, 42.0);
        for k in 0..=20 {
            let a = std::f32::consts::PI * (1.0 + k as f32 / 20.0);
            draw_circle((acx + a.cos() * ar) * u, (acy + a.sin() * ar) * u, 1.6 * u, MUTED);
        }
        draw_line((acx - ar - 6.0) * u, acy * u, (acx + ar + 6.0) * u, acy * u, 2.0 * u, MUTED);
        let dia = ((d.reloj.2 - 6.0) / 12.0).clamp(0.0, 1.0);
        let a = std::f32::consts::PI * (1.0 + dia);
        let (sx, sy) = ((acx + a.cos() * ar) * u, (acy + a.sin() * ar) * u);
        let noche = !(6.0..18.0).contains(&d.reloj.2);
        draw_circle(sx, sy, 10.0 * u, if noche { Color::new(0.85, 0.88, 1.0, 1.0) } else { Color::new(1.0, 0.82, 0.31, 1.0) });
        t(&d.reloj.0, rx0 + 120.0, ry0 + 12.0, 32.0, GOLD);
        t(&d.reloj.1, rx0 + 120.0, ry0 + 50.0, 20.0, CREAM);
        // ---- rastreador
        if let Some((titulo, era, pasos, linea)) = &d.mision {
            let qy = ry0 + 124.0;
            let qx0 = sw / u - 24.0 - 440.0;
            let alto = 72.0 + pasos.len() as f32 * 38.0 + if linea.is_some() { 30.0 } else { 0.0 };
            panel(qx0, qy, 440.0, alto);
            t(titulo, qx0 + 18.0, qy + 12.0, 32.0, GOLD);
            t(era, sw / u - 44.0 - ancho(era, 20.0), qy + 18.0, 20.0, MUTED);
            for (i, (s, hecho)) in pasos.iter().enumerate() {
                let y = qy + 60.0 + i as f32 * 38.0;
                draw_rectangle_lines((qx0 + 18.0) * u, (y + 3.0) * u, 20.0 * u, 20.0 * u, 2.0 * u, GOLD);
                if *hecho {
                    draw_line((qx0 + 21.0) * u, (y + 13.0) * u, (qx0 + 27.0) * u, (y + 20.0) * u, 4.0 * u, JADE);
                    draw_line((qx0 + 27.0) * u, (y + 20.0) * u, (qx0 + 36.0) * u, (y + 5.0) * u, 4.0 * u, JADE);
                }
                t(s, qx0 + 50.0, y, 22.0, if *hecho { MUTED } else { CREAM });
            }
            if let Some(l) = linea {
                t(l, qx0 + 18.0, qy + alto - 34.0, 20.0, GOLD);
            }
        }
        // ---- habilidades
        let n = d.habilidades.len() as f32;
        let (bw, gap) = (92.0, 14.0);
        let total = n * bw + (n - 1.0) * gap;
        let x0 = sw / u / 2.0 - total / 2.0;
        let y0 = 1080.0 - 24.0 - bw - 30.0;
        panel(x0 - 16.0, y0 - 14.0, total + 32.0, bw + 54.0);
        let raton = crate::rpg::orden::posicion_raton();
        let mut ficha: Option<(&str, f32)> = None;
        for (i, b) in d.habilidades.iter().enumerate() {
            let x = x0 + i as f32 * (bw + gap);
            draw_rectangle(x * u, y0 * u, bw * u, bw * u, Color::new(0.13, 0.12, 0.13, 1.0));
            draw_rectangle_lines(x * u, y0 * u, bw * u, bw * u, 3.0 * u, if b.bloqueada { MUTED } else { GOLD });
            let tw = font::text_width(&b.nombre, 18.0 * u / 8.0);
            let corto: String = if tw > (bw + gap) * u { b.nombre.split_whitespace().next().unwrap_or("").to_string() } else { b.nombre.clone() };
            let tw = font::text_width(&corto, 18.0 * u / 8.0);
            font::draw_s(&corto, (x + bw / 2.0) * u - tw / 2.0, (y0 + bw + 6.0) * u, 18.0 * u / 8.0, CREAM);
            let inicial: String = b.nombre.chars().take(1).collect();
            let iw = font::text_width(&inicial, 48.0 * u / 8.0);
            font::draw_s(&inicial, (x + bw / 2.0) * u - iw / 2.0, (y0 + bw / 2.0 - 22.0) * u, 48.0 * u / 8.0, if b.bloqueada { MUTED } else { JADE });
            if b.recarga > 0.0 {
                draw_rectangle((x + 3.0) * u, (y0 + 3.0 + (bw - 6.0) * (1.0 - b.recarga)) * u, (bw - 6.0) * u, ((bw - 6.0) * b.recarga) * u, Color::new(0.0, 0.0, 0.0, 0.6));
            }
            if b.bloqueada && b.nombre != "—" {
                draw_rectangle((x + 3.0) * u, (y0 + 3.0) * u, (bw - 6.0) * u, (bw - 6.0) * u, Color::new(0.35, 0.05, 0.05, 0.35));
            }
            draw_rectangle((x - 6.0) * u, (y0 - 8.0) * u, 28.0 * u, 28.0 * u, CREAM);
            font::draw(b.tecla, (x + 1.0) * u, (y0 - 6.0) * u, 22.0 * u / 8.0, BLACK);
            if Rect::new(x * u, y0 * u, bw * u, bw * u).contains(raton) {
                ficha = Some((&b.ficha, x));
            }
        }
        // la ficha de la habilidad bajo el mouse
        if let Some((texto, x)) = ficha {
            let lineas: Vec<String> = texto.split('\n').flat_map(|l| font::wrap(l, 30)).collect();
            let alto = 20.0 + lineas.len() as f32 * 28.0;
            let (fx, fy) = (x - 40.0, y0 - 30.0 - alto);
            panel(fx, fy, 420.0, alto);
            for (k, l) in lineas.iter().enumerate() {
                t(l, fx + 14.0, fy + 12.0 + k as f32 * 28.0, 20.0, if k == 0 { GOLD } else { CREAM });
            }
        }
        // ---- avisos del códice
        for (i, (a, tiempo)) in self.avisos.iter().rev().take(2).enumerate() {
            let y = 1080.0 - 150.0 - i as f32 * 92.0;
            let al = tiempo.min(1.0);
            draw_rectangle(24.0 * u, y * u, 496.0 * u, 80.0 * u, Color::new(0.086, 0.078, 0.094, 0.85 * al));
            draw_rectangle_lines(24.0 * u, y * u, 496.0 * u, 80.0 * u, 3.0 * u, Color::new(GOLD.r, GOLD.g, GOLD.b, al));
            t("Códice", 44.0, y + 8.0, 24.0, Color::new(GOLD.r, GOLD.g, GOLD.b, al));
            t(a, 44.0, y + 42.0, 22.0, Color::new(CREAM.r, CREAM.g, CREAM.b, al));
        }
        // ---- etiqueta sobre el personaje cercano
        if let Some((n, accion, p)) = d.etiqueta {
            let tw = font::text_width(n, 26.0 * u / 8.0);
            let (lx, ly) = (p.x, p.y - 30.0 * u);
            draw_rectangle(lx - tw / 2.0 - 14.0 * u, ly - 20.0 * u, tw + 28.0 * u, 40.0 * u, Color::new(0.16, 0.13, 0.14, 0.92));
            draw_rectangle_lines(lx - tw / 2.0 - 14.0 * u, ly - 20.0 * u, tw + 28.0 * u, 40.0 * u, 2.0 * u, GOLD);
            font::draw_s(n, lx - tw / 2.0, ly - 12.0 * u, 26.0 * u / 8.0, GOLD);
            let bx = lx + tw / 2.0 + 34.0 * u;
            // el ratón con el botón derecho marcado (078): la acción es con clic derecho
            draw_rectangle(bx - 11.0 * u, ly - 17.0 * u, 22.0 * u, 34.0 * u, CREAM);
            draw_rectangle(bx, ly - 17.0 * u, 11.0 * u, 13.0 * u, GOLD);
            draw_line(bx, ly - 17.0 * u, bx, ly - 4.0 * u, 2.0 * u, BLACK);
            draw_line(bx - 11.0 * u, ly - 4.0 * u, bx + 11.0 * u, ly - 4.0 * u, 2.0 * u, BLACK);
            draw_rectangle_lines(bx - 11.0 * u, ly - 17.0 * u, 22.0 * u, 34.0 * u, 2.0 * u, BLACK);
            font::draw_s(accion, bx + 24.0 * u, ly - 12.0 * u, 24.0 * u / 8.0, CREAM);
        }
        // ---- mapa completo
        if self.mapa_abierto {
            if let Some(mp) = &self.mapa {
                draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.6));
                let lado = sh * 0.86;
                let (x, y) = (sw / 2.0 - lado / 2.0, sh / 2.0 - lado / 2.0);
                draw_texture_ex(mp, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(lado, lado)), ..Default::default() });
                draw_rectangle_lines(x, y, lado, lado, 5.0 * u, GOLD);
                let k = lado / LADO as f32;
                draw_circle(x + d.heroe.0 as f32 * k, y + d.heroe.1 as f32 * k, 6.0 * u, CREAM);
                for &((mx, my), objetivo) in d.marcas {
                    draw_circle(x + mx as f32 * k, y + my as f32 * k, 5.0 * u, if objetivo { GOLD } else { MUTED });
                }
                t("Mapa del mundo  [M]", x / u + 16.0, y / u + 12.0, 26.0, GOLD);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explored_tiles_are_marked_and_survive_a_save_round_trip() {
        let mut e = Explorado::default();
        assert!(!e.visto(500, 500));
        e.marcar(500, 500, 14);
        assert!(e.visto(500, 500) && e.visto(510, 505) && !e.visto(520, 500));
        e.marcar(100, 900, 5);
        let b = e.a_bytes();
        assert!(b.len() < 4000, "lo explorado se guarda compacto: {} bytes", b.len());
        assert_eq!(Explorado::de_bytes(&b), Some(e.clone()));
        assert_eq!(Explorado::de_bytes(&b[..b.len() - 3]), None, "bytes cortados no se aceptan");
        assert_eq!(Explorado::de_hex(&e.a_hex()), Some(e.clone()), "y en hexadecimal");
        assert!(e.cuantas() > 600);
    }

    #[test]
    fn the_tracker_says_the_distance_and_the_mexican_bearing() {
        // 2.6 casillas por km
        assert_eq!(rastreo((500, 500), (500, 474), "Templo"), "> Templo · 10 km al norte");
        assert_eq!(rastreo((500, 500), (513, 487), "Tepeyac"), "> Tepeyac · 7.1 km al nororiente");
        assert_eq!(rastreo((500, 500), (495, 503), "Coyoacán"), "> Coyoacán · 2.2 km al surponiente");
        assert_eq!(rastreo((500, 500), (497, 500), "Tenoch"), "> Tenoch · a unos pasos al poniente");
        assert_eq!(rastreo((500, 500), (500, 501), "Tenoch"), "> Tenoch · aquí");
        assert_eq!(distancia(2.0), "770 m");
        assert_eq!(rumbo(-1.0, 1.0), "surponiente");
        assert_eq!(rumbo(1.0, 0.0), "oriente");
    }
}
