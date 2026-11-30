//! Mini rasterizador de pixel art: figuras con sombreado volumétrico (luz arriba-izquierda),
//! rampas de color con desplazamiento de tono, dithering Bayer, contornos selectivos y
//! conversión a textura. Todo el arte del juego se "esculpe" con estas primitivas.

use macroquad::prelude::*;

use crate::art::hex;

pub const CLEAR: Color = Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };

/// Rampa de 4 tonos: [oscuro, sombra, medio, luz].
#[derive(Clone, Copy, Debug)]
pub struct Ramp(pub [Color; 4]);

impl Ramp {
    /// Genera la rampa a partir de un color base, con sombras frías y luces cálidas.
    pub fn of(base: u32) -> Ramp {
        let b = hex(base);
        let dark = Color::new(b.r * 0.42 + 0.03, b.g * 0.38 + 0.02, b.b * 0.52 + 0.08, 1.0);
        let shadow = Color::new(b.r * 0.7 + 0.02, b.g * 0.68 + 0.01, b.b * 0.76 + 0.05, 1.0);
        let light = Color::new(
            (b.r + (1.0 - b.r) * 0.38 + 0.03).min(1.0),
            (b.g + (1.0 - b.g) * 0.33 + 0.02).min(1.0),
            (b.b + (1.0 - b.b) * 0.18).min(1.0),
            1.0,
        );
        Ramp([dark, shadow, b, light])
    }
    pub fn hex4(d: u32, s: u32, m: u32, l: u32) -> Ramp {
        Ramp([hex(d), hex(s), hex(m), hex(l)])
    }
    pub fn dim(&self, k: f32) -> Ramp {
        let f = |c: Color| Color::new(c.r * k, c.g * k, c.b * (k * 0.9 + 0.1), c.a);
        Ramp([f(self.0[0]), f(self.0[1]), f(self.0[2]), f(self.0[3])])
    }
    pub fn d(&self) -> Color {
        self.0[0]
    }
    pub fn s(&self) -> Color {
        self.0[1]
    }
    pub fn m(&self) -> Color {
        self.0[2]
    }
    pub fn l(&self) -> Color {
        self.0[3]
    }
}

const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

pub fn bayer(x: i32, y: i32) -> f32 {
    BAYER[(y & 3) as usize][(x & 3) as usize] as f32 / 16.0 - 0.47
}

fn light_dir() -> Vec3 {
    vec3(-0.5, -0.68, 0.53).normalize()
}

/// Elige el tono de la rampa según la normal de la superficie.
pub fn shade(r: &Ramp, n: Vec3, x: i32, y: i32) -> Color {
    let i = n.dot(light_dir()) + bayer(x, y) * 0.16;
    r.0[if i > 0.8 {
        3
    } else if i > 0.28 {
        2
    } else if i > -0.18 {
        1
    } else {
        0
    }]
}

pub fn darken(c: Color) -> Color {
    Color::new(c.r * 0.28 + 0.03, c.g * 0.22 + 0.02, c.b * 0.32 + 0.07, 1.0)
}

pub fn dir(a: f32) -> Vec2 {
    // a = 0 apunta abajo, +PI/2 al frente (derecha), PI arriba
    vec2(a.sin(), a.cos())
}

pub fn polar(theta: f32) -> Vec2 {
    // ángulo de pantalla: 0 = derecha, -PI/2 = arriba
    vec2(theta.cos(), theta.sin())
}

