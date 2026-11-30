//! HUD, menú de habilidades/equipo y pantallas de título, muerte y victoria.

use macroquad::prelude::*;

use crate::art::{hex, px_rect, with_alpha, VH, VW};
use crate::font;

/// Centro horizontal del cuadro de historia del título.
const TX: f32 = VW * 0.62;
use crate::game::{Game, State, EK};
use crate::items::*;
use crate::boons;
use crate::combat::{rank_of, xp_mult, COMBO_TIME};

/// Panel con doble borde y esquinas escalonadas (motivo de greca).
/// Marco de códice (ticket 012): ver `codice::frame`.
fn panel(x: f32, y: f32, w: f32, h: f32, border: Color) {
    crate::codice::ornate_frame(x, y, w, h, border);
}

/// Placa del HUD (ticket 025): casi opaca para que el texto se lea sobre cualquier bioma.
pub const HUD_PLATE: Color = Color { r: 0.03, g: 0.01, b: 0.06, a: 0.86 };
/// Colores de texto del HUD (se comprueba su contraste en las pruebas).
#[cfg(test)]
pub const HUD_TEXT: [u32; 5] = [0xffd23f, 0xe8e2cc, 0xff6a5a, 0x3ec9a0, 0xf0dcb0];

fn bar(x: f32, y: f32, w: f32, h: f32, frac: f32, c: Color) {
    // barra de códice: contorno de negro de humo y filete ocre
    px_rect(x - 1.0, y - 1.0, w + 2.0, h + 2.0, hex(crate::codice::NEGRO));
    px_rect(x - 0.5, y - 0.5, w + 1.0, h + 1.0, hex(crate::codice::OCRE));
    px_rect(x, y, w, h, hex(crate::codice::NEGRO));
    let fw = ((w * frac.clamp(0.0, 1.0)) * 2.0).round() / 2.0;
    px_rect(x, y, fw, h, c);
    if h >= 1.5 {
        px_rect(x, y, fw, 0.5, with_alpha(WHITE, 0.45));
        px_rect(x, y + h - 0.5, fw, 0.5, Color::new(0.0, 0.0, 0.0, 0.3));
    }
}

impl Game {
    /// Un número de la interfaz: arábigo, o con numerales de códice si así se eligió (N).
    pub fn draw_count(&self, n: u32, x: f32, y: f32, c: Color) {
        if self.save.opciones.numerales {
            crate::codice::draw_glyphs(n, x, y - 0.5);
        } else {
            font::draw_s(&n.to_string(), x, y, 1.0, c);
        }
    }

