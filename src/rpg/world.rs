//! Estado del modo cenital: una sala de prueba con muros, agua, abismos y pilares para probar el movimiento,
//! la cámara y el orden de dibujo (ticket 027). El arte es provisional: el terreno 3/4 llega en el 029 y el
//! héroe en 4 direcciones en el 030.

use macroquad::prelude::*;

use super::motion::{self, Facing, TS};
use super::ground::Ground;
use super::zone::{self, Cell, Fade, Zone};
use crate::art::mix;
use crate::light::Light;
use crate::art::{hash, hex, VH, VW};
use crate::font;
use crate::game::auto;

pub use super::zone::FEET;
/// Velocidad al caminar (unidades por segundo).
pub const SPEED: f32 = 82.0;
/// Duración de la caída a un abismo antes de reaparecer.
const FALL_TIME: f32 = 0.45;
/// Invulnerabilidad tras reaparecer.
const SAFE_TIME: f32 = 1.0;
/// Tiempo en pantalla de un aviso.
const NOTICE_TIME: f32 = 3.0;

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
    pub zone: Zone,
    /// Terreno horneado de la zona actual (lo hornea el bucle con `Ground::step`).
    pub ground: Ground,
    /// Lo pone el bucle: ¿ya están horneados los trozos visibles? El fundido de entrada los espera.
    pub ground_ready: bool,
    pub hero: Hero,
    pub cam: Vec2,
    pub time: f32,
    pub fade: Fade,
    /// Las salidas se arman al pisar suelo que no es salida (al llegar estás junto a una y no debe dispararse).
    exits_armed: bool,
    /// Avisos ya mostrados, por (zona, disparador): cada uno sale una sola vez.
    pub seen: Vec<(String, u8)>,
    notice: Option<(String, f32)>,
}

impl World {
    pub fn new() -> World {
        let zone = zone::load("prueba").expect("zona de prueba");
        let start = zone.start.unwrap_or(zone::tile_center(1, 1));
        let hero = Hero { pos: start, facing: Facing::Abajo, hp: 5, max_hp: 5, falls: 0, last_safe: start, fall_t: None, safe_t: 0.0, walk_t: 0.0, moving: false };
        let ground = Ground::new(&zone);
        let mut w = World { zone, ground, ground_ready: true, hero, cam: Vec2::ZERO, time: 0.0, fade: Fade::Ninguno, exits_armed: true, seen: Vec::new(), notice: None };
        w.snap_camera();
        w
    }

    fn snap_camera(&mut self) {
        self.cam = motion::follow(Vec2::ZERO, self.hero_center(), Vec2::ZERO, vec2(VW, VH), self.zone.size_px());
    }

    /// Coloca al héroe en un tile de la zona actual (depuración).
    pub fn place(&mut self, tx: usize, ty: usize) {
        self.hero.pos = zone::tile_center(tx, ty);
        self.hero.last_safe = self.hero.pos;
        self.snap_camera();
    }

    /// Cambia a otra zona y coloca al héroe en su punto de llegada.
    pub fn enter(&mut self, id: &str, letter: u8) {
        let z = zone::load(id).unwrap_or_else(|e| panic!("{e}"));
        let p = z.arrival(letter).or(z.start).unwrap_or(zone::tile_center(1, 1));
        self.ground = Ground::new(&z);
        self.zone = z;
        self.hero.pos = p;
        self.hero.last_safe = p;
        self.exits_armed = false;
        self.snap_camera();
    }

    pub fn hero_center(&self) -> Vec2 {
        self.hero.pos + FEET / 2.0
    }