#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub data: Vec<Color>,
    pub wrap_x: bool,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        Canvas { w, h, data: vec![CLEAR; (w * h) as usize], wrap_x: false }
    }
    pub fn wrapped(w: i32, h: i32) -> Canvas {
        Canvas { wrap_x: true, ..Canvas::new(w, h) }
    }
    #[inline]
    fn idx(&self, x: i32, y: i32) -> Option<usize> {
        let x = if self.wrap_x { x.rem_euclid(self.w) } else { x };
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            None
        } else {
            Some((y * self.w + x) as usize)
        }
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Color {
        self.idx(x, y).map(|i| self.data[i]).unwrap_or(CLEAR)
    }
    #[inline]
    pub fn opaque(&self, x: i32, y: i32) -> bool {
        self.get(x, y).a > 0.5
    }
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: Color) {
        if c.a <= 0.0 {
            return;
        }
        if let Some(i) = self.idx(x, y) {
            if c.a >= 0.999 {
                self.data[i] = c;
            } else {
                let d = self.data[i];
                let a = c.a + d.a * (1.0 - c.a);
                if a > 0.0 {
                    self.data[i] = Color::new(
                        (c.r * c.a + d.r * d.a * (1.0 - c.a)) / a,
                        (c.g * c.a + d.g * d.a * (1.0 - c.a)) / a,
                        (c.b * c.a + d.b * d.a * (1.0 - c.a)) / a,
                        a,
                    );
                }
            }
        }
    }
    /// Pinta solo donde ya hay color (para patrones y detalles "dentro" de una forma).
    pub fn set_on(&mut self, x: i32, y: i32, c: Color) {
        if self.opaque(x, y) {
            self.set(x, y, c);
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }
    pub fn fp(&mut self, p: Vec2, c: Color) {
        self.set(p.x.floor() as i32, p.y.floor() as i32, c);
    }
    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Color) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, c);
                }
            }
        }
    }
    pub fn ellipse_shaded(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, r: &Ramp) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let dx = (x as f32 + 0.5 - cx) / rx;
                let dy = (y as f32 + 0.5 - cy) / ry;
                let d2 = dx * dx + dy * dy;
                if d2 <= 1.0 {
                    let n = vec3(dx, dy, (1.0 - d2).sqrt());
                    self.set(x, y, shade(r, n, x, y));
                }
            }
        }
    }
    /// Segmento grueso con radio variable (extremidades, plumas, ramas) con sombreado cilíndrico.
    pub fn taper(&mut self, a: Vec2, b: Vec2, r0: f32, r1: f32, r: &Ramp) {
        let ab = b - a;
        let len2 = ab.length_squared().max(0.0001);
        let rm = r0.max(r1);
        let x0 = (a.x.min(b.x) - rm).floor() as i32;
        let x1 = (a.x.max(b.x) + rm).ceil() as i32;
        let y0 = (a.y.min(b.y) - rm).floor() as i32;
        let y1 = (a.y.max(b.y) + rm).ceil() as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
                let rad = r0 + (r1 - r0) * t;
                let d = p - (a + ab * t);
                let dl = d.length();
                if dl <= rad {
                    let n2 = d / rad.max(0.01);
                    let n = vec3(n2.x, n2.y, (1.0 - n2.length_squared()).max(0.0).sqrt());
                    self.set(x, y, shade(r, n, x, y));
                }
            }
        }
    }
    pub fn capsule(&mut self, a: Vec2, b: Vec2, rad: f32, r: &Ramp) {
        self.taper(a, b, rad, rad, r);
    }
    pub fn line(&mut self, a: Vec2, b: Vec2, c: Color) {
        let d = b - a;
        let n = d.x.abs().max(d.y.abs()).ceil().max(1.0) as i32;
        for i in 0..=n {
            let p = a + d * (i as f32 / n as f32);
            self.fp(p, c);
        }
    }
    pub fn line_on(&mut self, a: Vec2, b: Vec2, c: Color) {
        let d = b - a;
        let n = d.x.abs().max(d.y.abs()).ceil().max(1.0) as i32;
        for i in 0..=n {
            let p = a + d * (i as f32 / n as f32);
            self.set_on(p.x.floor() as i32, p.y.floor() as i32, c);
        }
    }
    /// Relleno de polígono (scanline, par-impar).
    pub fn poly(&mut self, pts: &[Vec2], c: Color) {
        self.poly_with(pts, |_, _| c);
    }
    pub fn poly_with(&mut self, pts: &[Vec2], mut f: impl FnMut(i32, i32) -> Color) {
        if pts.len() < 3 {
            return;
        }
        let y0 = pts.iter().map(|p| p.y).fold(f32::MAX, f32::min).floor() as i32;
        let y1 = pts.iter().map(|p| p.y).fold(f32::MIN, f32::max).ceil() as i32;
        let mut xs: Vec<f32> = Vec::with_capacity(8);
        for y in y0..=y1 {
            let fy = y as f32 + 0.5;
            xs.clear();
            for i in 0..pts.len() {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                if (a.y <= fy && b.y > fy) || (b.y <= fy && a.y > fy) {
                    xs.push(a.x + (fy - a.y) / (b.y - a.y) * (b.x - a.x));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for pair in xs.chunks(2) {
                if pair.len() == 2 {
                    for x in (pair[0] - 0.5).ceil() as i32..=(pair[1] - 0.5).floor() as i32 {
                        let c = f(x, y);
                        self.set(x, y, c);
                    }
                }
            }
        }
    }
    /// Recolorea la forma existente con bisel: bordes arriba/izquierda claros, abajo/derecha oscuros.
    pub fn bevel(&mut self, r: &Ramp) {
        let src = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                if !src.opaque(x, y) {
                    continue;
                }
                let up = !src.opaque(x, y - 1);
                let left = !src.opaque(x - 1, y);
                let down = !src.opaque(x, y + 1);
                let right = !src.opaque(x + 1, y);
                let down2 = !src.opaque(x, y + 2);
                let c = if down || right {
                    r.d()
                } else if up || left {
                    r.l()
                } else if down2 || !src.opaque(x + 2, y) {
                    r.s()
                } else {
                    r.m()
                };
                self.data[(y * self.w + x) as usize] = c;
            }
        }
    }
    /// Recolorea cada píxel opaco con una función.
    pub fn recolor(&mut self, mut f: impl FnMut(i32, i32, Color) -> Color) {
        for y in 0..self.h {
            for x in 0..self.w {
                let i = (y * self.w + x) as usize;
                if self.data[i].a > 0.5 {
                    self.data[i] = f(x, y, self.data[i]);
                }
            }
        }
    }
    /// Contorno selectivo de 1 px: cada borde toma una versión oscura del color vecino.
    pub fn outline(&mut self) {
        let src = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                if src.opaque(x, y) {
                    continue;
                }
                for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    if src.opaque(x + dx, y + dy) {
                        let c = darken(src.get(x + dx, y + dy));
                        self.data[(y * self.w + x) as usize] = c;
                        break;
                    }
                }
            }
        }
    }
    /// Copia otra capa encima. Con `contour`, oscurece lo que queda justo fuera de la capa
    /// (separa visualmente partes superpuestas, p. ej. un brazo sobre el torso).
    pub fn blit(&mut self, o: &Canvas, ox: i32, oy: i32, contour: bool) {
        if contour {
            for y in -1..=o.h {
                for x in -1..=o.w {
                    if o.opaque(x, y) {
                        continue;
                    }
                    let near = [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(dx, dy)| o.opaque(x + dx, y + dy));
                    if near && self.opaque(x + ox, y + oy) {
                        let c = self.get(x + ox, y + oy);
                        self.set(x + ox, y + oy, Color::new(c.r * 0.45, c.g * 0.4, c.b * 0.5 + 0.03, 1.0));
                    }
                }
            }
        }
        for y in 0..o.h {
            for x in 0..o.w {
                let c = o.data[(y * o.w + x) as usize];
                if c.a > 0.0 {
                    self.set(x + ox, y + oy, c);
                }
            }
        }
    }
    pub fn silhouette(&self, c: Color) -> Canvas {
        let mut s = self.clone();
        for p in s.data.iter_mut() {
            if p.a > 0.5 {
                *p = c;
            } else {
                *p = CLEAR;
            }
        }
        s
    }
    pub fn to_texture(&self) -> Texture2D {
        let mut bytes = Vec::with_capacity((self.w * self.h * 4) as usize);
        for c in &self.data {
            bytes.extend_from_slice(&[
                (c.r.clamp(0.0, 1.0) * 255.0) as u8,
                (c.g.clamp(0.0, 1.0) * 255.0) as u8,
                (c.b.clamp(0.0, 1.0) * 255.0) as u8,
                (c.a.clamp(0.0, 1.0) * 255.0) as u8,
            ]);
        }
        let img = Image { bytes, width: self.w as u16, height: self.h as u16 };
        let t = Texture2D::from_image(&img);
        t.set_filter(FilterMode::Nearest);
        t
    }
}

