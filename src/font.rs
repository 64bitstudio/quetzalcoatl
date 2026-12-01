//! Fuente del juego: Jersey 10 (pixel condensada, licencia SIL OFL 1.1, ver
//! `assets/fonts/OFL-Jersey10.txt`), incrustada en el binario (ticket 016, D2 de
//! `docs/definiciones/rediseno-visual.md`).
//!
//! Los glifos se rasterizan con `fontdue` a su tamaño de rejilla, se binarizan y se guardan como
//! tramos horizontales. Cada píxel de diseño se dibuja como un cuadro de `scale / 2` unidades
//! lógicas (un píxel real del render target a escala 1), así la letra queda nítida a cualquier escala.
//! `y` es el borde superior de las mayúsculas; los acentos de las mayúsculas suben por encima.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

use macroquad::prelude::*;

static TTF: &[u8] = include_bytes!("../assets/fonts/Jersey10-Regular.ttf");

/// Tamaño al que cada píxel de diseño de Jersey 10 cae en la rejilla: 1400 unidades por em y
/// píxeles de 75 unidades (medido: a este tamaño no hay píxeles a medio tono).
const DESIGN_PX: f32 = 1400.0 / 75.0;
/// Altura de las mayúsculas en píxeles de diseño.
pub const CAP: f32 = 10.0;
/// Unidades lógicas por píxel de diseño a escala 1: medio (= 1 píxel real del render target), así
/// las mayúsculas miden 5 unidades como la fuente 3×5 anterior, pero con trazo fino.
const PIX: f32 = 0.5;
/// Ancho medio de referencia de un carácter (para convertir los límites de `wrap`, que siguen
/// expresándose en caracteres de la fuente anterior: `max_chars * ADVANCE` unidades).
pub const ADVANCE: f32 = 4.0;

/// Un glifo binarizado: tramos (x, y, largo) relativos al borde superior de las mayúsculas.
#[derive(Clone, Debug, Default)]
pub struct Glyph {
    pub advance: f32,
    pub runs: Vec<(i32, i32, i32)>,
}

fn ttf() -> &'static fontdue::Font {
    static F: OnceLock<fontdue::Font> = OnceLock::new();
    F.get_or_init(|| fontdue::Font::from_bytes(TTF, fontdue::FontSettings::default()).expect("Jersey 10 incrustada"))
}

/// Sustitutos para signos que la fuente no trae.
fn fallback(c: char) -> char {
    match c {
        '×' => 'x',
        '—' | '–' | '−' => '-',
        '“' | '”' | '«' | '»' => '"',
        '‘' | '’' => '\'',
        '…' => '.',
        _ => c,
    }
}

/// ¿La fuente tiene glifo propio (o un sustituto) para este carácter? (lo usa la prueba de cobertura)
#[cfg(test)]
pub fn has_glyph(c: char) -> bool {
    c == ' ' || ttf().lookup_glyph_index(fallback(c)) != 0
}

fn rasterize(c: char) -> Glyph {
    let (m, bmp) = ttf().rasterize(fallback(c), DESIGN_PX);
    // fila superior del mapa de bits respecto a la línea base, medida hacia abajo desde el tope de mayúsculas
    let top = CAP as i32 - (m.ymin + m.height as i32);
    let mut runs = Vec::new();
    for ry in 0..m.height {
        let mut rx = 0;
        while rx < m.width {
            if bmp[ry * m.width + rx] >= 128 {
                let start = rx;
                while rx < m.width && bmp[ry * m.width + rx] >= 128 {
                    rx += 1;
                }
                runs.push((m.xmin + start as i32, top + ry as i32, (rx - start) as i32));
            } else {
                rx += 1;
            }
        }
    }
    Glyph { advance: m.advance_width.round(), runs }
}

thread_local! {
    static CACHE: RefCell<HashMap<char, Glyph>> = RefCell::new(HashMap::new());
}

fn with_glyph<R>(c: char, f: impl FnOnce(&Glyph) -> R) -> R {
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        f(cache.entry(c).or_insert_with(|| rasterize(c)))
    })
}

/// Ancho del texto en unidades lógicas (sin el espacio final de la última letra).
pub fn text_width(s: &str, scale: f32) -> f32 {
    let w: f32 = s.chars().map(|c| with_glyph(c, |g| g.advance)).sum();
    if w == 0.0 {
        0.0
    } else {
        (w - 1.0) * scale * PIX
    }
}

