//! Fuente pixel art 3x5 propia (mayúsculas, dígitos, signos y acentos del español).
//! Se dibuja con rectángulos dentro del render target de baja resolución.

use macroquad::prelude::*;

pub const ADVANCE: f32 = 4.0;

fn glyph(c: char) -> Option<[&'static str; 5]> {
    Some(match c {
        'A' => [".#.", "#.#", "###", "#.#", "#.#"],
        'B' => ["##.", "#.#", "##.", "#.#", "##."],
        'C' => [".##", "#..", "#..", "#..", ".##"],
        'D' => ["##.", "#.#", "#.#", "#.#", "##."],
        'E' => ["###", "#..", "##.", "#..", "###"],
        'F' => ["###", "#..", "##.", "#..", "#.."],
        'G' => [".##", "#..", "#.#", "#.#", ".##"],
        'H' => ["#.#", "#.#", "###", "#.#", "#.#"],
        'I' => ["###", ".#.", ".#.", ".#.", "###"],
        'J' => ["..#", "..#", "..#", "#.#", ".#."],
        'K' => ["#.#", "#.#", "##.", "#.#", "#.#"],
        'L' => ["#..", "#..", "#..", "#..", "###"],
        'M' => ["#.#", "###", "###", "#.#", "#.#"],
        'N' => ["##.", "#.#", "#.#", "#.#", "#.#"],
        'O' => [".#.", "#.#", "#.#", "#.#", ".#."],
        'P' => ["##.", "#.#", "##.", "#..", "#.."],
        'Q' => [".#.", "#.#", "#.#", "##.", ".##"],
        'R' => ["##.", "#.#", "##.", "#.#", "#.#"],
        'S' => [".##", "#..", ".#.", "..#", "##."],
        'T' => ["###", ".#.", ".#.", ".#.", ".#."],
        'U' => ["#.#", "#.#", "#.#", "#.#", "###"],
        'V' => ["#.#", "#.#", "#.#", "#.#", ".#."],
        'W' => ["#.#", "#.#", "###", "###", "#.#"],
        'X' => ["#.#", "#.#", ".#.", "#.#", "#.#"],
        'Y' => ["#.#", "#.#", ".#.", ".#.", ".#."],
        'Z' => ["###", "..#", ".#.", "#..", "###"],
        '0' => ["###", "#.#", "#.#", "#.#", "###"],
        '1' => [".#.", "##.", ".#.", ".#.", "###"],
        '2' => ["##.", "..#", ".#.", "#..", "###"],
        '3' => ["##.", "..#", ".#.", "..#", "##."],
        '4' => ["#.#", "#.#", "###", "..#", "..#"],
        '5' => ["###", "#..", "##.", "..#", "##."],
        '6' => [".##", "#..", "###", "#.#", "###"],
        '7' => ["###", "..#", ".#.", ".#.", ".#."],
        '8' => ["###", "#.#", "###", "#.#", "###"],
        '9' => ["###", "#.#", "###", "..#", "##."],
        '.' => ["...", "...", "...", "...", ".#."],
        ',' => ["...", "...", "...", ".#.", "#.."],
        ':' => ["...", ".#.", "...", ".#.", "..."],
        ';' => ["...", ".#.", "...", ".#.", "#.."],
        '!' => [".#.", ".#.", ".#.", "...", ".#."],
        '¡' => [".#.", "...", ".#.", ".#.", ".#."],
        '?' => ["##.", "..#", ".#.", "...", ".#."],
        '¿' => [".#.", "...", ".#.", "#..", ".##"],
        '-' => ["...", "...", "###", "...", "..."],
        '+' => ["...", ".#.", "###", ".#.", "..."],
        '/' => ["..#", "..#", ".#.", "#..", "#.."],
        '%' => ["#.#", "..#", ".#.", "#..", "#.#"],
        '(' => [".#.", "#..", "#..", "#..", ".#."],
        ')' => [".#.", "..#", "..#", "..#", ".#."],
        '\'' => [".#.", ".#.", "...", "...", "..."],
        '"' => ["#.#", "#.#", "...", "...", "..."],
        '>' => ["#..", ".#.", "..#", ".#.", "#.."],
        '<' => ["..#", ".#.", "#..", ".#.", "..#"],
        '=' => ["...", "###", "...", "###", "..."],
        '*' => ["#.#", ".#.", "#.#", "...", "..."],
        '[' => ["##.", "#..", "#..", "#..", "##."],
        ']' => [".##", "..#", "..#", "..#", ".##"],
        _ => return None,
    })
}

#[derive(Clone, Copy)]
enum Accent {
    None,
    Acute,
    Tilde,
    Diaeresis,
}

fn decompose(c: char) -> (char, Accent) {
    match c {
        'á' | 'Á' => ('A', Accent::Acute),
        'é' | 'É' => ('E', Accent::Acute),
        'í' | 'Í' => ('I', Accent::Acute),
        'ó' | 'Ó' => ('O', Accent::Acute),
        'ú' | 'Ú' => ('U', Accent::Acute),
        'ñ' | 'Ñ' => ('N', Accent::Tilde),
        'ü' | 'Ü' => ('U', Accent::Diaeresis),
        _ => (c.to_ascii_uppercase(), Accent::None),
    }
}

pub fn text_width(s: &str, scale: f32) -> f32 {
    let n = s.chars().count() as f32;
    if n == 0.0 {
        0.0
    } else {
        n * ADVANCE * scale - scale
    }
}

pub fn draw(s: &str, x: f32, y: f32, scale: f32, color: Color) {
    let mut cx = x.round();
    let y = y.round();
    for ch in s.chars() {
        let (base, acc) = decompose(ch);
        if let Some(g) = glyph(base) {
            for (ry, row) in g.iter().enumerate() {
                for (rx, b) in row.bytes().enumerate() {
                    if b == b'#' {
                        draw_rectangle(cx + rx as f32 * scale, y + ry as f32 * scale, scale, scale, color);
                    }
                }
            }
        }
        let px = |dx: f32, dy: f32| draw_rectangle(cx + dx * scale, y + dy * scale, scale, scale, color);
        match acc {
            Accent::None => {}
            Accent::Acute => px(2.0, -2.0),
            Accent::Tilde => {
                px(0.0, -2.0);
                px(1.0, -2.0);
                px(2.0, -2.0);
            }
            Accent::Diaeresis => {
                px(0.0, -2.0);
                px(2.0, -2.0);
            }
        }
        cx += ADVANCE * scale;
    }
}

/// Texto con sombra de 1 px (mejor legibilidad sobre fondos).
pub fn draw_s(s: &str, x: f32, y: f32, scale: f32, color: Color) {
    draw(s, x + scale, y + scale, scale, Color::new(0.0, 0.0, 0.0, 0.75 * color.a));
    draw(s, x, y, scale, color);
}

pub fn draw_centered(s: &str, cx: f32, y: f32, scale: f32, color: Color) {
    draw_s(s, (cx - text_width(s, scale) / 2.0).round(), y, scale, color);
}

/// Parte un texto en líneas de como máximo `max_chars` caracteres.
pub fn wrap(s: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let wl = word.chars().count();
        let cl = cur.chars().count();
        if cl > 0 && cl + 1 + wl > max_chars {
            lines.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}
