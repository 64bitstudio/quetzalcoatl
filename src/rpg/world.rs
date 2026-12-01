//! Estado del modo cenital: una sala de prueba con muros, agua, abismos y pilares para probar el movimiento,
//! la cámara y el orden de dibujo (ticket 027). El arte es provisional: el terreno 3/4 llega en el 029 y el
//! héroe en 4 direcciones en el 030.

use macroquad::prelude::*;

use super::motion::{self, Facing, Grid, TS};
use crate::art::{hash, hex, VH, VW};
use crate::font;
use crate::game::auto;

/// Caja de colisión: solo los pies (D2).
pub const FEET: Vec2 = Vec2::new(10.0, 6.0);
/// Velocidad al caminar (unidades por segundo).
pub const SPEED: f32 = 82.0;
/// Duración de la caída a un abismo antes de reaparecer.
const FALL_TIME: f32 = 0.45;
/// Invulnerabilidad tras reaparecer.
const SAFE_TIME: f32 = 1.0;

const ROOM: [&str; 24] = [
    "########################################",
    "#......................................#",
    "#..P......P.......~~~~~~......#####....#",
    "#.................~~~~~~......#...#....#",
    "#......@..........~~~~~~......#.#.#....#",
    "#.............................#.#......#",
    "#..P......P...........J.......#.####...#",
    "#.....................J................#",
    "#..........oooo.............P..........#",
    "#..........oooo........................#",
    "#..........oooo.....####.####..........#",
    "#...................#.......#....oo....#",
    "#####.#####.........#...P...#....oo....#",
    "#...........#.......#.......#..........#",
    "#...JJ......#.......####.####..........#",
    "#...........#..........................#",
    "#...........#######.......~~~~~~~......#",
    "#......................P..~~~~~~~......#",
    "#..........................~~~~~.......#",
    "#....P...........P.....................#",
    "#.......ooo...........................P#",
    "#.......ooo............................#",
    "#......................................#",
    "########################################",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    Suelo,
    Muro,
    Agua,
    Abismo,
    /// Objeto sólido que ocupa un tile (vasija).
    Vasija,
    /// Pilar: sólido en su base y alto, para probar el orden de dibujo.
    Pilar,
}

pub struct Map {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
}

impl Map {
    /// Lee un mapa de texto. Devuelve el mapa y la posición inicial (`@`).
    pub fn parse(rows: &[&str]) -> (Map, Vec2) {
        let h = rows.len();
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let mut cells = vec![Cell::Muro; w * h];
        let mut start = vec2(TS, TS);
        for (y, r) in rows.iter().enumerate() {
            for (x, ch) in r.bytes().enumerate() {
                cells[y * w + x] = match ch {
                    b'#' => Cell::Muro,
                    b'~' => Cell::Agua,
                    b'o' => Cell::Abismo,
                    b'J' => Cell::Vasija,
                    b'P' => Cell::Pilar,
                    b'@' => {
                        start = vec2(x as f32 * TS + (TS - FEET.x) / 2.0, y as f32 * TS + (TS - FEET.y) / 2.0);
                        Cell::Suelo
                    }
                    _ => Cell::Suelo,
                };
            }
        }
        (Map { w, h, cells }, start)
    }

    pub fn at(&self, tx: i32, ty: i32) -> Cell {
        if tx < 0 || ty < 0 || tx as usize >= self.w || ty as usize >= self.h {
            return Cell::Muro;
        }
        self.cells[ty as usize * self.w + tx as usize]
    }

    pub fn size_px(&self) -> Vec2 {
        vec2(self.w as f32 * TS, self.h as f32 * TS)
    }
}

impl Grid for Map {
    fn solid(&self, tx: i32, ty: i32) -> bool {
        matches!(self.at(tx, ty), Cell::Muro | Cell::Agua | Cell::Vasija | Cell::Pilar)
    }
    fn pit(&self, tx: i32, ty: i32) -> bool {
        self.at(tx, ty) == Cell::Abismo
    }
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
}

