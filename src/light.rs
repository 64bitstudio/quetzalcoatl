//! Mapa de luz con color (ticket 017, D5 de `docs/definiciones/rediseno-visual.md`).
//!
//! Cada cuadro se acumulan las luces del mundo (aditivas, de color) en un render target a la mitad de
//! la resolución, que parte de un color "ambiente" por bioma. Después se multiplica sobre la escena
//! al doble (`2 × escena × luz`): un ambiente gris medio (0.5) deja la escena igual, más oscuro la
//! apaga y las luces la pueden aclarar hasta el doble. Sustituye a la textura fija de oscuridad.

use macroquad::prelude::*;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};

use crate::art::{VH, VW};
use crate::canvas::{bayer, Canvas};

/// Ambiente neutro: con él la escena se ve exactamente como sin mapa de luz.
pub const NEUTRAL: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// Centro en coordenadas de mundo.
    pub pos: Vec2,
    pub radius: f32,
    /// Color ya multiplicado por la intensidad (se suma al ambiente).
    pub color: Color,
}

impl Light {
    pub fn new(pos: Vec2, radius: f32, color: Color, intensity: f32) -> Light {
        Light { pos, radius, color: Color::new(color.r * intensity, color.g * intensity, color.b * intensity, 1.0) }
    }
}

/// Caída de la luz en escalones con dithering (estilo pixel art): 1 en el centro, 0 en el radio.
pub fn falloff(d: f32, x: i32, y: i32) -> f32 {
    let t = (1.0 - d).clamp(0.0, 1.0);
    let smooth = t * t * (3.0 - 2.0 * t);
    ((smooth + bayer(x, y) * 0.12) * 5.0).floor().clamp(0.0, 5.0) / 5.0
}

/// Ambiente de cada escena: neutro salvo las Aguas oscuras (nivel 8), donde solo se ve lo que
/// alumbra Quetzalcóatl (antes era la textura `darkness`).
pub fn ambient(depth: u8, dark_level: bool) -> Color {
    // fuera de la partida (prólogo, refugio) depth es 0: neutro
    if dark_level {
        return Color::new(0.035, 0.045, 0.07, 1.0);
    }
    // biomas rediseñados: un poco más oscuros y con tinte, para que sus luces resalten (tickets 019–021)
    match depth {
        1 => Color::new(0.44, 0.47, 0.5, 1.0),
        2 => Color::new(0.47, 0.42, 0.4, 1.0),
        3 => Color::new(0.38, 0.37, 0.46, 1.0),
        4 => Color::new(0.44, 0.46, 0.56, 1.0),
        5 => Color::new(0.5, 0.42, 0.44, 1.0),
        6 => Color::new(0.42, 0.45, 0.5, 1.0),
        7 => Color::new(0.5, 0.4, 0.4, 1.0),
        9 => Color::new(0.42, 0.47, 0.45, 1.0),
        _ => Color::new(NEUTRAL, NEUTRAL, NEUTRAL, 1.0),
    }
}

/// Valor final de un píxel tras multiplicar la escena por la luz (el mismo cálculo que hace la GPU).
#[cfg(test)]
pub fn apply(scene: Color, light: Color) -> Color {
    Color::new((2.0 * scene.r * light.r).min(1.0), (2.0 * scene.g * light.g).min(1.0), (2.0 * scene.b * light.b).min(1.0), scene.a)
}

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

const FRAGMENT: &str = r#"#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}
"#;

fn material(blend: BlendState) -> Material {
    load_material(
        ShaderSource::Glsl { vertex: VERTEX, fragment: FRAGMENT },
        MaterialParams { pipeline_params: PipelineParams { color_blend: Some(blend), ..Default::default() }, ..Default::default() },
    )
    .expect("shader del mapa de luz")
}

pub struct LightMap {
    rt: RenderTarget,
    add: Material,
    mul: Material,
    blob: Texture2D,
    pub lights: Vec<Light>,
}

