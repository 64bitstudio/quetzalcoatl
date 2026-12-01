//! Estado del modo cenital: zona actual, héroe, cámara, transiciones, avisos y conversaciones con los
//! habitantes (tickets 027–031).

use macroquad::prelude::*;

use super::motion::{self, Facing, TS};
use super::ground::Ground;
use super::zone::{self, Cell, Fade, Zone};
use super::Art;
use crate::dialogue::{self, Ctx, Dialog, Npc};
use std::collections::BTreeSet;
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
    /// Hablar / avanzar el diálogo (pulsación).
    pub talk: bool,
}

impl Input {
    pub fn keyboard() -> Input {
        Input {
            left: is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) || auto::down(auto::LEFT),
            right: is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) || auto::down(auto::RIGHT),
            up: is_key_down(KeyCode::Up) || is_key_down(KeyCode::W),
            down: is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) || auto::down(auto::DOWN),
            talk: [KeyCode::E, KeyCode::Z, KeyCode::J, KeyCode::Enter, KeyCode::KpEnter].iter().any(|k| is_key_pressed(*k)) || auto::pressed(auto::ATK),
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
                return Input { left: l, right: r, up: u, down: d, talk: false };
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
    /// Progreso que abre diálogos (por ahora se lee del guardado del juego de plataformas, sin escribirlo).
    pub ctx: Ctx,
    /// Diálogos ya vistos (ids).
    pub seen_dialogs: BTreeSet<String>,
    /// Conversación abierta: (habitante, diálogo, línea).
    pub talk: Option<(Npc, &'static Dialog, usize)>,
}

/// Habitante que representa cada letra del mapa.
pub fn npc_of(kind: u8) -> Npc {
    match kind {
        b'c' => Npc::Cihuacoatl,
        b'x' => Npc::Xolotl,
        b'e' => Npc::Ehecatl,
        _ => Npc::Macehualtin,
    }
}

/// ¿Está presente este habitante? Los primeros humanos aparecen cuando la aldea ya tiene alguno (como en el
/// refugio del juego anterior).
pub fn npc_present(kind: u8, ctx: &Ctx) -> bool {
    kind != b'm' || ctx.habitants >= 1
}

/// Distancia máxima (de centro a centro) para hablar con alguien.
pub const TALK_REACH: f32 = 24.0;

impl World {
    /// Empieza en Tamoanchan.
    pub fn new() -> World {
        World::at("tamoanchan")
    }