impl Input {
    pub fn keyboard() -> Input {
        Input {
            left: is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) || auto::down(auto::LEFT),
            right: is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) || auto::down(auto::RIGHT),
            up: is_key_down(KeyCode::Up) || is_key_down(KeyCode::W),
            down: is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) || auto::down(auto::DOWN),
        }
    }

    /// Recorrido fijo del piloto: rodea los pilares, roza el agua y cae una vez al abismo.
    pub fn auto(frame: u32) -> Input {
        const PLAN: [(u32, (bool, bool, bool, bool)); 6] = [
            (70, (false, true, false, true)),
            (50, (false, true, false, false)),
            (40, (false, false, false, true)),
            (60, (true, false, false, false)),
            (40, (false, false, true, false)),
            (60, (false, true, true, false)),
        ];
        let total: u32 = PLAN.iter().map(|p| p.0).sum();
        let mut f = frame % total;
        for (len, (l, r, u, d)) in PLAN {
            if f < len {
                return Input { left: l, right: r, up: u, down: d };
            }
            f -= len;
        }
        Input::default()
    }
}

pub struct Hero {
    /// Esquina superior izquierda de la caja de pies.
    pub pos: Vec2,
    pub facing: Facing,
    pub hp: i32,
    pub max_hp: i32,
    pub falls: u32,
    last_safe: Vec2,
    fall_t: Option<f32>,
    safe_t: f32,
    walk_t: f32,
    moving: bool,
}

pub struct World {
    pub map: Map,
    pub hero: Hero,
    pub cam: Vec2,
    pub time: f32,
}

impl World {
    pub fn new() -> World {
        let (map, start) = Map::parse(&ROOM);
        let hero = Hero { pos: start, facing: Facing::Abajo, hp: 5, max_hp: 5, falls: 0, last_safe: start, fall_t: None, safe_t: 0.0, walk_t: 0.0, moving: false };
        let mut w = World { map, hero, cam: Vec2::ZERO, time: 0.0 };
        w.cam = motion::follow(Vec2::ZERO, w.hero_center(), vec2(0.0, 0.0), vec2(VW, VH), w.map.size_px());
        w
    }

    pub fn hero_center(&self) -> Vec2 {
        self.hero.pos + FEET / 2.0
    }

    pub fn update(&mut self, dt: f32, input: Input) {
        self.time += dt;
        let h = &mut self.hero;
        h.safe_t = (h.safe_t - dt).max(0.0);
        if let Some(t) = h.fall_t.as_mut() {
            *t += dt;
            if *t >= FALL_TIME {
                let (hp, back) = motion::fall(h.hp, h.last_safe);
                h.hp = hp;
                h.pos = back;
                h.fall_t = None;
                h.safe_t = SAFE_TIME;
                h.falls += 1;
            }
        } else {
            let dir = motion::input_dir(input.left, input.right, input.up, input.down);
            h.facing = Facing::from_dir(dir, h.facing);
            h.moving = dir != Vec2::ZERO;
            if h.moving {
                h.walk_t += dt;
            }
            h.pos = motion::move_and_slide(&self.map, h.pos, FEET, dir * SPEED * dt).0;
            if motion::firm_ground(&self.map, h.pos, FEET) {
                h.last_safe = h.pos;
            } else if motion::over_pit(&self.map, h.pos, FEET) {
                h.fall_t = Some(0.0);
            }
        }
        let target = self.hero_center();
        self.cam = motion::follow(self.cam, target, vec2(48.0, 32.0), vec2(VW, VH), self.map.size_px());
    }

