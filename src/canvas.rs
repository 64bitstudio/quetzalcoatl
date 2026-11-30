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