impl LightMap {
    pub fn new() -> LightMap {
        let rt = render_target(VW as u32, VH as u32);
        rt.texture.set_filter(FilterMode::Nearest);
        // mancha de luz en escalones, blanca: el color lo pone cada luz
        let n = 64;
        let mut cv = Canvas::new(n, n);
        for y in 0..n {
            for x in 0..n {
                let d = (vec2(x as f32 + 0.5, y as f32 + 0.5) - vec2(n as f32 / 2.0, n as f32 / 2.0)).length() / (n as f32 / 2.0);
                let v = falloff(d, x, y);
                cv.set(x, y, Color::new(v, v, v, 1.0));
            }
        }
        let blob = cv.to_texture();
        blob.set_filter(FilterMode::Nearest);
        LightMap {
            rt,
            add: material(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::One)),
            mul: material(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::DestinationColor), BlendFactor::Value(BlendValue::SourceColor))),
            blob,
            lights: Vec::new(),
        }
    }

    /// Acumula las luces vistas desde la cámara `cam` (esquina superior izquierda del mundo visible).
    pub fn render(&self, cam: Vec2, ambient: Color) {
        let mut c = Camera2D::from_display_rect(Rect::new(cam.x, cam.y, VW, VH));
        c.render_target = Some(self.rt.clone());
        set_camera(&c);
        clear_background(ambient);
        gl_use_material(&self.add);
        for l in &self.lights {
            let r = l.radius;
            if l.pos.x + r < cam.x || l.pos.x - r > cam.x + VW || l.pos.y + r < cam.y || l.pos.y - r > cam.y + VH {
                continue;
            }
            draw_texture_ex(&self.blob, l.pos.x - r, l.pos.y - r, l.color, DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
        }
        gl_use_default_material();
    }

    /// Multiplica el mapa sobre lo que ya está en el render target de la escena (cámara de pantalla
    /// activa, coordenadas 0..VW × 0..VH).
    pub fn composite(&self) {
        gl_use_material(&self.mul);
        // los render targets quedan invertidos en vertical al leerlos como textura
        draw_texture_ex(&self.rt.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(VW, VH)), flip_y: true, ..Default::default() });
        gl_use_default_material();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_ambient_leaves_the_scene_untouched() {
        let amb = ambient(0, false);
        for c in [Color::new(0.2, 0.5, 0.9, 1.0), Color::new(1.0, 0.0, 0.3, 1.0)] {
            let out = apply(c, amb);
            assert!((out.r - c.r).abs() < 1e-5 && (out.g - c.g).abs() < 1e-5 && (out.b - c.b).abs() < 1e-5);
        }
        // los biomas rediseñados oscurecen un poco, sin apagar
        for d in 1..=9 {
            let a = ambient(d, false);
            assert!(a.r >= 0.35 && a.r <= NEUTRAL && a.b >= 0.35, "nivel {d} demasiado oscuro: {a:?}");
        }
        // las Aguas oscuras apagan casi todo
        let dark = apply(Color::new(0.8, 0.8, 0.8, 1.0), ambient(8, true));
        assert!(dark.r < 0.1 && dark.b < 0.15);
    }

    #[test]
    fn a_light_brightens_and_tints() {
        let amb = ambient(0, false);
        let fire = Light::new(Vec2::ZERO, 40.0, Color::new(1.0, 0.5, 0.1, 1.0), 0.4);
        let lit = Color::new(amb.r + fire.color.r, amb.g + fire.color.g, amb.b + fire.color.b, 1.0);
        let out = apply(Color::new(0.4, 0.4, 0.4, 1.0), lit);
        assert!(out.r > 0.4 && out.r > out.b, "el fuego aclara y calienta: {out:?}");
    }

    #[test]
    fn falloff_is_stepped_and_never_grows_outward() {
        let mut prev = 2.0;
        for k in 0..=20 {
            let d = k as f32 / 20.0;
            // promedio de la matriz de dithering para ver la tendencia
            let avg: f32 = (0..4).flat_map(|y| (0..4).map(move |x| (x, y))).map(|(x, y)| falloff(d, x, y)).sum::<f32>() / 16.0;
            assert!(avg <= prev + 1e-4, "la luz crece hacia afuera en d={d}");
            prev = avg;
            for (x, y) in [(0, 0), (1, 2), (3, 3)] {
                let v = falloff(d, x, y) * 5.0;
                assert!((v - v.round()).abs() < 1e-4, "solo 6 escalones");
            }
        }
        assert_eq!(falloff(1.0, 0, 0), 0.0);
        assert!((0..4).all(|y| (0..4).all(|x| falloff(0.0, x, y) >= 0.8)), "el centro brilla");
    }
}