    pub fn update_menu(&mut self) {
        if is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::Escape) {
            self.state = State::Playing;
        }
    }

    pub fn draw_title(&self) {
        self.scenery.draw_bg(0, self.time * 25.0, self.time, 1.0);
        draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.02, 0.0, 0.06, 0.4));
        // serpiente emplumada ondulando sobre el título
        for k in 0..60 {
            let x = 16.0 + k as f32 * 4.8;
            let y = 10.0 + (self.time * 3.0 - k as f32 * 0.3).sin() * 4.0;
            let c = if k % 5 == 0 { hex(0xd8343a) } else if k % 2 == 0 { hex(0x22c77a) } else { hex(0x0f7a4a) };
            draw_circle(x, y, 2.6, with_alpha(c, 0.9));
            px_rect(x - 1.0, y - 1.5, 1.0, 0.5, with_alpha(hex(0x9affc8), 0.8));
        }
        // marco de la pantalla de título (ticket 025): banda roja, greca turquesa y cráneos
        let ocre = hex(crate::codice::OCRE);
        for (x, y, w, h) in [(0.0, 0.0, VW, 2.0), (0.0, VH - 2.0, VW, 2.0), (0.0, 0.0, 2.0, VH), (VW - 2.0, 0.0, 2.0, VH)] {
            px_rect(x, y, w, h, hex(crate::codice::ROJO));
        }
        for (x, y, w, h) in [(2.5, 2.5, VW - 5.0, 0.5), (2.5, VH - 3.0, VW - 5.0, 0.5), (2.5, 2.5, 0.5, VH - 5.0), (VW - 3.0, 2.5, 0.5, VH - 5.0)] {
            px_rect(x, y, w, h, ocre);
        }
        crate::codice::greca_band(12.0, VH - 8.0, VW - 24.0, with_alpha(hex(crate::codice::TURQUESA), 0.85));
        for (x, y) in [(4.0, 4.0), (VW - 9.0, 4.0), (4.0, VH - 9.0), (VW - 9.0, VH - 9.0)] {
            crate::codice::skull(x, y);
        }
        font::draw_centered("QUETZALCÓATL", VW / 2.0 + 1.0, 23.0, 3.0, hex(0x6a3a0c));
        font::draw_centered("QUETZALCÓATL", VW / 2.0, 22.0, 3.0, hex(0xffd23f));
        font::draw_centered("LA SERPIENTE EMPLUMADA", VW / 2.0, 46.0, 1.0, hex(0x9ff0c0));
        if let Some(set) = self.bank.player.get(&Equip::default(), None) {
            let s = &set.idle[((self.time * 3.0) as usize) % 4];
            s.draw(VW * 0.24, VH - 50.0, false, 1.5, WHITE, false);
        }
        panel(TX - 84.0, 70.0, 168.0, 66.0, hex(0xb07a1a));
        let story = "Los cuatro soles cayeron. Desciende los nueve niveles del Mictlán con Xólotl, roba a Mictlantecuhtli los huesos de la humanidad y llévalos a Tamoanchan para que nazca el Quinto Sol.";
        for (i, l) in font::wrap(story, 38).iter().enumerate() {
            font::draw_centered(l, TX, 77.0 + i as f32 * 8.0, 1.0, hex(0xf0dcb0));
        }
        if ((self.time * 2.0) as i32) % 2 == 0 {
            font::draw_centered("PRESIONA ENTER", TX, 124.0, 1.0, WHITE);
        }
        font::draw_centered("Mover: flechas/A D  Saltar: espacio/W  Atacar: Z/J (x3)  Esquivar: C/L", VW / 2.0, VH - 40.0, 1.0, hex(0xcccccc));
        font::draw_centered("Abajo+Z: lanzar/clavado  F: frenesí  Q: Xólotl  Poderes: X/K V/U B/I", VW / 2.0, VH - 32.0, 1.0, hex(0xaaaaaa));
        font::draw_centered("Menú: Tab   Silencio: M   Salir: Esc", VW / 2.0, VH - 24.0, 1.0, hex(0x888888));
        self.draw_save_msg();
    }

    pub fn draw_hud(&self) {
        let st = self.stats();
        let p = &self.player;
        draw_rectangle(2.0, 2.0, 96.0, 32.0, HUD_PLATE);
        px_rect(2.0, 34.0, 96.0, 0.5, with_alpha(hex(crate::codice::OCRE), 0.8));
        // placa del letrero de nivel y sala
        if self.run.depth > 0 {
            draw_rectangle(VW / 2.0 - 46.0, 2.0, 92.0, 9.0, HUD_PLATE);
        }
        for i in 0..st.max_hp {
            let s = if i < p.hp { &self.bank.heart_full } else { &self.bank.heart_empty };
            s.draw(4.0 + i as f32 * 9.0, 3.5, false, 0.5, WHITE, false);
        }
        bar(5.0, 13.5, 58.0, 3.0, p.energy / 100.0, hex(0xffb020));
        font::draw_s("TONALLI", 67.0, 12.5, 1.0, hex(0xffd23f));
        font::draw_s("HUESOS", 4.0, 19.5, 1.0, hex(0xe8e2cc));
        self.draw_count(self.run.bones, 30.0, 19.5, hex(0xe8e2cc));
        // Sol y signo del día
        let mut tag = String::new();
        if self.run.sun > 1 {
            tag = format!("SOL {}", self.run.sun);
        }
        if let Some((jdn, official)) = self.run.daily {
            let t = crate::calendar::Tonalli::of(jdn);
            tag = format!("{}{}{}", tag, if tag.is_empty() { "" } else { " · " }, t.name().to_uppercase());
            if !official {
                tag.push_str(" (PRÁCTICA)");
            }
        }
        if !tag.is_empty() {
            font::draw_s(&tag, VW / 2.0 - font::text_width(&tag, 1.0) / 2.0, 11.0, 1.0, hex(0xf2c14e));
        }
        if self.xolotl_active() {
            // Xólotl: reviviciones que le quedan en este nivel
            let c = if self.xolotl.revives_left > 0 { hex(0xc8a070) } else { hex(0x555555) };
            self.bank.xolotl[6].draw(48.0, 25.0, false, 0.25, if self.xolotl.revives_left > 0 { WHITE } else { Color::new(0.4, 0.4, 0.4, 0.8) }, false);
            font::draw_s(&format!("x{}", self.xolotl.revives_left), 53.0, 19.5, 1.0, c);
        }
        if st.shield && p.shield_t <= 0.0 {
            font::draw_s("ESCUDO", 67.0, 19.5, 1.0, hex(0x3ec9a0));
        }
        // frenesí
        let full = p.frenzy >= 100.0 && p.frenzy_t <= 0.0;
        let fc = if p.frenzy_t > 0.0 || (full && ((self.time * 6.0) as i32) % 2 == 0) { hex(0xffd23f) } else { hex(0xff6a5a) };
        bar(5.0, 27.5, 58.0, 2.0, p.frenzy / 100.0, fc);
        let label = if full { "F: ¡FRENESÍ!" } else if p.frenzy_t > 0.0 { "¡FRENESÍ!" } else { "FRENESÍ" };
        font::draw_s(label, 67.0, 26.0, 1.0, fc);
        if self.run.depth > 0 {
            let t = format!("NIVEL {} - SALA {}/{}", self.run.depth, self.run.room + 1, self.run.rooms);
            font::draw_s(&t, VW / 2.0 - font::text_width(&t, 1.0) / 2.0, 4.0, 1.0, hex(0xf0dcb0));
        }
        // bendiciones (gemas del color de su dios) y maldiciones activas
        for (i, o) in self.build.owned.iter().take(16).enumerate() {
            let c = hex(boons::def(o.id).god.color());
            px_rect(5.0 + i as f32 * 6.0, 36.0, 4.0, 4.0, c);
            px_rect(5.0 + i as f32 * 6.0, 36.0, 4.0, 1.0, with_alpha(WHITE, 0.5));
        }
        let nb = self.build.owned.len().min(16) as f32;
        for i in 0..self.codices.owned.len() {
            let x = 5.0 + nb * 6.0 + 3.0 + i as f32 * 6.0;
            px_rect(x, 35.5, 4.0, 5.0, hex(0xe8dcb8));
            px_rect(x + 1.0, 37.0, 2.0, 1.0, hex(0xa83a2a));
        }
        for (i, c) in self.build.active_curses(self.run.depth).iter().enumerate() {
            font::draw_s(c.text(), 5.0, 43.0 + i as f32 * 8.0, 1.0, hex(0xd08aff));
        }
        self.draw_combat_hud();
        // equipo actual
        for (i, slot) in SLOTS.iter().enumerate() {
            let set = self.equip.get(*slot);
            let x = VW - 56.0 + i as f32 * 18.0;
            draw_rectangle(x, 3.0, 16.0, 16.0, Color::new(0.03, 0.01, 0.06, 0.55));
            px_rect(x, 3.0, 16.0, 0.5, with_alpha(set.color(), 0.8));
            px_rect(x, 18.5, 16.0, 0.5, with_alpha(set.color(), 0.8));
            self.bank.icon(*slot, set).draw(x + 8.0, 11.0, false, 0.5, WHITE, false);
        }
        // avisos
        // (se ocultan detrás de la elección de puertas o bendiciones, que tienen su propio título)
        if self.state != State::Choice {
            for (i, n) in self.notices.iter().rev().enumerate() {
                let a = (n.t / 0.6).min(1.0);
                let w = font::text_width(&n.text, 1.0) + 8.0;
                let y = 30.0 + i as f32 * 9.0;
                draw_rectangle(VW / 2.0 - w / 2.0, y - 1.5, w, 8.0, Color::new(HUD_PLATE.r, HUD_PLATE.g, HUD_PLATE.b, 0.6 * a));
                font::draw_centered(&n.text, VW / 2.0, y, 1.0, with_alpha(n.color, a));
            }
        }
        // barra del jefe
        if self.boss_active {
            if let Some(bi) = self.boss_idx {
                let e = &self.enemies[bi];
                if !e.dead && e.kind == EK::Boss {
                    let name = if self.boss_p2 { "ITZTLACOLIUHQUI".to_string() } else { self.boss_kind().short().to_uppercase() };
                    font::draw_centered(&name, VW / 2.0, VH - 16.0, 1.0, hex(0xffd23f));
                    if self.sacred_left > 0 {
                        let t = format!("Huesos sagrados: {}/{} (recupéralos)", crate::boss::SACRED_BONES - self.sacred_left, crate::boss::SACRED_BONES);
                        font::draw_centered(&t, VW / 2.0, VH - 24.0, 1.0, hex(0xfff2c0));
                    }
                    bar(VW / 2.0 - 100.0, VH - 9.0, 200.0, 4.0, e.hp as f32 / e.max_hp as f32, hex(0xb02a2a));
                    draw_rectangle_lines(VW / 2.0 - 101.0, VH - 10.0, 202.0, 6.0, 1.0, hex(0xffd23f));
                    crate::codice::skull(VW / 2.0 - 108.0, VH - 10.0);
                    crate::codice::skull(VW / 2.0 + 103.0, VH - 10.0);
                }
            }
        }
        if self.hint_t > 0.0 && self.state == State::Playing && !self.boss_active && self.amb_active.is_none() {
            let a = self.hint_t.min(1.0);
            font::draw_centered("Z/J x3: combo   Abajo+Z: lanzar   C/L: esquivar   F: frenesí   Tab: menú", VW / 2.0, VH - 9.0, 1.0, with_alpha(WHITE, a));
        }
    }

    pub fn draw_menu(&self) {
        draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, 0.6));
        panel(4.0, 4.0, VW - 8.0, VH - 8.0, hex(0xf2c14e));
        draw_rectangle(10.0, 8.0, 44.0, 10.0, hex(0xf2c14e));
        font::draw("TU BUILD", 14.0, 10.0, 1.0, hex(0x1a1010));
        font::draw_s("Tab: volver", VW - 56.0, 10.0, 1.0, hex(0x888888));
        self.draw_boons_tab();
    }

    /// Bendiciones y maldiciones de la partida actual.
    fn draw_boons_tab(&self) {
        let dom = self.build.dominant_god().map(|g| g.name()).unwrap_or("ninguno");
        font::draw_s(&format!("Bendiciones: {} ({dom})", self.build.owned.len()), 10.0, 22.0, 1.0, hex(0xffd23f));
        if self.build.owned.is_empty() {
            for (i, l) in font::wrap("Aún no tienes bendiciones. Elige puertas con el ícono de un dios para recibir sus dones.", 34).iter().enumerate() {
                font::draw(l, 14.0, 40.0 + i as f32 * 8.0, 1.0, hex(0xaaaaaa));
            }
        }
        let mut y = 32.0;
        for o in self.build.owned.iter().take(9) {
            let d = boons::def(o.id);
            self.bank.god_icons[d.god as usize].draw(18.0, y + 6.0, false, 0.4, WHITE, false);
            font::draw(d.name, 30.0, y + 1.0, 1.0, hex(d.god.color()));
            font::draw(o.rarity.name(), 30.0 + font::text_width(d.name, 1.0) + 6.0, y + 1.0, 1.0, hex(o.rarity.color()));
            let desc = boons::describe(o);
            let line = font::wrap(&desc, 32).into_iter().next().unwrap_or_default();
            font::draw(&line, 30.0, y + 8.0, 1.0, hex(0xcccccc));
            y += 15.0;
        }
        if self.build.owned.len() > 9 {
            font::draw(&format!("... y {} más", self.build.owned.len() - 9), 30.0, y, 1.0, hex(0x888888));
        }
        let curses = self.build.active_curses(self.run.depth);
        for (i, c) in curses.iter().enumerate() {
            font::draw_s(&format!("Maldición: {}", c.text()), 10.0, 166.0 - i as f32 * 8.0, 1.0, hex(0xd08aff));
        }
        // Códices con su regla completa
        let x0 = 160.0;
        font::draw_s(&format!("Códices: {}", self.codices.owned.len()), x0, 22.0, 1.0, hex(0xf0dcb0));
        let mut y = 32.0;
        for c in &self.codices.owned {
            if y > 150.0 {
                break;
            }
            self.bank.codex.draw(x0 + 6.0, y + 4.0, false, 0.35, WHITE, false);
            font::draw(c.name(), x0 + 14.0, y, 1.0, hex(0xf0dcb0));
            y += 7.0;
            for l in font::wrap(c.rule(), 33) {
                font::draw(&l, x0 + 14.0, y, 1.0, hex(0xbbbbbb));
                y += 7.0;
            }
            y += 3.0;
        }
    }



    pub fn draw_dead(&self) {
        let a = (self.state_t / 0.8).min(1.0);
        draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.08, 0.0, 0.04, 0.6 * a));
        font::draw_centered("HAS CAÍDO", VW / 2.0, 70.0, 3.0, with_alpha(hex(0xd8343a), a));
        font::draw_centered("Tu tonalli regresa al último altar...", VW / 2.0, 96.0, 1.0, with_alpha(hex(0xf0dcb0), a));
    }


    /// Aviso de problemas con el guardado (archivo dañado respaldado o error al escribir).
    pub(crate) fn draw_save_msg(&self) {
        if let Some(m) = &self.save_msg {
            let lines = font::wrap(m, 74);
            let h = 6.0 + lines.len() as f32 * 7.0;
            draw_rectangle(8.0, 132.0, VW - 16.0, h, Color::new(0.25, 0.03, 0.05, 0.85));
            for (i, l) in lines.iter().enumerate() {
                font::draw(l, 12.0, 135.0 + i as f32 * 7.0, 1.0, hex(0xffb0b0));
            }
        }
    }

    /// Resumen al terminar una partida (por muerte o victoria).
    pub fn draw_resumen(&self) {
        self.scenery.draw_bg(3, 0.0, self.time, 1.0);
        draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.02, 0.0, 0.04, 0.55));
        let Some(r) = &self.summary else { return };
        let (title, col, sub) = if r.victory {
            ("¡VICTORIA!", hex(0xffd23f), "El fuego del Quinto Sol vuelve a brillar.")
        } else {
            ("HAS CAÍDO", hex(0xd8343a), "Tu tonalli regresa a Tamoanchan.")
        };
        font::draw_centered(title, VW / 2.0, 22.0, 3.0, col);
        font::draw_centered(sub, VW / 2.0, 41.0, 1.0, hex(0xf0dcb0));
        if !r.victory {
            let t = format!("Mictlantecuhtli: \"{}\"", crate::dialogue::death_taunt(r.depth));
            font::draw_centered(&t, VW / 2.0, 49.0, 1.0, hex(0xd08aff));
        }
        panel(VW / 2.0 - 90.0, 56.0, 180.0, 90.0, col);
        if let Some(line) = &r.daily_line {
            for (i, l) in font::wrap(line, 70).iter().enumerate() {
                font::draw_centered(l, VW / 2.0, 140.0 + i as f32 * 7.0, 1.0, hex(0xffd23f));
            }
            font::draw_centered("C: copiar resultado", VW / 2.0, 164.0, 1.0, hex(0xaaaaaa));
        }
        let mins = (r.time / 60.0) as i32;
        let secs = (r.time % 60.0) as i32;
        let rows = [
            ("Llegaste a", r.place.clone()),
            ("Huesos rescatados / conservados", format!("{} / {}", r.bones, r.kept)),
            ("Tiempo", format!("{mins}:{secs:02}")),
            ("Enemigos derrotados", format!("{}", r.kills)),
            ("Combo máximo", format!("{}", r.best_combo)),
            ("Bendiciones / Códices", format!("{} / {}", r.boons, r.codices)),
            ("Sol", format!("{} · {}", r.sun, crate::calendar::SUNS[(r.sun.clamp(1, 5) - 1) as usize].0)),
            ("Semilla", format!("{:016X}", r.seed)),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            let y = 62.0 + i as f32 * 10.0;
            font::draw(k, VW / 2.0 - 82.0, y, 1.0, hex(0xaaaaaa));
            // con numerales de códice, las cifras simples (bajas y combo) se escriben con glifos
            let glyph = match i {
                3 => Some(r.kills),
                4 => Some(r.best_combo),
                _ => None,
            };
            match glyph {
                Some(n) if self.save.opciones.numerales => crate::codice::draw_glyphs(n, VW / 2.0 + 82.0 - crate::codice::glyphs_width(n), y - 1.0),
                _ => font::draw(v, VW / 2.0 + 82.0 - font::text_width(v, 1.0), y, 1.0, WHITE),
            }
        }
        if self.state_t > 1.0 && ((self.time * 2.0) as i32) % 2 == 0 {
            font::draw_centered("ENTER: VOLVER A TAMOANCHAN", VW / 2.0, if r.daily_line.is_some() { 172.0 } else { 156.0 }, 1.0, WHITE);
        }
    }

    fn draw_combat_hud(&self) {
        // contador de combo
        if self.combo >= 2 {
            let n = format!("{}", self.combo);
            let sc = if self.combo_pop > 0.0 { 4.0 } else { 3.0 };
            let (rank, rc) = rank_of(self.combo).unwrap_or(("", hex(0xdddddd)));
            let x = VW - 8.0;
            let jit = if self.combo_pop > 0.0 { 0.5 } else { 0.0 };
            font::draw_s(&n, x - font::text_width(&n, sc) + jit, 26.0, sc, rc);
            font::draw_s("GOLPES", x - font::text_width("GOLPES", 1.0), 26.0 + sc * 5.0 + 2.0, 1.0, hex(0xdddddd));
            if !rank.is_empty() {
                font::draw_s(rank, x - font::text_width(rank, 1.0), 26.0 + sc * 5.0 + 10.0, 1.0, rc);
            }
            let w = 40.0;
            px_rect(x - w, 26.0 + sc * 5.0 + 18.0, w, 1.0, hex(0x2a1a30));
            px_rect(x - w, 26.0 + sc * 5.0 + 18.0, w * (self.combo_t / COMBO_TIME).clamp(0.0, 1.0), 1.0, rc);
            let m = xp_mult(self.combo);
            if m > 1.05 {
                let t = format!("HUESOS x{:.1}", m);
                font::draw_s(&t, x - font::text_width(&t, 1.0), 26.0 + sc * 5.0 + 21.0, 1.0, hex(0x9ad8ff));
            }
        }
        // rango alcanzado
        if let Some((txt, col, t)) = &self.rank_pop {
            let a = (*t / 0.4).min(1.0);
            let sc = if *t > 1.0 { 3.0 } else { 2.0 };
            font::draw_centered(txt, VW / 2.0, 60.0, sc, with_alpha(*col, a));
        }
        // emboscada
        if let Some(k) = self.amb_active {
            let total = self.level.ambushes[k].waves.len();
            let alive = self.amb_enemies.iter().filter(|i| !self.enemies[**i].dead).count();
            let t = format!("EMBOSCADA  OLEADA {}/{}  ENEMIGOS: {}", self.amb_wave.max(1), total, alive);
            draw_rectangle(VW / 2.0 - 80.0, VH - 14.0, 160.0, 10.0, Color::new(0.2, 0.02, 0.06, 0.7));
            font::draw_centered(&t, VW / 2.0, VH - 12.0, 1.0, hex(0xff8a8a));
        }
        // marco dorado durante el frenesí, tinte frío en cámara lenta
        if self.player.frenzy_t > 0.0 {
            let a = 0.35 + (self.time * 8.0).sin() * 0.15;
            let c = with_alpha(hex(0xffd23f), a);
            px_rect(0.0, 0.0, VW, 1.5, c);
            px_rect(0.0, VH - 1.5, VW, 1.5, c);
            px_rect(0.0, 0.0, 1.5, VH, c);
            px_rect(VW - 1.5, 0.0, 1.5, VH, c);
        }
        if self.slowmo > 0.0 {
            draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.3, 0.5, 0.9, 0.08));
        }
    }


}

#[cfg(test)]
mod hud_tests {
    use super::*;
    use crate::codice::{contrast, over};

    #[test]
    fn hud_text_reads_over_the_brightest_and_darkest_biome() {
        // peor caso: la placa del HUD sobre un fondo blanco (nubes del prólogo) y sobre negro (nivel 8)
        let plate = Color::new(HUD_PLATE.r, HUD_PLATE.g, HUD_PLATE.b, 1.0);
        for bg in [WHITE, BLACK, hex(0xf4b070), hex(0xff8a1a)] {
            let under = over(plate, HUD_PLATE.a, bg);
            for c in HUD_TEXT {
                let k = contrast(hex(c), under);
                assert!(k >= 4.5, "texto {c:06x} sobre placa con fondo {bg:?}: contraste {k:.2} < 4.5");
            }
        }
    }
}
