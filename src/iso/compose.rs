//! Compositor por profundidad (CPU): junta unidades horneadas y sprites en un cuadro de 960×540, con contornos.
use super::bake::{march, unit_rect, Baked, SUN};
use super::model::Sprite;
use super::{project, Voxels, ZMAX};

/// Identificador del héroe en el compositor (su silueta se ve a través de lo que lo tape).
pub const HERO_ID: u32 = 1;

pub struct Frame {
    pub w: i32,
    pub h: i32,
    pub color: Vec<[u8; 3]>,
    pub key: Vec<f32>,
    /// 0 = mundo; n > 0 = personaje n (para su contorno).
    pub id: Vec<u32>,
}

impl Frame {
    pub fn new(w: i32, h: i32) -> Frame {
        let n = (w * h) as usize;
        Frame { w, h, color: vec![[0; 3]; n], key: vec![f32::NEG_INFINITY; n], id: vec![0; n] }
    }

    pub fn clear(&mut self, bg: [f32; 3]) {
        let c = [(bg[0] * 255.0) as u8, (bg[1] * 255.0) as u8, (bg[2] * 255.0) as u8];
        self.color.fill(c);
        self.key.fill(f32::NEG_INFINITY);
        self.id.fill(0);
    }

    /// Copia una unidad con prueba de profundidad. `cam` es la esquina superior izquierda en pantalla global.
    pub fn blit_unit(&mut self, u: &Baked, cam: (i32, i32)) {
        let (ox, oy) = (u.x0 - cam.0, u.y0 - cam.1);
        let (px0, px1) = ((-ox).max(0), (self.w - ox).min(u.w));
        let (py0, py1) = ((-oy).max(0), (self.h - oy).min(u.h));
        for py in py0..py1 {
            for px in px0..px1 {
                // índices en i32 antes de convertir: `ox` puede ser negativo (unidad cortada a la izquierda)
                let (s, d) = ((py * u.w + px) as usize, ((py + oy) * self.w + px + ox) as usize);
                let k = u.key[s];
                if k > self.key[d] {
                    self.key[d] = k;
                    self.color[d] = u.color[s];
                    self.id[d] = 0;
                }
            }
        }
    }