pub fn draw(s: &str, x: f32, y: f32, scale: f32, color: Color) {
    let mut cx = (x * 2.0).round() / 2.0;
    let y = (y * 2.0).round() / 2.0;
    for ch in s.chars() {
        with_glyph(ch, |g| {
            let u = scale * PIX;
            for &(rx, ry, len) in &g.runs {
                draw_rectangle(cx + rx as f32 * u, y + ry as f32 * u, len as f32 * u, u, color);
            }
            cx += g.advance * u;
        });
    }
}

/// Texto con sombra de 1 px (mejor legibilidad sobre fondos).
pub fn draw_s(s: &str, x: f32, y: f32, scale: f32, color: Color) {
    let o = (scale * PIX).max(0.5);
    draw(s, x + o, y + o, scale, Color::new(0.0, 0.0, 0.0, 0.75 * color.a));
    draw(s, x, y, scale, color);
}

pub fn draw_centered(s: &str, cx: f32, y: f32, scale: f32, color: Color) {
    draw_s(s, (cx - text_width(s, scale) / 2.0).round(), y, scale, color);
}

/// Parte un texto en líneas que caben en `max_chars * ADVANCE` unidades a escala 1, midiendo el
/// ancho real de cada letra (la fuente es proporcional).
pub fn wrap(s: &str, max_chars: usize) -> Vec<String> {
    let max_w = max_chars as f32 * ADVANCE;
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let candidate = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if !cur.is_empty() && text_width(&candidate, 1.0) > max_w {
            lines.push(std::mem::replace(&mut cur, word.to_string()));
        } else {
            cur = candidate;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Todas las cadenas literales del código fuente (para comprobar que la fuente las cubre).
    fn game_strings() -> Vec<String> {
        // recorre src/ y sus subcarpetas (src/rpg/ desde el ticket 027)
        let mut files = Vec::new();
        let mut dirs = vec![std::path::PathBuf::from("src")];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    files.push(p);
                }
            }
        }
        let mut out = Vec::new();
        for f in files {
            let src = std::fs::read_to_string(f).unwrap();
            for line in src.lines().filter(|l| !l.trim_start().starts_with("//")) {
                let parts: Vec<&str> = line.split('"').collect();
                for (i, p) in parts.iter().enumerate() {
                    if i % 2 == 1 {
                        out.push(p.to_string());
                    }
                }
            }
        }
        out
    }

    #[test]
    fn every_character_the_game_writes_has_a_glyph() {
        let mut missing: Vec<char> = Vec::new();
        for s in game_strings() {
            for c in s.chars().filter(|c| !c.is_control() && *c != '\\') {
                if !has_glyph(c) && !missing.contains(&c) {
                    missing.push(c);
                }
            }
        }
        for c in "áéíóúüñÁÉÍÓÚÜÑ¿¡".chars() {
            assert!(has_glyph(c), "falta {c}");
        }
        assert!(missing.is_empty(), "caracteres sin glifo: {missing:?}");
    }

    #[test]
    fn the_font_is_crisp_at_its_design_size() {
        // al tamaño de rejilla casi todos los píxeles son llenos o vacíos: la fuente cae en la rejilla
        let (mut mid, mut total) = (0, 0);
        for c in "AaBbQqgjÁñ¿0123456789".chars() {
            let (_, bmp) = ttf().rasterize(c, DESIGN_PX);
            total += bmp.len();
            mid += bmp.iter().filter(|&&v| (64..192).contains(&v)).count();
        }
        assert!(mid * 50 < total, "{mid} de {total} píxeles a medio tono");
        // la H mide CAP de alto
        let g = rasterize('H');
        let (ymin, ymax) = g.runs.iter().fold((99, -99), |(a, b), r| (a.min(r.1), b.max(r.1)));
        assert_eq!((ymin, ymax + 1), (0, CAP as i32));
    }

    #[test]
    fn wrap_measures_real_width() {
        let text = "Tus golpes tienen 20% de saltar como rayo a 2 enemigos cercanos. Mictlantecuhtli";
        let lines = wrap(text, 22);
        assert!(lines.len() > 1);
        for l in &lines {
            assert!(text_width(l, 1.0) <= 22.0 * ADVANCE, "línea demasiado ancha: {l}");
        }
        assert_eq!(lines.join(" "), text, "no se pierden palabras");
        // una i ocupa menos que una M (proporcional)
        assert!(text_width("iii", 1.0) < text_width("MMM", 1.0));
    }
}