    pub fn draw(&self, _rt: &RenderTarget) {
        let cx = (self.cam.x * 2.0).round() / 2.0;
        let cy = (self.cam.y * 2.0).round() / 2.0;
        let mut wc = Camera2D::from_display_rect(Rect::new(cx, cy, VW, VH));
        wc.render_target = Some(_rt.clone());
        set_camera(&wc);
        clear_background(hex(0x0b0a10));
        let (x0, x1) = (((cx / TS).floor() as i32 - 1).max(0), ((cx + VW) / TS).ceil() as i32 + 1);
        let (y0, y1) = (((cy / TS).floor() as i32 - 1).max(0), ((cy + VH) / TS).ceil() as i32 + 2);
        // suelo, agua y abismos (capa plana)
        for ty in y0..y1 {
            for tx in x0..x1 {
                let (px, py) = (tx as f32 * TS, ty as f32 * TS);
                let v = (hash(tx as i64, ty as i64) % 4) as f32 * 0.015;
                match self.map.at(tx, ty) {
                    Cell::Agua => {
                        draw_rectangle(px, py, TS, TS, hex(0x1d4e6b));
                        let ph = (self.time * 2.0 + tx as f32 * 0.7 + ty as f32 * 0.4).sin();
                        if ph > 0.6 {
                            draw_rectangle(px + 3.0, py + 6.0, 6.0, 1.0, hex(0x6fb3c9));
                        }
                    }
                    Cell::Abismo => {
                        draw_rectangle(px, py, TS, TS, hex(0x050408));
                        if self.map.at(tx, ty - 1) != Cell::Abismo {
                            draw_rectangle(px, py, TS, 4.0, hex(0x2a2230));
                        }
                    }
                    Cell::Muro => {}
                    _ => {
                        let base = Color::new(0.36 + v, 0.31 + v, 0.27 + v, 1.0);
                        draw_rectangle(px, py, TS, TS, base);
                        draw_rectangle(px, py, TS, 0.5, Color::new(0.0, 0.0, 0.0, 0.12));
                        draw_rectangle(px, py, 0.5, TS, Color::new(0.0, 0.0, 0.0, 0.12));
                    }
                }
            }
        }
        // muros: tapa + cara frontal (provisional hasta el 029)
        for ty in y0..y1 {
            for tx in x0..x1 {
                if self.map.at(tx, ty) != Cell::Muro {
                    continue;
                }
                let (px, py) = (tx as f32 * TS, ty as f32 * TS);
                let face = self.map.at(tx, ty + 1) != Cell::Muro;
                if face {
                    draw_rectangle(px, py, TS, TS, hex(0x4a3b44));
                    draw_rectangle(px, py + TS - 2.0, TS, 2.0, hex(0x2a2129));
                    draw_rectangle(px, py - 8.0, TS, 8.0, hex(0x7d6a6e));
                } else {
                    draw_rectangle(px, py - 8.0, TS, TS, hex(0x7d6a6e));
                }
            }
        }
        // entidades ordenadas por la y de sus pies (y-sort): pilares, vasijas y el héroe
        enum Ent {
            Pilar(f32, f32),
            Vasija(f32, f32),
            Heroe,
        }
        let mut ents: Vec<(f32, Ent)> = Vec::new();
        for ty in y0..y1 {
            for tx in x0..x1 {
                let (px, py) = (tx as f32 * TS, ty as f32 * TS);
                match self.map.at(tx, ty) {
                    Cell::Pilar => ents.push((py + TS, Ent::Pilar(px, py))),
                    Cell::Vasija => ents.push((py + TS, Ent::Vasija(px, py))),
                    _ => {}
                }
            }
        }
        ents.push((self.hero.pos.y + FEET.y, Ent::Heroe));
        let ys: Vec<f32> = ents.iter().map(|e| e.0).collect();
        for i in motion::draw_order(&ys) {
            match ents[i].1 {
                Ent::Pilar(px, py) => {
                    draw_ellipse(px + 8.0, py + 13.0, 9.0, 3.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
                    draw_rectangle(px + 2.0, py - 26.0, 12.0, 40.0, hex(0x8a7a6a));
                    draw_rectangle(px + 2.0, py - 26.0, 3.0, 40.0, hex(0xa89884));
                    draw_rectangle(px + 11.0, py - 26.0, 3.0, 40.0, hex(0x5e5248));
                    draw_rectangle(px, py - 30.0, 16.0, 5.0, hex(0xb3a48e));
                    draw_rectangle(px, py + 11.0, 16.0, 4.0, hex(0x6d6054));
                }
                Ent::Vasija(px, py) => {
                    draw_ellipse(px + 8.0, py + 13.0, 7.0, 2.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
                    draw_circle(px + 8.0, py + 7.0, 6.5, hex(0xa0532f));
                    draw_circle(px + 6.0, py + 5.0, 2.5, hex(0xc9764a));
                    draw_rectangle(px + 5.0, py - 1.0, 6.0, 3.0, hex(0x7a3c22));
                }
                Ent::Heroe => self.draw_hero(),
            }
        }
        // HUD provisional
        let sc = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        let mut sc = sc;
        sc.render_target = Some(_rt.clone());
        set_camera(&sc);
        draw_rectangle(4.0, 4.0, 118.0, 16.0, Color::new(0.05, 0.04, 0.06, 0.8));
        font::draw("Sala de prueba cenital", 8.0, 8.0, 1.0, hex(0xf2e6c9));
        for i in 0..self.hero.max_hp {
            let c = if i < self.hero.hp { hex(0xe0473c) } else { hex(0x3a2b30) };
            draw_rectangle(8.0 + i as f32 * 9.0, 24.0, 7.0, 6.0, c);
        }
    }

    fn draw_hero(&self) {
        let h = &self.hero;
        let base = h.pos + vec2(FEET.x / 2.0, FEET.y);
        let mut scale = 1.0;
        if let Some(t) = h.fall_t {
            scale = (1.0 - t / FALL_TIME).max(0.0);
        }
        if h.safe_t > 0.0 && ((h.safe_t * 12.0) as i32) % 2 == 0 {
            return;
        }
        let bob = if h.moving { ((h.walk_t * 10.0).sin() * 1.0).round() } else { 0.0 };
        draw_ellipse(base.x, base.y - 1.0, 6.0 * scale, 2.5 * scale, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
        let (bw, bh) = (10.0 * scale, 18.0 * scale);
        let top = base.y - bh - 2.0 + bob;
        // cuerpo de jade y cabeza de serpiente emplumada (provisional)
        draw_rectangle(base.x - bw / 2.0, top + 6.0 * scale, bw, bh - 6.0 * scale, hex(0x2f7a5a));
        draw_rectangle(base.x - bw / 2.0, top + 10.0 * scale, bw, 2.0 * scale, hex(0xd8a531));
        draw_rectangle(base.x - 4.0 * scale, top, 8.0 * scale, 7.0 * scale, hex(0x3f9a68));
        draw_rectangle(base.x - 5.0 * scale, top - 3.0 * scale, 10.0 * scale, 3.0 * scale, hex(0x1fa37a));
        let f = h.facing.vec();
        if h.facing != Facing::Arriba {
            draw_rectangle(base.x - 1.0 + f.x * 3.0 * scale, top + 2.0 * scale, 2.0 * scale, 2.0 * scale, hex(0xf6e7a0));
        }
        // marca de hacia dónde mira, a los pies
        draw_rectangle(base.x + f.x * 7.0 - 1.0, base.y - 2.0 + f.y * 4.0, 2.0, 2.0, hex(0xf2e6c9));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_test_room_parses_and_starts_on_firm_ground() {
        let (m, start) = Map::parse(&ROOM);
        assert_eq!((m.w, m.h), (40, 24));
        assert!(motion::firm_ground(&m, start, FEET));
        assert!(m.solid(-1, 0) && m.solid(0, 99), "fuera del mapa es muro");
    }

    #[test]
    fn walking_into_the_pit_costs_one_life_and_returns_you() {
        let mut w = World::new();
        // ponerse junto al abismo grande (columnas 11–14, filas 8–9) y caminar hacia él
        w.hero.pos = vec2(9.0 * TS + 3.0, 8.0 * TS + 5.0);
        w.hero.last_safe = w.hero.pos;
        let right = Input { right: true, ..Default::default() };
        for _ in 0..120 {
            w.update(1.0 / 60.0, right);
            if w.hero.falls > 0 {
                break;
            }
        }
        assert_eq!(w.hero.falls, 1);
        assert_eq!(w.hero.hp, 4);
        assert!(motion::firm_ground(&w.map, w.hero.pos, FEET), "reaparece en suelo firme");
    }

    #[test]
    fn the_autopilot_never_ends_inside_a_wall() {
        let mut w = World::new();
        for f in 0..2000 {
            w.update(1.0 / 60.0, Input::auto(f));
            assert!(!motion::overlaps_solid(&w.map, Rect::new(w.hero.pos.x, w.hero.pos.y, FEET.x, FEET.y)));
        }
    }
}