    /// Dibuja un sprite con los pies en `p` (vóxeles del mundo), con prueba de profundidad, su sombra en el suelo y
    /// la sombra del mundo si está a la sombra del sol.
    pub fn blit_sprite(&mut self, s: &Sprite, p: [f32; 3], cam: (i32, i32), id: u32, w: &dyn Voxels) {
        let (sx, sy) = project(p[0], p[1], p[2]);
        let (fx, fy) = (sx.round() as i32 - cam.0, sy.round() as i32 - cam.1);
        let base = p[0] + p[1] + p[2];
        // sombra de contacto: una elipse oscura en el suelo bajo los pies
        for dy in -5..=5 {
            for dx in -11..=11 {
                let e = (dx as f32 / 11.0).powi(2) + (dy as f32 / 5.0).powi(2);
                let (x, y) = (fx + dx, fy + dy);
                if e > 1.0 || x < 0 || y < 0 || x >= self.w || y >= self.h {
                    continue;
                }
                let d = (y * self.w + x) as usize;
                if self.id[d] == 0 && self.key[d] < base + 3.0 {
                    let k = 1.0 - 0.32 * (1.0 - e);
                    let c = &mut self.color[d];
                    *c = [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k) as u8];
                }
            }
        }
        // ¿a la sombra del mundo? (un rayo al sol desde el pecho)
        let shadowed = march(w, [p[0], p[1], p[2] + 4.0], SUN, 160.0, false, false, ZMAX).is_some();
        let k = if shadowed { 0.66 } else { 1.0 };
        let (ox, oy) = (fx - s.ax, fy - s.ay);
        for py in 0..s.h {
            let y = py + oy;
            if y < 0 || y >= self.h {
                continue;
            }
            for px in 0..s.w {
                let x = px + ox;
                if x < 0 || x >= self.w {
                    continue;
                }
                let si = (py * s.w + px) as usize;
                let lk = s.key[si];
                if lk == f32::NEG_INFINITY {
                    continue;
                }
                let d = (y * self.w + x) as usize;
                let gk = base + lk;
                if gk > self.key[d] {
                    self.key[d] = gk;
                    let c = s.color[si];
                    self.color[d] = [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k) as u8];
                    self.id[d] = id;
                } else if id == HERO_ID && self.id[d] != HERO_ID {
                    // el héroe tapado por un árbol o un edificio: su silueta dorada se trasluce (D7)
                    let c = &mut self.color[d];
                    *c = [((c[0] as u32 * 5 + 255 * 3) / 8) as u8, ((c[1] as u32 * 5 + 214 * 3) / 8) as u8, ((c[2] as u32 * 5 + 90 * 3) / 8) as u8];
                }
            }
        }
    }

    /// Anillo de selección dorado en el suelo alrededor de `p`.
    pub fn ring(&mut self, p: [f32; 3], cam: (i32, i32)) {
        let (sx, sy) = project(p[0], p[1], p[2]);
        let (fx, fy) = (sx.round() as i32 - cam.0, sy.round() as i32 - cam.1);
        let base = p[0] + p[1] + p[2];
        for dy in -12..=12 {
            for dx in -24..=24 {
                let e = ((dx as f32 / 23.0).powi(2) + (dy as f32 / 11.5).powi(2)).sqrt();
                let (x, y) = (fx + dx, fy + dy);
                if !(0.82..=1.0).contains(&e) || x < 0 || y < 0 || x >= self.w || y >= self.h {
                    continue;
                }
                let d = (y * self.w + x) as usize;
                if self.id[d] == 0 && self.key[d] < base + 4.0 {
                    self.color[d] = [255, 219, 89];
                }
            }
        }
    }

    /// Contornos (cambios fuertes de profundidad y borde de los personajes), viñeta y salida RGBA.
    pub fn post(&self, out: &mut [u8]) {
        self.post_luz(out, 1.0, &[]);
    }

    /// Como [`post`], con la luz del día (`sol`: 1 a mediodía, ~0.3 de noche, 069) y luces de fuego: posición en
    /// pantalla, radio en píxeles y color.
    pub fn post_luz(&self, out: &mut [u8], sol: f32, luces: &[(f32, f32, f32, [f32; 3])]) {
        let (w, h) = (self.w, self.h);
        let t = ((sol - 0.3) / 0.7).clamp(0.0, 1.0);
        // de noche el cielo es azul y frío
        let amb = [0.30 + 0.70 * t, 0.36 + 0.64 * t, 0.62 + 0.38 * t];
        let noche = 1.0 - t;
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                let me = self.key[i];
                let mut k = 1.0f32;
                let mut char_edge = false;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (qx, qy) = (x + dx, y + dy);
                    if qx < 0 || qy < 0 || qx >= w || qy >= h {
                        continue;
                    }
                    let q = (qy * w + qx) as usize;
                    if me - self.key[q] > 15.0 {
                        k = 0.72;
                    }
                    if self.id[i] > 0 && self.id[q] != self.id[i] && (self.id[q] == 0 || self.key[q] < me - 1.8) {
                        char_edge = true;
                    }
                }
                if char_edge {
                    k = 0.42;
                }
                let (fx, fy) = (x as f32 / w as f32 - 0.5, y as f32 / h as f32 - 0.5);
                k *= 1.0 - (fx * fx + fy * fy) * 0.35;
                let mut l = amb;
                if noche > 0.0 {
                    for &(lx, ly, r, col) in luces {
                        let (dx, dy) = (x as f32 - lx, (y as f32 - ly) * 2.0);
                        let d2 = dx * dx + dy * dy;
                        if d2 < r * r {
                            let a = (1.0 - d2.sqrt() / r).powi(2) * noche * 1.5;
                            for c in 0..3 {
                                l[c] += col[c] * a;
                            }
                        }
                    }
                }
                let c = self.color[i];
                let o = i * 4;
                out[o] = (c[0] as f32 * k * l[0].min(1.25)).min(255.0) as u8;
                out[o + 1] = (c[1] as f32 * k * l[1].min(1.25)).min(255.0) as u8;
                out[o + 2] = (c[2] as f32 * k * l[2].min(1.25)).min(255.0) as u8;
                out[o + 3] = 255;
            }
        }
    }
}