/// Un sprite listo para dibujar: textura normal + silueta blanca (destello de golpe) y su ancla.
pub struct Spr {
    pub tex: Texture2D,
    pub flash: Texture2D,
    pub w: f32,
    pub h: f32,
    pub ax: f32,
    pub ay: f32,
}

impl Spr {
    pub fn new(cv: &Canvas, ax: f32, ay: f32) -> Spr {
        Spr {
            tex: cv.to_texture(),
            flash: cv.silhouette(WHITE).to_texture(),
            w: cv.w as f32,
            h: cv.h as f32,
            ax,
            ay,
        }
    }
    /// Dibuja con el ancla en (x, y). `scale` = unidades de mundo por píxel nativo (0.5 en el mundo).
    pub fn draw(&self, x: f32, y: f32, flip: bool, scale: f32, tint: Color, flash: bool) {
        let dx = if flip { x - (self.w - self.ax) * scale } else { x - self.ax * scale };
        let dy = y - self.ay * scale;
        let snap = |v: f32| (v / scale).round() * scale;
        draw_texture_ex(
            if flash { &self.flash } else { &self.tex },
            snap(dx),
            snap(dy),
            tint,
            DrawTextureParams { dest_size: Some(vec2(self.w * scale, self.h * scale)), flip_x: flip, ..Default::default() },
        );
    }
    /// Como `draw_rot`, pero puede voltear en horizontal (caída del jugador, ticket 022).
    pub fn draw_rot_flip(&self, x: f32, y: f32, rot: f32, scale: f32, tint: Color, flip: bool) {
        let (w, h) = (self.w * scale, self.h * scale);
        let ax = if flip { self.w - self.ax } else { self.ax };
        draw_texture_ex(
            &self.tex,
            x - ax * scale,
            y - self.ay * scale,
            tint,
            DrawTextureParams { dest_size: Some(vec2(w, h)), rotation: rot, pivot: Some(vec2(x, y)), flip_x: flip, ..Default::default() },
        );
    }
    pub fn draw_rot(&self, x: f32, y: f32, rot: f32, scale: f32, tint: Color) {
        let w = self.w * scale;
        let h = self.h * scale;
        draw_texture_ex(
            &self.tex,
            x - self.ax * scale,
            y - self.ay * scale,
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                rotation: rot,
                pivot: Some(vec2(x, y)),
                ..Default::default()
            },
        );
    }
}

