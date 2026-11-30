//! HUD, menú de habilidades/equipo y pantallas de título, muerte y victoria.

use macroquad::prelude::*;

use crate::art::{hex, px_rect, with_alpha, VH, VW};
use crate::audio::Sfx;
use crate::font;
use crate::game::{confirm_pressed, xp_needed, Game, State, EK};
use crate::items::*;
use crate::boons;
use crate::combat::{rank_of, xp_mult, COMBO_TIME};
use crate::skills::{branch_color, Skill, BRANCHES, SKILLS};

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
            return;
        }
        if is_key_pressed(KeyCode::E) {
            self.menu_tab = (self.menu_tab + 1) % 3;
            self.audio.play(Sfx::Swing);
        }
        if is_key_pressed(KeyCode::Q) {
            self.menu_tab = (self.menu_tab + 2) % 3;
            self.audio.play(Sfx::Swing);
        }
        for (k, t) in [(KeyCode::Key1, 0), (KeyCode::Key2, 1), (KeyCode::Key3, 2)] {
            if is_key_pressed(k) {
                self.menu_tab = t;
            }
        }
        if self.menu_tab == 2 {
            return;
        }
        let left = is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A);
        let right = is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D);
        let up = is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W);
        let down = is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S);
        if self.menu_tab == 0 {
            if left {
                self.menu_b = (self.menu_b + 2) % 3;
            }
            if right {
                self.menu_b = (self.menu_b + 1) % 3;
            }
            if up {
                self.menu_t = (self.menu_t + 3) % 4;
            }
            if down {
                self.menu_t = (self.menu_t + 1) % 4;
            }
            if confirm_pressed() {
                let (b, t) = (self.menu_b, self.menu_t);
                if self.player.points > 0 && self.skills.can_buy(b, t) {
                    self.skills.owned[b][t] = true;
                    self.player.points -= 1;
                    self.audio.play(Sfx::LevelUp);
                    if self.skills.has(Skill::PielJade) && (b, t) == Skill::PielJade.pos() {
                        self.player.hp += 2;
                    }
                    self.notice(format!("Aprendiste: {}", SKILLS[b][t].name), branch_color(b));
                } else {
                    self.audio.play(Sfx::Hurt);
                }
            }
        } else {
            if up {
                self.equip_sel = (self.equip_sel + 2) % 3;
            }
            if down {
                self.equip_sel = (self.equip_sel + 1) % 3;
            }
            if left || right {
                let slot = SLOTS[self.equip_sel];
                let cur = self.equip.get(slot);
                let next = self.inv.cycle(slot, cur, if right { 1 } else { -1 });
                if next != cur {
                    self.equip.put(slot, next);
                    self.audio.play(Sfx::Pickup);
                    let st = self.stats();
                    self.player.hp = self.player.hp.min(st.max_hp);
                }
            }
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
        if let Some(set) = self.bank.player.get(&Equip::default()) {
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
        font::draw_s(&format!("NV {}", p.lvl), 4.0, 19.5, 1.0, WHITE);
        bar(24.0, 21.0, 39.0, 1.5, p.xp as f32 / xp_needed(p.lvl) as f32, hex(0x9ad8ff));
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
            let b = format!("HUESOS {}", self.run.bones);
            font::draw_s(&b, VW / 2.0 - font::text_width(&b, 1.0) / 2.0, 12.0, 1.0, hex(0xe8e2cc));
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
        if p.points > 0 && ((self.time * 3.0) as i32) % 2 == 0 {
            let s = format!("TAB: {} PUNTO{} DE HABILIDAD", p.points, if p.points > 1 { "S" } else { "" });
            font::draw_s(&s, VW - 60.0 - font::text_width(&s, 1.0), 8.0, 1.0, hex(0xffd23f));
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
        let tabs = ["ÁRBOL", "EQUIPO", "BUILD"];
        let mut tx = 10.0;
        for (i, t) in tabs.iter().enumerate() {
            let w = font::text_width(t, 1.0) + 8.0;
            let sel = i == self.menu_tab;
            draw_rectangle(tx, 8.0, w, 10.0, if sel { hex(0xf2c14e) } else { hex(0x2a1a30) });
            font::draw(t, tx + 4.0, 10.0, 1.0, if sel { hex(0x1a1010) } else { hex(0xaaaaaa) });
            tx += w + 4.0;
        }
        font::draw_s("Q/E: pestaña   Tab: volver", VW - 112.0, 10.0, 1.0, hex(0x888888));
        match self.menu_tab {
            0 => self.draw_skill_tab(),
            1 => self.draw_equip_tab(),
            _ => self.draw_boons_tab(),
        }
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

    fn draw_skill_tab(&self) {
        let pts = self.player.points;
        font::draw_s(&format!("Puntos disponibles: {pts}"), 10.0, 22.0, 1.0, if pts > 0 { hex(0xffd23f) } else { hex(0x888888) });
        for b in 0..3 {
            let x = 12.0 + b as f32 * 102.0;
            let bc = branch_color(b);
            font::draw_centered(&BRANCHES[b].to_uppercase(), x + 46.0, 32.0, 1.0, bc);
            for t in 0..4 {
                let y = 40.0 + t as f32 * 22.0;
                let owned = self.skills.owned[b][t];
                let avail = self.skills.can_buy(b, t);
                let sel = self.menu_b == b && self.menu_t == t;
                if t > 0 {
                    draw_rectangle(x + 46.0, y - 4.0, 1.0, 4.0, if owned { bc } else { hex(0x3a2a40) });
                }
                let fill = if owned { with_alpha(bc, 0.35) } else { hex(0x140c1a) };
                draw_rectangle(x, y, 92.0, 16.0, fill);
                let border = if sel {
                    if ((self.time * 6.0) as i32) % 2 == 0 {
                        WHITE
                    } else {
                        bc
                    }
                } else if owned {
                    bc
                } else if avail {
                    with_alpha(bc, 0.6)
                } else {
                    hex(0x3a2a40)
                };
                draw_rectangle_lines(x, y, 92.0, 16.0, 1.0, border);
                let ic = &self.bank.skill_icons[b * 4 + t];
                let itint = if owned || avail { WHITE } else { Color::new(0.35, 0.3, 0.4, 1.0) };
                ic.draw(x + 8.5, y + 8.0, false, 0.5, itint, false);
                let tc = if owned { WHITE } else if avail { hex(0xdddddd) } else { hex(0x666666) };
                let name = SKILLS[b][t].name;
                let name = if name.chars().count() > 18 { &name[..name.char_indices().nth(18).map(|c| c.0).unwrap_or(name.len())] } else { name };
                font::draw(name, x + 16.0, y + 3.0, 1.0, tc);
                let status = if owned { "APRENDIDA" } else if avail { "1 PUNTO" } else { "BLOQUEADA" };
                font::draw(status, x + 16.0, y + 10.0, 1.0, if owned { bc } else { hex(0x777777) });
            }
        }
        let (b, t) = (self.menu_b, self.menu_t);
        panel(10.0, 130.0, VW - 20.0, 42.0, branch_color(b));
        font::draw_s(SKILLS[b][t].name, 14.0, 134.0, 1.0, branch_color(b));
        for (i, l) in font::wrap(SKILLS[b][t].desc, 74).iter().enumerate() {
            font::draw(l, 14.0, 143.0 + i as f32 * 7.0, 1.0, hex(0xe0e0e0));
        }
        let hint = if self.skills.owned[b][t] {
            "Ya la tienes."
        } else if !self.skills.can_buy(b, t) {
            "Primero aprende la habilidad anterior de esta rama."
        } else if pts == 0 {
            "Sin puntos: sube de nivel o encuentra plumas de quetzal."
        } else {
            "Enter / Z: aprender"
        };
        font::draw(hint, 14.0, 164.0, 1.0, hex(0xaaaaaa));
    }

    fn draw_equip_tab(&self) {
        // vista previa grande del personaje con la build actual
        panel(10.0, 22.0, 70.0, 100.0, hex(0x8a6a3a));
        px_rect(16.0, 112.0, 58.0, 1.0, hex(0x3a2a20));
        if let Some(set) = self.bank.player.get(&self.equip) {
            let f = ((self.time * 3.0) as usize) % 4;
            let s = if ((self.time * 0.6) as i32) % 3 == 2 { &set.attack[((self.time * 6.0) as usize) % 3] } else { &set.idle[f] };
            s.draw(42.0, 112.0, false, 1.5, WHITE, false);
        }
        let st = self.stats();
        let lines = [
            format!("VIDA {}", st.max_hp),
            format!("DAÑO {}", st.melee_dmg),
            format!("VEL {}%", (st.speed * 100.0).round() as i32),
        ];
        for (i, l) in lines.iter().enumerate() {
            font::draw(l, 12.0, 126.0 + i as f32 * 7.0, 1.0, hex(0xdddddd));
        }
        if st.armor > 0.0 {
            font::draw("BLOQUEO 25%", 12.0, 147.0, 1.0, hex(0x3ec9a0));
        }
        if st.glide {
            font::draw("PLANEO", 12.0, 154.0, 1.0, hex(0x9ad8ff));
        }

        for (i, slot) in SLOTS.iter().enumerate() {
            let y = 24.0 + i as f32 * 22.0;
            let set = self.equip.get(*slot);
            let sel = self.equip_sel == i;
            draw_rectangle(88.0, y, 222.0, 18.0, if sel { hex(0x2a1a30) } else { hex(0x140c1a) });
            draw_rectangle_lines(88.0, y, 222.0, 18.0, 1.0, if sel { set.color() } else { hex(0x3a2a40) });
            font::draw(&slot.name().to_uppercase(), 108.0, y + 3.0, 1.0, hex(0x999999));
            self.bank.icon(*slot, set).draw(98.0, y + 9.5, false, 0.5, WHITE, false);
            let owned = (0..4).filter(|k| self.inv.owned[*slot as usize][*k]).count();
            let name = if owned > 1 { format!("< {} >", item_name(*slot, set)) } else { item_name(*slot, set).to_string() };
            font::draw(&name, 108.0, y + 10.0, 1.0, set.color());
            font::draw(&format!("{owned}/4"), 294.0, y + 3.0, 1.0, hex(0x777777));
        }
        let slot = SLOTS[self.equip_sel];
        let set = self.equip.get(slot);
        panel(88.0, 92.0, 222.0, 30.0, set.color());
        for (i, l) in font::wrap(item_desc(slot, set), 54).iter().enumerate() {
            font::draw(l, 92.0, 96.0 + i as f32 * 7.0, 1.0, hex(0xe0e0e0));
        }
        font::draw("Arriba/abajo: ranura   Izq/der: cambiar pieza", 92.0, 114.0, 1.0, hex(0x888888));

        font::draw_s("BONOS DE SET", 88.0, 128.0, 1.0, hex(0xf2c14e));
        let mut y = 136.0;
        let mut any = false;
        for s in [Set::Viento, Set::Fuego, Set::Jade] {
            let n = self.equip.count(s);
            if n >= 2 {
                any = true;
                for (need, txt) in [(2, s.bonus2()), (3, s.bonus3())] {
                    let on = n >= need;
                    let c = if on { s.color() } else { hex(0x555555) };
                    for l in font::wrap(&format!("{} {}", s.name().to_uppercase(), txt), 54) {
                        font::draw(&l, 88.0, y, 1.0, c);
                        y += 7.0;
                    }
                }
            }
        }
        if !any {
            for l in font::wrap("Equipa 2 o 3 piezas del mismo set (Ehécatl, Xiuhcóatl o Jade) para activar bonos.", 54) {
                font::draw(&l, 88.0, y, 1.0, hex(0x888888));
                y += 7.0;
            }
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
        if let Some(set) = self.bank.player.get(&self.equip) {
            set.idle[((self.time * 3.0) as usize) % 4].draw(78.0, 148.0, false, 1.5, WHITE, false);
        }
        panel(140.0, 54.0, 168.0, 74.0, hex(0xb07a1a));
        let mut lines = font::wrap("Abajo espera el Mictlán y los huesos de la humanidad que guarda Mictlantecuhtli.", 38);
        lines.push(String::new());
        let est = &self.save.estadisticas;
        lines.push(format!("Descensos: {}   Victorias: {}", est.partidas, est.victorias));
        lines.push(format!("Mejor combo: {}   Bajas: {}", est.mejor_combo, est.bajas_totales));
        lines.extend(font::wrap("La aldea crecerá con los huesos que rescates.", 38));
        for (i, l) in lines.iter().enumerate() {
            font::draw_centered(l, 224.0, 60.0 + i as f32 * 8.0, 1.0, hex(0xf0dcb0));
        }
        if ((self.time * 2.0) as i32) % 2 == 0 {
            font::draw_centered("ENTER: DESCENDER AL MICTLÁN", 224.0, 112.0, 1.0, WHITE);
        }
        font::draw_centered("Esc: volver al título   M: silencio", VW / 2.0, 168.0, 1.0, hex(0xaaaaaa));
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
            ("Nivel / habilidades", format!("{} / {}", r.level, r.skills)),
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
                let t = format!("XP x{:.1}", m);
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