/// Unidades cuyo rectángulo (hasta la altura máxima) toca la pantalla, buscadas alrededor de la unidad `near` en un
/// mundo de `n` unidades de lado.
pub fn visible_units(cam: (i32, i32), w: i32, h: i32, near: (i32, i32), n: i32) -> Vec<(i32, i32)> {
    let mut out = vec![];
    let r = 10;
    for uy in (near.1 - r).max(0)..(near.1 + r + 1).min(n) {
        for ux in (near.0 - r).max(0)..(near.0 + r + 1).min(n) {
            let (x, y, uw, uh) = unit_rect(ux, uy, ZMAX);
            if x < cam.0 + w && x + uw > cam.0 && y < cam.1 + h && y + uh > cam.1 {
                out.push((ux, uy));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::bake::bake_unit;
    use super::super::mat::*;
    use super::super::model::Sprite;
    use super::super::{Voxels, UNIT};
    use super::*;

    /// Mundo mínimo: suelo de pasto y un muro de piedra.
    struct Muro;
    impl Voxels for Muro {
        fn get(&self, x: i32, y: i32, z: i32) -> u8 {
            if !(0..2 * UNIT).contains(&x) || !(0..2 * UNIT).contains(&y) {
                return AIR;
            }
            if z < 8 {
                return if z == 7 { GRASS } else { DIRT };
            }
            // muro de 4 de grueso en y = 40..44, x = 10..54, alto 24
            if (40..44).contains(&y) && (10..54).contains(&x) && z < 32 {
                return STONE;
            }
            AIR
        }
        fn to_land(&self, _: i32, _: i32) -> i32 {
            99
        }
    }

    #[test]
    fn baking_the_same_unit_twice_gives_the_same_image() {
        let a = bake_unit(&Muro, 0, 0);
        let b = bake_unit(&Muro, 0, 0);
        assert_eq!(a.digest(), b.digest());
        assert!(a.key.iter().any(|k| k.is_finite()), "la unidad dibuja algo");
    }

    fn marker() -> Sprite {
        // un sprite de 4×8 px de color puro, con profundidad local 0
        Sprite { w: 4, h: 8, ax: 2, ay: 8, color: vec![[255, 0, 255]; 32], key: vec![0.0; 32] }
    }

    fn magenta_at(f: &Frame, p: [f32; 3], cam: (i32, i32)) -> bool {
        let (sx, sy) = project(p[0], p[1], p[2]);
        let (x, y) = (sx.round() as i32 - cam.0, sy.round() as i32 - cam.1 - 4);
        f.color[(y * f.w + x) as usize] == [255, 0, 255]
    }

    #[test]
    fn a_unit_cut_by_the_left_and_top_edges_is_copied_without_overflow() {
        let u = bake_unit(&Muro, 0, 0);
        let mut f = Frame::new(200, 150);
        // la cámara empieza a media unidad: ox y oy son negativos
        let cam = (u.x0 + u.w / 2, u.y0 + u.h / 2);
        f.clear([0.0, 0.0, 0.0]);
        f.blit_unit(&u, cam);
        assert!(f.key.iter().any(|k| k.is_finite()));
        // y con la unidad saliendo por la derecha y abajo
        let cam = (u.x0 - 150, u.y0 - 120);
        f.blit_unit(&u, cam);
    }

    #[test]
    fn a_wall_hides_a_sprite_behind_it_and_not_one_in_front() {
        let u = bake_unit(&Muro, 0, 0);
        let mut f = Frame::new(600, 500);
        let (sx, sy) = project(32.0, 42.0, 8.0);
        let cam = (sx as i32 - 300, sy as i32 - 300);
        // detrás del muro (y menor = más lejos) y delante (y mayor = más cerca)
        let behind = [32.0, 36.0, 8.0];
        let front = [32.0, 48.0, 8.0];
        f.clear([0.0, 0.0, 0.0]);
        f.blit_unit(&u, cam);
        f.blit_sprite(&marker(), behind, cam, 1, &Muro);
        assert!(!magenta_at(&f, behind, cam), "el muro tapa al de atrás");
        // el héroe tapado deja ver su silueta (el muro se tiñe), sin dibujarse encima
        let antes = f.color.clone();
        f.blit_sprite(&marker(), behind, cam, HERO_ID, &Muro);
        assert!(!magenta_at(&f, behind, cam));
        assert_ne!(antes, f.color, "la silueta del héroe tiñe lo que lo tapa");
        f.clear([0.0, 0.0, 0.0]);
        f.blit_unit(&u, cam);
        f.blit_sprite(&marker(), front, cam, 1, &Muro);
        assert!(magenta_at(&f, front, cam), "el de adelante se ve");
    }
}