// ---------------------------------------------------------------- kit de estilo (ticket 017)
// Lo consumen los tickets 018–024 (escenarios, protagonista, enemigos y jefes); mientras se migra
// el arte, parte del kit aún no tiene llamadas fuera de sus pruebas.

/// Luminancia perceptual (0..1).
pub fn luma(c: Color) -> f32 {
    0.299 * c.r + 0.587 * c.g + 0.114 * c.b
}

/// Rampa de 6 tonos del rediseño (D3 de `docs/definiciones/rediseno-visual.md`):
/// [contorno, oscuro, sombra, medio, luz, brillo]. Las sombras se enfrían hacia el azul-violeta y
/// las luces se calientan hacia el amarillo, como en el pixel art de 16 bits.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct Ramp6(pub [Color; 6]);

#[allow(dead_code)]
impl Ramp6 {
    pub fn of(base: u32) -> Ramp6 {
        let b = hex(base);
        // (factor de valor, desplazamiento frío/cálido): negativo enfría, positivo calienta
        let steps: [(f32, f32); 6] = [(0.22, -0.10), (0.45, -0.07), (0.72, -0.035), (1.0, 0.0), (1.22, 0.05), (1.5, 0.09)];
        let mk = |(k, t): (f32, f32)| {
            // por encima del medio se aclara hacia un blanco cálido (más rojo y verde que azul)
            let lift = if k > 1.0 { k - 1.0 } else { 0.0 };
            let ch = |v: f32, w: f32, warm: f32| (v * k.min(1.0) + (1.0 - v) * lift * w + warm).clamp(0.0, 1.0);
            Color::new(ch(b.r, 0.75, t * 0.9), ch(b.g, 0.6, t * 0.45), ch(b.b, 0.3, -t * 1.1), 1.0)
        };
        Ramp6(steps.map(mk))
    }
    pub fn hex6(c: [u32; 6]) -> Ramp6 {
        Ramp6(c.map(hex))
    }
    /// Los 4 tonos centrales como rampa clásica (para las primitivas existentes).
    pub fn ramp4(&self) -> Ramp {
        Ramp([self.0[1], self.0[2], self.0[3], self.0[4]])
    }
    pub fn outline(&self) -> Color {
        self.0[0]
    }
    pub fn glint(&self) -> Color {
        self.0[5]
    }
}

