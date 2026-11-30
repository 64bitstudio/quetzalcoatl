//! HUD, menú de habilidades/equipo y pantallas de título, muerte y victoria.

use macroquad::prelude::*;

use crate::art::{hex, px_rect, with_alpha, VH, VW};
use crate::audio::Sfx;
use crate::font;
use crate::game::{Game, State, EK};
use crate::items::*;
use crate::boons;
use crate::items::{item_desc, item_name, Slot};
use crate::combat::{rank_of, xp_mult, COMBO_TIME};

/// Panel con doble borde y esquinas escalonadas (motivo de greca).
fn panel(x: f32, y: f32, w: f32, h: f32, border: Color) {
    draw_rectangle(x, y, w, h, Color::new(0.05, 0.03, 0.08, 0.93));
    px_rect(x, y, w, 0.5, border);
    px_rect(x, y + h - 0.5, w, 0.5, border);
    px_rect(x, y, 0.5, h, border);
    px_rect(x + w - 0.5, y, 0.5, h, border);
    let inner = with_alpha(border, 0.35);
    px_rect(x + 1.5, y + 1.5, w - 3.0, 0.5, inner);
    px_rect(x + 1.5, y + h - 2.0, w - 3.0, 0.5, inner);
    px_rect(x + 1.5, y + 1.5, 0.5, h - 3.0, inner);
    px_rect(x + w - 2.0, y + 1.5, 0.5, h - 3.0, inner);
    for (cx, cy, sx, sy) in [(x, y, 1.0, 1.0), (x + w, y, -1.0, 1.0), (x, y + h, 1.0, -1.0), (x + w, y + h, -1.0, -1.0)] {
        for (dx, dy) in [(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (1.5, 0.0), (0.0, 0.5), (0.0, 1.0), (0.0, 1.5), (1.0, 1.0), (1.5, 1.0), (1.0, 1.5)] {
            let px = if sx > 0.0 { cx + dx } else { cx - 0.5 - dx };
            let py = if sy > 0.0 { cy + dy } else { cy - 0.5 - dy };
            px_rect(px, py, 0.5, 0.5, hex(0xfff28a));
        }
    }
}

/// Barra con marco dorado y brillo superior.
fn bar(x: f32, y: f32, w: f32, h: f32, frac: f32, c: Color) {
    px_rect(x - 1.0, y - 1.0, w + 2.0, h + 2.0, hex(0x6a3a0c));
    px_rect(x - 0.5, y - 0.5, w + 1.0, h + 1.0, hex(0xb07a1a));
    px_rect(x, y, w, h, hex(0x140a18));
    let fw = ((w * frac.clamp(0.0, 1.0)) * 2.0).round() / 2.0;
    px_rect(x, y, fw, h, c);
    if h >= 1.5 {
        px_rect(x, y, fw, 0.5, with_alpha(WHITE, 0.45));
        px_rect(x, y + h - 0.5, fw, 0.5, Color::new(0.0, 0.0, 0.0, 0.3));
    }
}

impl Game {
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
        font::draw_centered("QUETZALCÓATL", VW / 2.0 + 1.0, 23.0, 3.0, hex(0x6a3a0c));
        font::draw_centered("QUETZALCÓATL", VW / 2.0, 22.0, 3.0, hex(0xffd23f));
        font::draw_centered("LA SERPIENTE EMPLUMADA", VW / 2.0, 46.0, 1.0, hex(0x9ff0c0));
        if let Some(set) = self.bank.player.get(&Equip::default(), None) {
            let s = &set.idle[((self.time * 3.0) as usize) % 4];
            s.draw(78.0, 148.0, false, 1.5, WHITE, false);
        }
        panel(140.0, 62.0, 168.0, 66.0, hex(0xb07a1a));
        let story = "Tezcatlipoca robó el fuego del Quinto Sol. Cruza la selva, el templo y el Mictlán, forja tu build con plumas, jade, viento y fuego, y recupéralo.";
        for (i, l) in font::wrap(story, 38).iter().enumerate() {
            font::draw_centered(l, 224.0, 69.0 + i as f32 * 8.0, 1.0, hex(0xf0dcb0));
        }
        if ((self.time * 2.0) as i32) % 2 == 0 {
            font::draw_centered("PRESIONA ENTER", 224.0, 116.0, 1.0, WHITE);
        }
        font::draw_centered("Mover: flechas/A D  Saltar: espacio/W  Atacar: Z/J (x3)  Esquivar: C/L  Menú: Tab", VW / 2.0, 155.0, 1.0, hex(0xcccccc));
        font::draw_centered("Abajo+Z: lanzar al aire / clavado   F: frenesí   Habilidades: X/K V/U B/I", VW / 2.0, 163.0, 1.0, hex(0xaaaaaa));
        font::draw_centered("Silencio: M   Salir: Esc", VW / 2.0, 171.0, 1.0, hex(0x888888));
        self.draw_save_msg();
    }

    pub fn draw_hud(&self) {
        let st = self.stats();
        let p = &self.player;
        draw_rectangle(2.0, 2.0, 96.0, 32.0, Color::new(0.03, 0.01, 0.06, 0.45));
        for i in 0..st.max_hp {
            let s = if i < p.hp { &self.bank.heart_full } else { &self.bank.heart_empty };
            s.draw(4.0 + i as f32 * 9.0, 3.5, false, 0.5, WHITE, false);
        }
        bar(5.0, 13.5, 58.0, 3.0, p.energy / 100.0, hex(0xffb020));
        font::draw_s("TONALLI", 67.0, 12.5, 1.0, hex(0xffd23f));
        font::draw_s(&format!("HUESOS {}", self.run.bones), 4.0, 19.5, 1.0, hex(0xe8e2cc));
        if st.shield && p.shield_t <= 0.0 {
            font::draw_s("ESCUDO", 67.0, 19.5, 1.0, hex(0x3ec9a0));
        }
        // frenesí
        let full = p.frenzy >= 100.0 && p.frenzy_t <= 0.0;
        let fc = if p.frenzy_t > 0.0 || (full && ((self.time * 6.0) as i32) % 2 == 0) { hex(0xffd23f) } else { hex(0xd8343a) };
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
        for (i, n) in self.notices.iter().rev().enumerate() {
            let a = (n.t / 0.6).min(1.0);
            font::draw_centered(&n.text, VW / 2.0, 30.0 + i as f32 * 9.0, 1.0, with_alpha(n.color, a));
        }
        // barra del jefe
        if self.boss_active {
            if let Some(bi) = self.boss_idx {
                let e = &self.enemies[bi];
                if !e.dead && e.kind == EK::Boss {
                    font::draw_centered("TEZCATLIPOCA", VW / 2.0, VH - 16.0, 1.0, hex(0xffd23f));
                    bar(60.0, VH - 9.0, 200.0, 4.0, e.hp as f32 / e.max_hp as f32, hex(0xb02a2a));
                    draw_rectangle_lines(59.0, VH - 10.0, 202.0, 6.0, 1.0, hex(0xffd23f));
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

    /// Tamoanchan provisional (ticket 001): el refugio entre partidas. La aldea real llega en el ticket 007.
    pub fn draw_tamoanchan(&self) {
        self.scenery.draw_bg(0, self.time * 6.0, self.time, 1.0);
        draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.04, 0.02, 0.08, 0.45));
        font::draw_centered("TAMOANCHAN", VW / 2.0 + 1.0, 17.0, 3.0, hex(0x6a3a0c));
        font::draw_centered("TAMOANCHAN", VW / 2.0, 16.0, 3.0, hex(0xffd23f));
        font::draw_centered("El refugio de los dioses", VW / 2.0, 38.0, 1.0, hex(0x9ff0c0));
        if let Some(set) = self.bank.player.get(&self.equip, None) {
            set.idle[((self.time * 3.0) as usize) % 4].draw(78.0, 148.0, false, 1.5, WHITE, false);
        }
        panel(140.0, 54.0, 168.0, 74.0, hex(0xb07a1a));
        let mut lines = font::wrap("Abajo espera el Mictlán y los huesos de la humanidad que guarda Mictlantecuhtli.", 38);
        lines.push(String::new());
        let est = &self.save.estadisticas;
        lines.push(format!("Descensos: {}   Victorias: {}", est.partidas, est.victorias));
        lines.push(format!("Mejor combo: {}   Bajas: {}", est.mejor_combo, est.bajas_totales));
        for (i, l) in lines.iter().enumerate() {
            font::draw_centered(l, 224.0, 60.0 + i as f32 * 8.0, 1.0, hex(0xf0dcb0));
        }
        if ((self.time * 2.0) as i32) % 2 == 0 {
            font::draw_centered("ENTER: DESCENDER AL MICTLÁN", 224.0, 116.0, 1.0, WHITE);
        }
        self.draw_outfit();
        font::draw_centered("Arriba/abajo: elegir   Izq/der: cambiar   Esc: título   M: silencio", VW / 2.0, 168.0, 1.0, hex(0xaaaaaa));
        self.draw_save_msg();
    }

    /// Aviso de problemas con el guardado (archivo dañado respaldado o error al escribir).
    fn draw_save_msg(&self) {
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
        font::draw_centered(sub, VW / 2.0, 46.0, 1.0, hex(0xf0dcb0));
        panel(70.0, 56.0, 180.0, 90.0, col);
        let mins = (r.time / 60.0) as i32;
        let secs = (r.time % 60.0) as i32;
        let rows = [
            ("Llegaste a", r.place.clone()),
            ("Huesos rescatados", format!("{}", r.bones)),
            ("Tiempo", format!("{mins}:{secs:02}")),
            ("Enemigos derrotados", format!("{}", r.kills)),
            ("Combo máximo", format!("{}", r.best_combo)),
            ("Bendiciones / Códices", format!("{} / {}", r.boons, r.codices)),
            ("Semilla", format!("{:016X}", r.seed)),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            let y = 62.0 + i as f32 * 10.0;
            font::draw(k, 78.0, y, 1.0, hex(0xaaaaaa));
            font::draw(v, 242.0 - font::text_width(v, 1.0), y, 1.0, WHITE);
        }
        if self.state_t > 1.0 && ((self.time * 2.0) as i32) % 2 == 0 {
            font::draw_centered("ENTER: VOLVER A TAMOANCHAN", VW / 2.0, 156.0, 1.0, WHITE);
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

    /// Tamoanchan: elegir arma sagrada (cambia el combate) y atavíos (cabeza y capa, cosméticos).
    pub(crate) fn update_outfit(&mut self) {
        let up = is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W);
        let down = is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S);
        let left = is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A);
        let right = is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D);
        if up {
            self.outfit_sel = (self.outfit_sel + 2) % 3;
        }
        if down {
            self.outfit_sel = (self.outfit_sel + 1) % 3;
        }
        if left || right {
            let i = self.outfit_sel;
            let d: u8 = if right { 1 } else { 3 };
            self.save.equipo[i] = (self.save.equipo[i] + d) % 4;
            self.equip = self.saved_equip();
            self.audio.play(Sfx::Pickup);
            self.persist();
        }
    }

    fn draw_outfit(&self) {
        let rows = [(Slot::Arma, self.equip.weapon, "Arma sagrada"), (Slot::Cabeza, self.equip.head, "Cabeza"), (Slot::Capa, self.equip.cape, "Capa")];
        let y0 = 132.0;
        for (i, (slot, set, label)) in rows.iter().enumerate() {
            let y = y0 + i as f32 * 10.0;
            let sel = self.outfit_sel == i;
            if sel {
                draw_rectangle(140.0, y - 1.5, 168.0, 9.0, Color::new(0.2, 0.12, 0.25, 0.8));
            }
            font::draw(label, 144.0, y, 1.0, if sel { WHITE } else { hex(0x999999) });
            let name = format!("< {} >", item_name(*slot, *set));
            font::draw(&name, 304.0 - font::text_width(&name, 1.0), y, 1.0, set.color());
        }
        let (slot, set, _) = rows[self.outfit_sel];
        let desc = font::wrap(item_desc(slot, set), 74).into_iter().next().unwrap_or_default();
        font::draw_centered(&desc, VW / 2.0, 161.0, 1.0, hex(0xcccccc));
    }
}
