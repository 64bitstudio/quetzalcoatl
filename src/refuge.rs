//! Tamoanchan como pantalla (ticket 007): la aldea dibujada crece con los habitantes y un menú con
//! Descender, Crear habitantes, Hablar y Arma/atavíos (desbloqueados por la aldea).

use macroquad::prelude::*;

use crate::art::{hex, mix, px_rect, with_alpha, VH, VW};
use crate::audio::Sfx;
use crate::dialogue::{self, Ctx, Dialog, Npc, NPCS};
use crate::flow::Event;
use crate::font;
use crate::game::*;
use crate::items::{item_desc, item_name, Slot, SETS};
use crate::village::{self, Village, HABITANTES};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    Main,
    Habitantes,
    Hablar,
    Atavios,
}

#[derive(Default)]
pub struct RefugeUi {
    pub mode: Mode,
    pub sel: usize,
    pub sub: usize,
    /// Diálogo abierto: personaje, diálogo y línea actual.
    pub talk: Option<(Npc, &'static Dialog, usize)>,
}

const MAIN: [&str; 6] = ["Descender al Mictlán", "Tonalli del día", "Sol", "Crear habitantes", "Hablar", "Arma y atavíos"];
const M_SOL: usize = 2;

fn left() -> bool {
    is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A)
}
fn right() -> bool {
    is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D)
}

fn up() -> bool {
    is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W)
}
fn down() -> bool {
    is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S)
}