/// Elige uno de los 6 tonos según la normal, con brillo especular en las caras más iluminadas.
#[allow(dead_code)]
pub fn shade6(r: &Ramp6, n: Vec3, x: i32, y: i32) -> Color {
    let i = n.dot(light_dir()) + bayer(x, y) * 0.16;
    r.0[if i > 0.93 {
        5
    } else if i > 0.62 {
        4
    } else if i > 0.22 {
        3
    } else if i > -0.2 {
        2
    } else {
        1
    }]
}

impl Canvas {
    /// Contorno con luz: los bordes de abajo y la derecha (lado de la sombra, la luz viene de arriba a
    /// la izquierda) son casi negros; los de arriba y la izquierda conservan algo del color.
    pub fn outline_lit(&mut self) {
        let src = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                if src.opaque(x, y) {
                    continue;
                }
                // vecino opaco y de qué lado está la figura
                let hit = [(0, -1, true), (-1, 0, true), (0, 1, false), (1, 0, false)].into_iter().find(|&(dx, dy, _)| src.opaque(x + dx, y + dy));
                if let Some((dx, dy, shadow_side)) = hit {
                    let n = src.get(x + dx, y + dy);
                    let d = darken(n);
                    let c = if shadow_side { Color::new(d.r * 0.55, d.g * 0.55, d.b * 0.7, 1.0) } else { Color::new(d.r * 1.25 + 0.03, d.g * 1.2 + 0.02, d.b * 1.15 + 0.03, 1.0) };
                    self.data[(y * self.w + x) as usize] = c;
                }
            }
        }
    }
    /// Brillo de borde (luz de contorno): los píxeles opacos con el exterior hacia `side`
    /// (p. ej. `vec2(1.0, 0.0)`, la derecha) se mezclan hacia `c`. Da volumen y separa del fondo.
    pub fn rim(&mut self, side: Vec2, c: Color, amount: f32) {
        let src = self.clone();
        let (dx, dy) = (side.x.signum() as i32, side.y.signum() as i32);
        for y in 0..self.h {
            for x in 0..self.w {
                if src.opaque(x, y) && !src.opaque(x + dx, y + dy) {
                    let o = src.get(x, y);
                    self.data[(y * self.w + x) as usize] = crate::art::mix(o, c, amount);
                }
            }
        }
    }
    #[allow(dead_code)]
    /// Textura de material sobre lo ya pintado: ruido fractal que sube o baja un tono de la rampa.
    /// `kind`: 0 roca (grumos), 1 hueso (vetas horizontales), 2 obsidiana (facetas con brillo).
    pub fn grain(&mut self, r: &Ramp6, kind: u8, seed: i32) {
        let w = self.w.max(1);
        self.recolor(|x, y, c| {
            let n = match kind {
                1 => crate::scenery::fbm(x as f32 / 9.0, y as f32 / 2.5, seed, (w / 9).max(1)),
                2 => {
                    let f = crate::scenery::fbm(x as f32 / 5.0, y as f32 / 5.0, seed, (w / 5).max(1));
                    if (f * 7.0).fract() < 0.12 { 0.95 } else { f }
                }
                _ => crate::scenery::fbm(x as f32 / 4.0, y as f32 / 4.0, seed, (w / 4).max(1)),
            } + bayer(x, y) * 0.12;
            // índice del tono más parecido al color actual
            let i = (0..6).min_by(|&a, &b| {
                let da = (luma(r.0[a]) - luma(c)).abs();
                let db = (luma(r.0[b]) - luma(c)).abs();
                da.total_cmp(&db)
            }).unwrap_or(3);
            let j = if n > 0.68 { (i + 1).min(5) } else if n < 0.3 { i.saturating_sub(1).max(1) } else { i };
            r.0[j]
        });
    }
}