    pub fn update(&mut self, dt: f32, input: Input) {
        self.time += dt;
        if let Some((_, t)) = self.notice.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                self.notice = None;
            }
        }
        // el fundido de entrada no avanza hasta que el terreno visible esté horneado
        let waiting = matches!(self.fade, Fade::Entra(_)) && !self.ground_ready;
        if !waiting {
            if let Some((id, l)) = self.fade.step(dt) {
                self.enter(&id, l);
            }
        }
        let busy = self.fade.busy();
        let h = &mut self.hero;
        h.safe_t = (h.safe_t - dt).max(0.0);
        if busy {
            h.moving = false;
        } else if let Some(t) = h.fall_t.as_mut() {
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
            h.pos = motion::move_and_slide(&self.zone, h.pos, FEET, dir * SPEED * dt).0;
            if motion::firm_ground(&self.zone, h.pos, FEET) {
                h.last_safe = h.pos;
            } else if motion::over_pit(&self.zone, h.pos, FEET) {
                h.fall_t = Some(0.0);
            }
            self.touch_cell();
        }
        let target = self.hero_center();
        self.cam = motion::follow(self.cam, target, vec2(48.0, 32.0), vec2(VW, VH), self.zone.size_px());
    }

    /// Efecto de la celda bajo los pies: salidas y disparadores.
    fn touch_cell(&mut self) {
        match self.zone.cell_under(self.hero.pos) {
            Cell::Salida(l) => {
                if self.exits_armed {
                    if let Some((to, at)) = self.zone.exits.get(&l) {
                        self.fade = Fade::Sale(0.0, to.clone(), *at);
                    }
                }
            }
            Cell::Disparador(d) => {
                self.exits_armed = true;
                let key = (self.zone.id.clone(), d);
                if !self.seen.contains(&key) {
                    if let Some(t) = self.zone.notices.get(&d) {
                        self.notice = Some((t.clone(), NOTICE_TIME));
                    }
                    self.seen.push(key);
                }
            }
            _ => self.exits_armed = true,
        }
    }

    /// Cámara de mundo alineada a medio píxel lógico.
    pub fn world_cam(&self) -> Vec2 {
        vec2((self.cam.x * 2.0).round() / 2.0, (self.cam.y * 2.0).round() / 2.0)
    }

    /// Luces de la zona para el mapa de luz (ticket 029): aura del héroe y brillo de las salidas.
    pub fn lights(&self) -> Vec<Light> {
        let mut v = vec![Light::new(self.hero_center() + vec2(0.0, -8.0), 70.0, hex(0xffd9a0), 0.22)];
        let accent = self.ground.look.accent;
        for (x, y) in self.zone.exits.keys().flat_map(|l| self.zone.tiles_of(Cell::Salida(*l))) {
            v.push(Light::new(vec2(x as f32 * TS + 8.0, y as f32 * TS + 8.0), 34.0, accent, 0.18));
        }
        v
    }

    /// Mundo: fondo fuera del mapa con neblina en paralaje, terreno horneado, brillo del agua y entidades
    /// ordenadas por profundidad.
    pub fn draw_world(&self, rt: &RenderTarget) {
        let c = self.world_cam();
        let (cx, cy) = (c.x, c.y);
        let look = &self.ground.look;
        // fondo y neblina lenta en paralaje (se ve en zonas más chicas que la pantalla)
        let mut sc = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        sc.render_target = Some(rt.clone());
        set_camera(&sc);
        clear_background(look.void);
        for k in 0..14 {
            let hk = hash(k, 77);
            let (bx, by) = ((hk % 997) as f32, ((hk / 997) % 613) as f32);
            let x = (bx - cx * 0.5 + self.time * (4.0 + k as f32 % 3.0)).rem_euclid(VW + 120.0) - 60.0;
            let y = (by - cy * 0.5).rem_euclid(VH + 60.0) - 30.0;
            draw_ellipse(x, y, 40.0 + (hk % 30) as f32, 10.0 + (hk % 7) as f32, 0.0, crate::art::with_alpha(mix(look.void, look.accent, 0.12), 0.35));
        }
        let mut wc = Camera2D::from_display_rect(Rect::new(cx, cy, VW, VH));
        wc.render_target = Some(rt.clone());
        set_camera(&wc);
        self.ground.draw(c, vec2(VW, VH));
        let (x0, x1) = (((cx / TS).floor() as i32 - 1).max(0), (((cx + VW) / TS).ceil() as i32 + 1).min(self.zone.w as i32));
        let (y0, y1) = (((cy / TS).floor() as i32 - 1).max(0), (((cy + VH) / TS).ceil() as i32 + 2).min(self.zone.h as i32));
        // brillo animado del agua (lo demás está horneado)
        for ty in y0..y1 {
            for tx in x0..x1 {
                if self.zone.at(tx, ty) != Cell::Agua || self.zone.at(tx, ty - 1) != Cell::Agua {
                    continue;
                }
                let (px, py) = (tx as f32 * TS, ty as f32 * TS);
                let ph = (self.time * 1.7 + tx as f32 * 0.9 + ty as f32 * 0.55).sin();
                if ph > 0.55 {
                    let off = (hash(tx as i64, ty as i64) % 8) as f32;
                    draw_rectangle(px + off, py + 5.0 + off * 0.5, 5.0, 0.5, crate::art::with_alpha(look.water[2], (ph - 0.55) * 2.2));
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
                match self.zone.at(tx, ty) {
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
    }

    /// HUD (cámara de pantalla activa): nombre de la zona, vida, avisos y fundido.
    pub fn draw_hud(&self) {
        draw_rectangle(4.0, 4.0, font::text_width(&self.zone.name, 1.0) + 8.0, 16.0, Color::new(0.05, 0.04, 0.06, 0.8));
        font::draw(&self.zone.name, 8.0, 8.0, 1.0, hex(0xf2e6c9));
        for i in 0..self.hero.max_hp {
            let c = if i < self.hero.hp { hex(0xe0473c) } else { hex(0x3a2b30) };
            draw_rectangle(8.0 + i as f32 * 9.0, 24.0, 7.0, 6.0, c);
        }
        if let Some((t, left)) = &self.notice {
            let a = left.min(0.5) * 2.0;
            let w = font::text_width(t, 1.0) + 16.0;
            draw_rectangle((VW - w) / 2.0, VH - 34.0, w, 18.0, Color::new(0.05, 0.04, 0.06, 0.85 * a));
            font::draw_centered(t, VW / 2.0, VH - 29.0, 1.0, Color::new(0.95, 0.9, 0.79, a));
        }
        let fa = self.fade.alpha();
        if fa > 0.0 {
            draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, fa));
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

    fn run(w: &mut World, input: Input, frames: usize) {
        for _ in 0..frames {
            w.update(1.0 / 60.0, input);
        }
    }

    #[test]
    fn the_test_zone_starts_on_firm_ground() {
        let w = World::new();
        assert_eq!((w.zone.w, w.zone.h), (40, 24));
        assert!(motion::firm_ground(&w.zone, w.hero.pos, FEET));
    }

    #[test]
    fn walking_into_the_pit_costs_one_life_and_returns_you() {
        let mut w = World::new();
        // junto al abismo grande (columnas 11–14, filas 8–10), caminando hacia él desde la izquierda
        w.hero.pos = vec2(8.0 * TS + 3.0, 10.0 * TS + 5.0);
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
        assert!(motion::firm_ground(&w.zone, w.hero.pos, FEET), "reaparece en suelo firme");
    }

    #[test]
    fn walking_through_an_exit_fades_into_the_other_zone_and_back() {
        let mut w = World::new();
        w.hero.pos = zone::tile_center(37, 11);
        let right = Input { right: true, ..Default::default() };
        run(&mut w, right, 90);
        assert_eq!(w.zone.id, "patio");
        assert!(!w.fade.busy(), "el fundido terminó");
        // llega junto a la salida, no encima: quedarse quieto no lo regresa
        run(&mut w, Input::default(), 60);
        assert_eq!(w.zone.id, "patio");
        // y caminar de vuelta a la salida lo regresa a la sala
        run(&mut w, Input { left: true, ..Default::default() }, 90);
        assert_eq!(w.zone.id, "prueba");
        assert!(w.hero.pos.x > 36.0 * TS, "aparece junto a la salida A de la sala: {:?}", w.hero.pos);
    }

    #[test]
    fn a_trigger_fires_once_when_entering_its_area() {
        let mut w = World::new();
        w.hero.pos = zone::tile_center(8, 8);
        let right = Input { right: true, ..Default::default() };
        run(&mut w, right, 20);
        assert!(w.notice.is_some(), "el aviso sale al pisar el disparador");
        assert_eq!(w.seen.len(), 1);
        w.notice = None;
        // salir y volver a entrar no lo repite
        run(&mut w, Input { left: true, ..Default::default() }, 30);
        run(&mut w, right, 25);
        assert!(w.notice.is_none());
        assert_eq!(w.seen.len(), 1);
    }

    #[test]
    fn the_autopilot_never_ends_inside_a_wall() {
        let mut w = World::new();
        for f in 0..2000 {
            w.update(1.0 / 60.0, Input::auto(f));
            assert!(!motion::overlaps_solid(&w.zone, Rect::new(w.hero.pos.x, w.hero.pos.y, FEET.x, FEET.y)));
        }
    }
}