impl Game {
    pub fn village(&self) -> Village<'_> {
        Village { habitantes: &self.save.habitantes }
    }

    /// La aldea que aplica en la partida en curso (vacía en el Tonalli del día).
    pub fn run_village(&self) -> Village<'_> {
        Village::for_run(&self.save.habitantes, self.run.daily.is_some())
    }

    pub fn dialogue_ctx(&self) -> Ctx {
        let e = &self.save.estadisticas;
        Ctx { runs: e.partidas, deaths: e.muertes, victories: e.victorias, depth: e.zona_max, habitants: self.save.habitantes.len(), codices: e.codices }
    }

    pub(crate) fn update_refuge(&mut self) {
        let esc = is_key_pressed(KeyCode::Escape);
        if is_key_pressed(KeyCode::N) {
            // numerales de códice o arábigos
            self.save.opciones.numerales = !self.save.opciones.numerales;
            self.persist();
        }
        // diálogo abierto: avanzar líneas
        if let Some((npc, d, line)) = self.refuge.talk {
            if confirm_pressed() || esc {
                if line + 1 < d.lines.len() && !esc {
                    self.refuge.talk = Some((npc, d, line + 1));
                } else {
                    self.refuge.talk = None;
                    if self.save.dialogos_vistos.insert(d.id.to_string()) {
                        self.persist();
                    }
                }
            }
            return;
        }
        match self.refuge.mode {
            Mode::Main => {
                if up() {
                    self.refuge.sel = (self.refuge.sel + MAIN.len() - 1) % MAIN.len();
                }
                if down() {
                    self.refuge.sel = (self.refuge.sel + 1) % MAIN.len();
                }
                // Sol: izquierda/derecha (o Enter) entre los soles desbloqueados
                let max = crate::calendar::max_sun(self.save.soles_vencidos);
                let sol = self.save.sol.clamp(1, max);
                if self.refuge.sel == M_SOL && (left() || right() || (self.state_t > 0.3 && confirm_pressed())) {
                    let next = if left() { if sol == 1 { max } else { sol - 1 } } else if sol == max { 1 } else { sol + 1 };
                    if next != self.save.sol {
                        self.save.sol = next;
                        self.persist();
                        self.audio.play(Sfx::Pickup);
                    }
                } else if esc {
                    self.go(Event::Salir);
                } else if self.state_t > 0.3 && confirm_pressed() {
                    self.audio.play(Sfx::Swing);
                    match self.refuge.sel {
                        0 => self.go(Event::EntrarPortal),
                        1 => {
                            self.pending_daily = true;
                            self.go(Event::EntrarPortal);
                        }
                        3 => self.refuge.mode = Mode::Habitantes,
                        4 => self.refuge.mode = Mode::Hablar,
                        _ => self.refuge.mode = Mode::Atavios,
                    }
                    self.refuge.sub = 0;
                }
            }
            Mode::Habitantes => {
                let n = HABITANTES.len();
                if up() {
                    self.refuge.sub = (self.refuge.sub + n - 1) % n;
                }
                if down() {
                    self.refuge.sub = (self.refuge.sub + 1) % n;
                }
                if esc {
                    self.refuge.mode = Mode::Main;
                } else if confirm_pressed() {
                    let h = &HABITANTES[self.refuge.sub];
                    if village::can_create(h.id, &self.save.habitantes, self.save.huesos) {
                        self.save.huesos -= h.cost;
                        self.save.habitantes.push(h.id.to_string());
                        self.persist();
                        self.audio.play(Sfx::LevelUp);
                        self.notice(format!("Nace {}, {}", h.name, h.role), hex(0xf0dcb0));
                    } else {
                        self.audio.play(Sfx::Hurt);
                    }
                }
            }
            Mode::Hablar => {
                let n = NPCS.len();
                if up() {
                    self.refuge.sub = (self.refuge.sub + n - 1) % n;
                }
                if down() {
                    self.refuge.sub = (self.refuge.sub + 1) % n;
                }
                if esc {
                    self.refuge.mode = Mode::Main;
                } else if confirm_pressed() {
                    let npc = NPCS[self.refuge.sub];
                    let ctx = self.dialogue_ctx();
                    let seen = |id: &str| self.save.dialogos_vistos.contains(id);
                    if let Some((d, _)) = dialogue::pick(npc, &ctx, &seen) {
                        self.refuge.talk = Some((npc, d, 0));
                        self.audio.play(Sfx::Pickup);
                    }
                }
            }
            Mode::Atavios => {
                if up() {
                    self.outfit_sel = (self.outfit_sel + 2) % 3;
                }
                if down() {
                    self.outfit_sel = (self.outfit_sel + 1) % 3;
                }
                let left = is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A);
                let right = is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D);
                if left || right {
                    let i = self.outfit_sel;
                    let mut v = self.save.equipo[i];
                    // solo armas y atavíos desbloqueados por la aldea
                    for _ in 0..4 {
                        v = (v + if right { 1 } else { 3 }) % 4;
                        let set = SETS[v as usize];
                        let ok = if i == 0 { self.village().weapon_ok(set) } else { self.village().outfit_ok(set) };
                        if ok {
                            break;
                        }
                    }
                    if v != self.save.equipo[i] {
                        self.save.equipo[i] = v;
                        self.equip = self.saved_equip();
                        self.audio.play(Sfx::Pickup);
                        self.persist();
                    }
                }
                if esc || confirm_pressed() {
                    self.refuge.mode = Mode::Main;
                }
            }
        }
    }

    /// La aldea: templo de Quetzalcóatl al fondo y una estructura por cada habitante.
    /// Pirámide de Tamoanchan con el portal al Mictlán encendido al pie de la escalinata.
    fn draw_temple(&self, base: Vec2) {
        let t = self.time;
        // resplandor del portal detrás de todo
        let pulse = 0.5 + (t * 2.0).sin() * 0.15;
        draw_circle(base.x, base.y - 10.0, 46.0, Color::new(1.0, 0.55, 0.2, 0.07 * pulse * 2.0));
        draw_circle(base.x, base.y - 10.0, 30.0, Color::new(1.0, 0.7, 0.3, 0.1 * pulse * 2.0));
        let tiers = 6;
        for k in 0..tiers {
            let w = 132.0 - k as f32 * 18.0;
            let y = base.y - 11.0 - k as f32 * 11.0;
            let lit = mix(hex(0x6a4a3a), hex(0xd08a4a), 0.25 + k as f32 * 0.06);
            px_rect(base.x - w / 2.0, y, w, 11.0, hex(0x3a2630));
            px_rect(base.x - w / 2.0, y, w / 2.0, 11.0, mix(hex(0x3a2630), lit, 0.35));
            px_rect(base.x - w / 2.0, y, w, 1.0, lit);
            // greca escalonada en cada cuerpo
            let mut x = base.x - w / 2.0 + 3.0;
            while x < base.x + w / 2.0 - 4.0 {
                px_rect(x, y + 4.0, 2.0, 1.0, hex(0x241820));
                px_rect(x + 2.0, y + 5.0, 2.0, 1.0, hex(0x241820));
                x += 7.0;
            }
        }
        // escalinata central
        let top = base.y - 11.0 * tiers as f32;
        for k in 0..(tiers * 4) {
            let y = top + k as f32 * 2.75;
            px_rect(base.x - 9.0, y, 18.0, 1.5, hex(0x8a6a50));
            px_rect(base.x - 9.0, y + 1.5, 18.0, 1.25, hex(0x5a3e34));
        }
        // santuario en la cima con techo de plumas
        px_rect(base.x - 14.0, top - 16.0, 28.0, 16.0, hex(0x4a2a24));
        px_rect(base.x - 5.0, top - 11.0, 10.0, 11.0, hex(0xffb040));
        px_rect(base.x - 17.0, top - 20.0, 34.0, 4.0, hex(0x1d7a62));
        px_rect(base.x - 17.0, top - 20.0, 34.0, 1.0, hex(0x3ec9a0));
        // portal al pie: arco de luz
        let (pw, ph) = (16.0, 20.0);
        px_rect(base.x - pw / 2.0 - 3.0, base.y - ph - 3.0, pw + 6.0, ph + 3.0, hex(0x2a1a1a));
        px_rect(base.x - pw / 2.0, base.y - ph, pw, ph, mix(hex(0xff8a2a), hex(0xffe0a0), pulse));
        px_rect(base.x - pw / 4.0, base.y - ph + 3.0, pw / 2.0, ph - 3.0, Color::new(1.0, 0.96, 0.8, 0.9));
        for k in 0..6 {
            let a = t * 0.6 + k as f32 * 1.047;
            let r = 14.0 + (t * 3.0 + k as f32).sin() * 2.0;
            px_rect(base.x + a.cos() * r, base.y - ph / 2.0 + a.sin() * r * 0.6, 1.0, 1.0, Color::new(1.0, 0.85, 0.5, 0.7));
        }
    }

    fn draw_village(&self) {
        let n = self.village().size();
        let ground = VH - 44.0;
        let span = VW - 168.0;
        // templo de Quetzalcóatl: pirámide escalonada con el portal encendido (moodboard 6, ticket 021)
        let tc = vec2(span / 2.0, ground);
        self.draw_temple(tc);
        // plaza de piedra frente a la pirámide
        px_rect(0.0, ground, span, VH - ground, hex(0x3a2a26));
        let mut x = 0.0;
        while x < span {
            px_rect(x, ground + 6.0, 1.0, 5.0, hex(0x2a1e1c));
            px_rect(x + 9.0, ground + 12.0, 1.0, 6.0, hex(0x2a1e1c));
            x += 18.0;
        }
        px_rect(0.0, ground + 11.0, span, 1.0, hex(0x2a1e1c));
        px_rect(0.0, ground, span, 1.0, hex(crate::codice::OCRE));
        // casas de los habitantes
        let spots = [12.0, 140.0, 30.0, 122.0, 48.0, 104.0, 4.0, 148.0, 64.0];
        for (i, id) in self.save.habitantes.iter().enumerate().take(spots.len()) {
            // repartidas a lo ancho de la aldea, a los lados de la pirámide
            let x = if spots[i] < 78.0 { spots[i] * 0.55 + 6.0 } else { span - (156.0 - spots[i]) * 0.55 - 6.0 };
            let roof = match village::habitante(id).map(|h| h.unlocks[0]) {
                Some(village::Unlock::Arma(s)) | Some(village::Unlock::Atavio(s)) => s.color(),
                _ => hex(0xc8a060),
            };
            px_rect(x - 7.0, ground - 9.0, 14.0, 9.0, hex(0xd8c8a0));
            px_rect(x - 7.0, ground - 9.0, 14.0, 1.0, hex(0xf0e4c0));
            px_rect(x - 2.0, ground - 5.0, 4.0, 5.0, hex(0x3a2a1a));
            for r in 0..4 {
                px_rect(x - 9.0 + r as f32, ground - 13.0 + r as f32, 18.0 - r as f32 * 2.0, 1.0, roof);
            }
            // habitante frente a su casa
            let bob = ((self.time * 2.0 + i as f32).sin() * 0.5).round();
            px_rect(x + 8.0, ground - 6.0 + bob, 2.0, 6.0, hex(0xc4844e));
            px_rect(x + 8.0, ground - 8.0 + bob, 2.0, 2.0, hex(0x1a1418));
        }
        if n >= 2 {
            // fogata
            for k in 0..4 {
                let h = 3.0 + ((self.time * 9.0 + k as f32).sin() + 1.0) * 1.5;
                px_rect(tc.x + 40.0 + k as f32, ground - h, 1.0, h, [hex(0xff6a10), hex(0xffb020), hex(0xffd23f), hex(0xff6a10)][k]);
            }
            px_rect(tc.x + 38.0, ground - 1.0, 7.0, 1.0, hex(0x5e3618));
        }
        if n >= 3 {
            // milpa
            for k in 0..6 {
                let x = tc.x - 70.0 + k as f32 * 5.0;
                px_rect(x, ground - 10.0, 1.0, 10.0, hex(0x3a8a3a));
                px_rect(x - 1.0, ground - 7.0, 3.0, 1.0, hex(0x5aaa4a));
                px_rect(x, ground - 12.0, 1.0, 2.0, hex(0xf2c14e));
            }
        }
        if self.village().has_habitante("pochteca") {
            // mercado (tianguis): toldos
            for (k, c) in [hex(0xa83a2a), hex(0x1d7a62), hex(0xf2c14e)].iter().enumerate() {
                let x = tc.x + 50.0 + k as f32 * 9.0;
                px_rect(x, ground - 9.0, 8.0, 2.0, *c);
                px_rect(x + 1.0, ground - 7.0, 1.0, 7.0, hex(0x5e3618));
                px_rect(x + 6.0, ground - 7.0, 1.0, 7.0, hex(0x5e3618));
            }
        }
        if let Some(set) = self.bank.player.get(&self.equip, None) {
            set.idle[((self.time * 3.0) as usize) % 4].draw(tc.x - 26.0, ground, false, 1.0, WHITE, false);
        }
    }

    pub fn draw_refuge(&self) {
        self.scenery.draw_bg(0, self.time * 6.0, self.time, 1.0);
        draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.04, 0.02, 0.08, 0.35));
        font::draw_s("TAMOANCHAN", 8.0, 6.0, 2.0, hex(0xffd23f));
        font::draw_s("Huesos:", 8.0, 20.0, 1.0, hex(0xe8e2cc));
        self.draw_count(self.save.huesos, 40.0, 20.0, hex(0xe8e2cc));
        let e = &self.save.estadisticas;
        font::draw_s(&format!("Descensos {}  Victorias {}", e.partidas, e.victorias), 8.0, 28.0, 1.0, hex(0xaaaaaa));
        font::draw_s(&format!("Mejor combo {}  Habitantes {}", e.mejor_combo, self.save.habitantes.len()), 8.0, 36.0, 1.0, hex(0xaaaaaa));
        self.draw_village();
        // panel derecho
        let (px, py, pw, ph) = (VW - 164.0, 6.0, 154.0, 152.0);
        crate::codice::ornate_frame(px, py, pw, ph, hex(crate::codice::OCRE));
        let ctx = self.dialogue_ctx();
        let seen = |id: &str| self.save.dialogos_vistos.contains(id);
        match self.refuge.mode {
            Mode::Main => {
                let max = crate::calendar::max_sun(self.save.soles_vencidos);
                let sol = self.save.sol.clamp(1, max);
                for (i, t) in MAIN.iter().enumerate() {
                    let y = py + 6.0 + i as f32 * 12.0;
                    let sel = self.refuge.sel == i;
                    if sel {
                        draw_rectangle(px + 4.0, y - 2.5, pw - 8.0, 10.5, Color::new(0.25, 0.15, 0.3, 0.9));
                    }
                    let label = if i == M_SOL { format!("Sol: < {sol} · {} >", crate::calendar::SUNS[(sol - 1) as usize].0) } else { t.to_string() };
                    let c = if i == M_SOL && max == 1 { hex(0x777777) } else if sel { WHITE } else { hex(0xbbbbbb) };
                    font::draw(&label, px + 10.0, y, 1.0, c);
                    let new = i == 4 && NPCS.iter().any(|n| dialogue::has_new(*n, &ctx, &seen));
                    let afford = i == 3 && HABITANTES.iter().any(|h| village::can_create(h.id, &self.save.habitantes, self.save.huesos));
                    if new || afford {
                        font::draw("¡nuevo!", px + pw - 40.0, y, 1.0, hex(0xffd23f));
                    }
                }
                // información de la opción elegida
                let info = match self.refuge.sel {
                    1 => {
                        let jdn = crate::calendar::today_jdn(macroquad::miniquad::date::now());
                        let t = crate::calendar::Tonalli::of(jdn);
                        let key = crate::calendar::date_key(jdn);
                        let rec = self.save.diario.get(&key);
                        let status = match rec {
                            Some(r) if r.oficial => {
                                let got = if r.nivel_alcanzado >= 10 { "victoria".to_string() } else { format!("nivel {}", r.nivel_alcanzado) };
                                format!("Intento oficial hecho: {got}. Ahora es práctica.")
                            }
                            _ => "Tu primer intento de hoy es el oficial.".to_string(),
                        };
                        format!("Hoy es {} ({}, {key}). {} Misma semilla para todos y sin mejoras de la aldea. {status}", t.name(), crate::calendar::SIGNS[t.sign].1, t.day_mod().describe())
                    }
                    M_SOL if max == 1 => "Vence a Mictlantecuhtli para encender el 2.º Sol.".to_string(),
                    M_SOL => {
                        let (n, d) = crate::calendar::SUNS[(sol - 1) as usize];
                        format!("{n}. {d} Cada Sol suma los cataclismos de los anteriores.")
                    }
                    _ => "Cada hueso rescatado del Mictlán se vuelve gente nueva. Al caer, la mitad de los huesos se rompe.".to_string(),
                };
                for (i, l) in font::wrap(&info, 36).iter().enumerate().take(7) {
                    font::draw(l, px + 6.0, py + 82.0 + i as f32 * 8.0, 1.0, hex(crate::codice::AMATE));
                }
            }
            Mode::Habitantes => {
                font::draw_s("Crear habitantes", px + 6.0, py + 4.0, 1.0, hex(0xffd23f));
                for (i, h) in HABITANTES.iter().enumerate() {
                    let y = py + 14.0 + i as f32 * 10.0;
                    let made = self.village().has_habitante(h.id);
                    let can = village::can_create(h.id, &self.save.habitantes, self.save.huesos);
                    if self.refuge.sub == i {
                        draw_rectangle(px + 3.0, y - 2.0, pw - 6.0, 9.0, Color::new(0.25, 0.15, 0.3, 0.9));
                    }
                    let c = if made { hex(0x3fd68a) } else if can { WHITE } else { hex(0x777777) };
                    font::draw(h.name, px + 6.0, y, 1.0, c);
                    let right = if made { "creado".to_string() } else { format!("{} huesos", h.cost) };
                    font::draw(&right, px + pw - 6.0 - font::text_width(&right, 1.0), y, 1.0, c);
                }
                let h = &HABITANTES[self.refuge.sub];
                let txt = format!("{}, {}. {}.", h.name, h.role, h.unlocks.iter().map(|u| village::describe(*u)).collect::<Vec<_>>().join(". "));
                for (i, l) in font::wrap(&txt, 36).iter().enumerate() {
                    font::draw(l, px + 6.0, py + 110.0 + i as f32 * 8.0, 1.0, hex(0xdddddd));
                }
            }
            Mode::Hablar => {
                font::draw_s("Hablar", px + 6.0, py + 4.0, 1.0, hex(0xffd23f));
                for (i, n) in NPCS.iter().enumerate() {
                    let y = py + 16.0 + i as f32 * 12.0;
                    let avail = dialogue::pick(*n, &ctx, &seen).is_some();
                    if self.refuge.sub == i {
                        draw_rectangle(px + 3.0, y - 2.0, pw - 6.0, 10.0, Color::new(0.25, 0.15, 0.3, 0.9));
                    }
                    font::draw(n.name(), px + 8.0, y, 1.0, if avail { hex(n.color()) } else { hex(0x555555) });
                    if dialogue::has_new(*n, &ctx, &seen) {
                        font::draw("¡nuevo!", px + pw - 40.0, y, 1.0, hex(0xffd23f));
                    }
                }
            }
            Mode::Atavios => {
                font::draw_s("Arma y atavíos", px + 6.0, py + 4.0, 1.0, hex(0xffd23f));
                let rows = [(Slot::Arma, self.equip.weapon, "Arma"), (Slot::Cabeza, self.equip.head, "Cabeza"), (Slot::Capa, self.equip.cape, "Capa")];
                for (i, (slot, set, label)) in rows.iter().enumerate() {
                    let y = py + 18.0 + i as f32 * 16.0;
                    let sel = self.outfit_sel == i;
                    if sel {
                        draw_rectangle(px + 3.0, y - 2.0, pw - 6.0, 14.0, Color::new(0.25, 0.15, 0.3, 0.9));
                    }
                    font::draw(label, px + 8.0, y, 1.0, if sel { WHITE } else { hex(0x999999) });
                    font::draw(&format!("< {} >", item_name(*slot, *set)), px + 8.0, y + 6.0, 1.0, set.color());
                }
                let (slot, set, _) = rows[self.outfit_sel];
                for (i, l) in font::wrap(item_desc(slot, set), 36).iter().enumerate() {
                    font::draw(l, px + 6.0, py + 74.0 + i as f32 * 8.0, 1.0, hex(0xdddddd));
                }
                let unlocked = SETS.iter().filter(|s| if self.outfit_sel == 0 { self.village().weapon_ok(**s) } else { self.village().outfit_ok(**s) }).count();
                font::draw(&format!("Disponibles: {unlocked}/4 (la aldea abre más)"), px + 6.0, py + 100.0, 1.0, hex(0x888888));
            }
        }
        let hint = match self.refuge.mode {
            Mode::Main => "Arriba/abajo: elegir   Enter: aceptar   N: numerales   Esc: título",
            Mode::Atavios => "Arriba/abajo: ranura   Izq/der: cambiar   Esc: volver",
            _ => "Arriba/abajo: elegir   Enter: aceptar   Esc: volver",
        };
        font::draw_centered(hint, VW / 2.0, VH - 12.0, 1.0, hex(0xc8b8a0));
        // diálogo abierto
        if let Some((npc, d, line)) = self.refuge.talk {
            // el cuadro de diálogo va al pie de la vista (ticket 021: la vista creció en el 015)
            const DY: f32 = VH - 180.0 + 8.0;
            draw_rectangle(10.0, 112.0 + DY, VW - 20.0, 52.0, Color::new(0.03, 0.02, 0.05, 0.95));
            px_rect(10.0, 112.0 + DY, VW - 20.0, 0.5, hex(npc.color()));
            font::draw_s(npc.name(), 16.0, 117.0 + DY, 1.0, hex(npc.color()));
            for (i, l) in font::wrap(d.lines[line], 70).iter().enumerate() {
                font::draw(l, 16.0, 128.0 + DY + i as f32 * 8.0, 1.0, WHITE);
            }
            if ((self.time * 2.0) as i32) % 2 == 0 {
                font::draw("Enter", VW - 40.0, 155.0 + DY, 1.0, with_alpha(hex(0xaaaaaa), 0.9));
            }
        }
        self.draw_save_msg();
    }
}