#[cfg(test)]
mod kit_tests {
    use super::*;

    #[test]
    fn ramp6_goes_from_dark_to_bright_with_cool_shadows_and_warm_lights() {
        for base in [0x3ec9a0, 0xb8322e, 0xe8b430, 0x8a7a5a, 0x5a3a8a, 0x2a4a8a, 0xd8c8a0] {
            let r = Ramp6::of(base);
            for k in 0..5 {
                assert!(luma(r.0[k]) < luma(r.0[k + 1]), "{base:06x}: tono {k} no es más oscuro que {}", k + 1);
            }
            // sombra fría: más azul relativo que el medio; luz cálida: más rojo relativo que el medio
            // cuánto tira a amarillo frente a azul, independiente del brillo
            let warmth = |c: Color| ((c.r + c.g) / 2.0 - c.b) / (c.r + c.g + c.b).max(1e-3);
            assert!(warmth(r.0[1]) < warmth(r.0[3]) + 1e-3, "{base:06x}: la sombra no es fría");
            assert!(warmth(r.0[4]) > warmth(r.0[3]) - 1e-3, "{base:06x}: la luz no es cálida");
        }
    }

    #[test]
    fn lit_outline_wraps_the_shape_darker_on_the_shadow_side() {
        let mut cv = Canvas::new(10, 10);
        cv.rect(3, 3, 4, 4, hex(0x3ec9a0));
        cv.outline_lit();
        // todo píxel transparente que toca la figura recibe contorno
        for (x, y) in [(2, 4), (7, 4), (4, 2), (4, 7)] {
            assert!(cv.opaque(x, y), "falta contorno en ({x},{y})");
        }
        // abajo/derecha más oscuro que arriba/izquierda
        assert!(luma(cv.get(4, 7)) < luma(cv.get(4, 2)));
        assert!(luma(cv.get(7, 4)) < luma(cv.get(2, 4)));
        // las esquinas diagonales siguen vacías (contorno limpio de 4 vecinos)
        assert!(!cv.opaque(2, 2));
    }

    #[test]
    fn rim_light_only_touches_the_exposed_edge() {
        let mut cv = Canvas::new(8, 8);
        cv.rect(2, 2, 4, 4, hex(0x404040));
        cv.rim(vec2(1.0, 0.0), WHITE, 0.5);
        assert!(luma(cv.get(5, 3)) > luma(cv.get(4, 3)), "el borde derecho se aclara");
        assert_eq!(cv.get(2, 3), hex(0x404040), "el borde izquierdo no cambia");
    }
}