    /// Empieza en la zona `id`, en su `@`.
    pub fn at(id: &str) -> World {
        let zone = zone::load(id).unwrap_or_else(|e| panic!("{e}"));
        let start = zone.start.unwrap_or(zone::tile_center(1, 1));
        let hero = Hero { pos: start, facing: Facing::Abajo, hp: 5, max_hp: 5, falls: 0, last_safe: start, fall_t: None, safe_t: 0.0, walk_t: 0.0, moving: false };
        let ground = Ground::new(&zone);
        let mut w = World {
            zone,
            ground,
            ground_ready: true,
            hero,
            cam: Vec2::ZERO,
            time: 0.0,
            fade: Fade::Ninguno,
            exits_armed: true,
            seen: Vec::new(),
            notice: None,
            ctx: Ctx::default(),
            seen_dialogs: BTreeSet::new(),
            talk: None,
        };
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
        // conversación abierta: el héroe no se mueve y la tecla de hablar avanza las líneas
        if let Some((npc, d, line)) = self.talk {
            if input.talk {
                if line + 1 < d.lines.len() {
                    self.talk = Some((npc, d, line + 1));
                } else {
                    self.seen_dialogs.insert(d.id.to_string());
                    self.talk = None;
                }
            }
            self.hero.moving = false;
            return;
        }
        if input.talk && !self.fade.busy() && self.hero.fall_t.is_none() {
            if let Some(npc) = self.npc_in_reach() {
                let seen = |id: &str| self.seen_dialogs.contains(id);
                if let Some((d, _)) = dialogue::pick(npc, &self.ctx, &seen) {
                    self.talk = Some((npc, d, 0));
                    self.hero.moving = false;
                    return;
                }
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

    /// Habitantes presentes en la zona: (letra, centro del tile).
    pub fn npcs(&self) -> Vec<(u8, Vec2)> {
        (0..self.zone.h)
            .flat_map(|y| (0..self.zone.w).map(move |x| (x, y)))
            .filter_map(|(x, y)| match self.zone.at(x as i32, y as i32) {
                Cell::Npc(k) if npc_present(k, &self.ctx) => Some((k, vec2(x as f32 * TS + 8.0, y as f32 * TS + 8.0))),
                _ => None,
            })
            .collect()
    }

    /// El habitante más cercano al alcance, si hay; prefiere al que está hacia donde mira el héroe.
    pub fn npc_in_reach(&self) -> Option<Npc> {
        let c = self.hero_center();
        let f = match self.hero.facing {
            Facing::Abajo => vec2(0.0, 1.0),
            Facing::Arriba => vec2(0.0, -1.0),
            Facing::Izquierda => vec2(-1.0, 0.0),
            Facing::Derecha => vec2(1.0, 0.0),
        };
        self.npcs()
            .into_iter()
            .filter(|(_, p)| (*p - c).length() <= TALK_REACH)
            .min_by(|a, b| {
                let score = |p: Vec2| (p - c).length() - (p - c).normalize_or_zero().dot(f) * 8.0;
                score(a.1).total_cmp(&score(b.1))
            })
            .map(|(k, _)| npc_of(k))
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
    pub fn draw_world(&self, rt: &RenderTarget, art: &Art) {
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
            Arbol(f32, f32, u32),
            Npc(u8, f32, f32),
            Heroe,
        }
        let mut ents: Vec<(f32, Ent)> = Vec::new();
        for ty in y0..y1 {
            for tx in x0..x1 {
                let (px, py) = (tx as f32 * TS, ty as f32 * TS);
                match self.zone.at(tx, ty) {
                    Cell::Pilar => ents.push((py + TS, Ent::Pilar(px, py))),
                    Cell::Vasija => ents.push((py + TS, Ent::Vasija(px, py))),
                    Cell::Arbol => ents.push((py + TS, Ent::Arbol(px, py, hash(tx as i64, ty as i64) % 3))),
                    Cell::Npc(k) if npc_present(k, &self.ctx) => ents.push((py + TS - 2.0, Ent::Npc(k, px, py))),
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
                    art.props.stela.draw(px + 8.0, py + 14.0, false, 0.5, WHITE, false);
                }
                Ent::Vasija(px, py) => {
                    draw_ellipse(px + 8.0, py + 13.0, 7.0, 2.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
                    art.props.pot.draw(px + 8.0, py + 14.0, false, 0.5, WHITE, false);
                }
                Ent::Arbol(px, py, v) => {
                    draw_ellipse(px + 8.0, py + 13.0, 14.0, 5.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
                    art.props.trees[v as usize % art.props.trees.len()].draw(px + 8.0, py + 14.0, v == 1, 0.5, WHITE, false);
                }
                Ent::Npc(k, px, py) => {
                    let Some(n) = art.npcs.iter().find(|n| n.0 == k).map(|n| &n.1) else { continue };
                    let fl = if n.floats { (self.time * 2.0 + px).sin() * 1.5 - 3.0 } else { 0.0 };
                    draw_ellipse(px + 8.0, py + 13.0, 6.0, 2.4, 0.0, Color::new(0.0, 0.0, 0.0, if n.floats { 0.18 } else { 0.35 }));
                    let f = &n.frames[((self.time * 1.5 + px * 0.1) as usize) % n.frames.len()];
                    // Xólotl mira hacia el héroe
                    let flip = k == b'x' && self.hero_center().x < px + 8.0;
                    f.draw(px + 8.0, py + 14.0 + fl, flip, 0.5, n.tint, false);
                    // aviso de diálogo nuevo
                    let seen = |id: &str| self.seen_dialogs.contains(id);
                    if dialogue::has_new(npc_of(k), &self.ctx, &seen) && self.talk.is_none() {
                        let bob = ((self.time * 4.0).sin() * 1.0).round();
                        font::draw_centered("!", px + 8.0, py - 26.0 + bob + fl, 1.0, hex(0xffd23f));
                    }
                }
                Ent::Heroe => self.draw_hero(art),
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
        if let Some((npc, d, line)) = self.talk {
            let (x, y, w, h) = (12.0, VH - 62.0, VW - 24.0, 52.0);
            draw_rectangle(x, y, w, h, Color::new(0.03, 0.02, 0.05, 0.94));
            crate::codice::ornate_frame(x, y, w, h, hex(npc.color()));
            font::draw_s(npc.name(), x + 10.0, y + 7.0, 1.0, hex(npc.color()));
            for (i, l) in font::wrap(d.lines[line], 66).iter().enumerate() {
                font::draw(l, x + 10.0, y + 19.0 + i as f32 * 9.0, 1.0, WHITE);
            }
            if ((self.time * 2.0) as i32) % 2 == 0 {
                font::draw("E", x + w - 16.0, y + h - 13.0, 1.0, crate::art::with_alpha(hex(0xc8b8a0), 0.9));
            }
        } else if self.npc_in_reach().is_some() && !self.fade.busy() {
            font::draw_centered("E: hablar", VW / 2.0, VH - 14.0, 1.0, hex(0xc8b8a0));
        }
        let fa = self.fade.alpha();
        if fa > 0.0 {
            draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, fa));
        }
    }

    fn draw_hero(&self, art: &Art) {
        let h = &self.hero;
        if h.safe_t > 0.0 && ((h.safe_t * 12.0) as i32) % 2 == 0 {
            return;
        }
        let (dir, flip) = match h.facing {
            Facing::Abajo => (&art.hero.frente, false),
            Facing::Arriba => (&art.hero.espaldas, false),
            Facing::Derecha => (&art.hero.lado, false),
            Facing::Izquierda => (&art.hero.lado, true),
        };
        let base = h.pos + vec2(FEET.x / 2.0, FEET.y);
        let mut scale = 1.0;
        let spr = if let Some(t) = h.fall_t {
            scale = (1.0 - t / FALL_TIME).max(0.05);
            &dir.fall
        } else if h.moving {
            &dir.walk[(h.walk_t * 9.0) as usize % dir.walk.len()]
        } else {
            &dir.idle[(self.time * 3.0) as usize % dir.idle.len()]
        };
        draw_ellipse(base.x, base.y - 1.0, 6.0 * scale, 2.5 * scale, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
        spr.draw(base.x, base.y - 0.5, flip, 0.5 * scale, WHITE, false);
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
        let w = World::at("prueba");
        assert_eq!((w.zone.w, w.zone.h), (40, 24));
        assert!(motion::firm_ground(&w.zone, w.hero.pos, FEET));
    }

    #[test]
    fn walking_into_the_pit_costs_one_life_and_returns_you() {
        let mut w = World::at("prueba");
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
        let mut w = World::at("prueba");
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
        let mut w = World::at("prueba");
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
    fn talking_to_a_resident_opens_their_dialog_and_marks_it_seen() {
        let mut w = World::new();
        // junto a Cihuacóatl (tile 9,9), mirando hacia ella
        w.hero.pos = zone::tile_center(9, 10);
        w.hero.facing = Facing::Arriba;
        assert_eq!(w.npc_in_reach(), Some(Npc::Cihuacoatl));
        let talk = Input { talk: true, ..Default::default() };
        w.update(1.0 / 60.0, talk);
        let (npc, d, line) = w.talk.expect("se abrió el diálogo");
        assert_eq!((npc, d.id, line), (Npc::Cihuacoatl, "c01", 0));
        // mientras habla, moverse no hace nada
        let before = w.hero.pos;
        w.update(1.0 / 60.0, Input { left: true, ..Default::default() });
        assert_eq!(w.hero.pos, before);
        // avanzar todas las líneas cierra el diálogo y lo marca visto
        for _ in 0..d.lines.len() {
            w.update(1.0 / 60.0, talk);
        }
        assert!(w.talk.is_none());
        assert!(w.seen_dialogs.contains("c01"));
        // lejos de todos, hablar no abre nada
        w.hero.pos = zone::tile_center(20, 20);
        w.update(1.0 / 60.0, talk);
        assert!(w.talk.is_none());
    }

    #[test]
    fn the_first_humans_appear_only_once_the_village_has_them() {
        let mut w = World::new();
        assert!(!w.npcs().iter().any(|n| n.0 == b'm'));
        w.ctx.habitants = 1;
        assert!(w.npcs().iter().any(|n| n.0 == b'm'));
        assert_eq!(w.npcs().len(), 4);
    }

    #[test]
    fn tamoanchan_is_fully_walkable_from_the_start() {
        // todo suelo pisable es alcanzable desde la entrada (relleno por inundación sobre la cuadrícula)
        let w = World::new();
        let z = &w.zone;
        let start = w.hero.pos + FEET / 2.0;
        let (sx, sy) = ((start.x / TS) as usize, (start.y / TS) as usize);
        let walk = |x: usize, y: usize| !motion::Grid::solid(z, x as i32, y as i32) && !motion::Grid::pit(z, x as i32, y as i32);
        let mut seen = vec![false; z.w * z.h];
        let mut stack = vec![(sx, sy)];
        while let Some((x, y)) = stack.pop() {
            if x >= z.w || y >= z.h || seen[y * z.w + x] || !walk(x, y) {
                continue;
            }
            seen[y * z.w + x] = true;
            stack.extend([(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))]);
        }
        for y in 0..z.h {
            for x in 0..z.w {
                assert!(!walk(x, y) || seen[y * z.w + x], "el tile ({x},{y}) de Tamoanchan no se alcanza");
            }
        }
    }

    #[test]
    fn the_autopilot_never_ends_inside_a_wall() {
        let mut w = World::at("prueba");
        for f in 0..2000 {
            w.update(1.0 / 60.0, Input::auto(f));
            assert!(!motion::overlaps_solid(&w.zone, Rect::new(w.hero.pos.x, w.hero.pos.y, FEET.x, FEET.y)));
        }
    }
}
