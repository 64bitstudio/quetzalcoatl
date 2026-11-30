//! Pantalla de elección de bendición o pacto (ticket 004, HU-2/HU-3): el juego se pausa y se eligen
//! 3 bendiciones del dios de la puerta, o 2 pactos de Tezcatlipoca que se pueden rechazar.

use macroquad::prelude::*;

use crate::art::{hex, px_rect, with_alpha, VH, VW};
use crate::audio::Sfx;
use crate::boons::{self, def, describe, God, Owned};
use crate::font;
use crate::game::*;
use crate::rng::{mix_seed, Rng};
use crate::rooms;

pub struct Choice {
    pub god: God,
    pub options: Vec<Owned>,
    pub sel: usize,
    /// Tiempo abierta (evita confirmar sin querer con el mismo botón de ataque).
    pub t: f32,
}

impl Choice {
    pub fn pact(&self) -> bool {
        self.god == God::Tezcatlipoca
    }
    /// Opciones + "Rechazar" en los pactos.
    pub fn slots(&self) -> usize {
        self.options.len() + usize::from(self.pact())
    }
}

impl Game {
    pub(crate) fn open_choice(&mut self, god: God) {
        // determinista por semilla, nivel, sala y bendiciones ya tomadas
        let seed = mix_seed(rooms::room_seed(self.run.seed, self.run.depth, self.run.room) ^ (0xb00 + self.build.owned.len() as u64));
        let bias = self.run_village().has(crate::village::Unlock::MasDuales);
        let mut options = boons::offer(god, &self.build, &mut Rng::new(seed), self.run.depth.max(1), bias);
        if self.day_mod() == Some(crate::calendar::DayMod::Florido) {
            // Xóchitl: una rareza más alta
            for o in options.iter_mut() {
                o.rarity = o.rarity.up();
            }
        }
        if options.is_empty() {
            self.notice(format!("{} ya no tiene nada que ofrecerte", god.name()), hex(god.color()));
            return;
        }
        self.audio.play(Sfx::Altar);
        self.choice = Some(Choice { god, options, sel: 0, t: 0.0 });
        self.state = State::Choice;
    }

    pub(crate) fn update_choice(&mut self, dt: f32) {
        self.update_fx(dt * 0.2);
        let Some(ch) = &mut self.choice else {
            self.state = State::Playing;
            return;
        };
        ch.t += dt;
        let n = ch.slots();
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            ch.sel = (ch.sel + n - 1) % n;
            self.audio.play(Sfx::Swing);
        }
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            ch.sel = (ch.sel + 1) % n;
            self.audio.play(Sfx::Swing);
        }
        if ch.t < 0.35 || !confirm_pressed() {
            return;
        }
        let ch = self.choice.take().expect("hay elección abierta");
        self.state = State::Playing;
        if ch.sel >= ch.options.len() {
            self.notice("Rechazaste el pacto de Tezcatlipoca", hex(0xaaaaaa));
            return;
        }
        let o = ch.options[ch.sel];
        let before = self.stats().max_hp;
        self.build.add(o, self.run.depth);
        if self.codices.doubles_next_boon(self.run.mirror) {
            self.run.mirror = false;
            self.build.add(o, self.run.depth);
            self.notice("Códice del Espejo: bendición duplicada", hex(0xd0d0e0));
        }
        let after = self.stats().max_hp;
        if after > before {
            self.player.hp += after - before;
        }
        self.player.hp = self.player.hp.min(after);
        let d = def(o.id);
        self.notice(format!("{} ({})", d.name, o.rarity.name()), hex(d.god.color()));
        if let Some(c) = d.curse {
            self.notice(format!("Maldición: {}", c.text()), hex(0xb05ae0));
        }
        self.audio.play(Sfx::LevelUp);
        let c = self.player.center();
        self.burst(c, 40, hex(d.god.color()), 90.0, 0.8, -20.0);
    }

    pub fn draw_choice(&self) {
        let Some(ch) = &self.choice else { return };
        let gc = hex(ch.god.color());
        draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.02, 0.0, 0.05, 0.78));
        let title = if ch.pact() { "Pacto de Tezcatlipoca".to_string() } else { format!("Bendición de {}", ch.god.name()) };
        font::draw_centered(&title, VW / 2.0, 14.0, 2.0, gc);
        let sub = if ch.pact() { "Poder a cambio de una maldición. Puedes rechazarlo." } else { ch.god.domain() };
        font::draw_centered(sub, VW / 2.0, 30.0, 1.0, hex(0xcccccc));
        let n = ch.options.len();
        let cw = 94.0;
        let gap = 6.0;
        let total = n as f32 * cw + (n as f32 - 1.0) * gap;
        let x0 = (VW - total) / 2.0;
        for (i, o) in ch.options.iter().enumerate() {
            let d = def(o.id);
            let x = x0 + i as f32 * (cw + gap);
            let y = 42.0;
            let sel = ch.sel == i;
            let rc = hex(o.rarity.color());
            draw_rectangle(x, y, cw, 110.0, if sel { Color::new(0.12, 0.07, 0.16, 0.96) } else { Color::new(0.06, 0.03, 0.09, 0.92) });
            let border = if sel && ((self.time * 6.0) as i32) % 2 == 0 { WHITE } else { hex(d.god.color()) };
            for (bx, by, bw, bh) in [(x, y, cw, 0.5), (x, y + 109.5, cw, 0.5), (x, y, 0.5, 110.0), (x + cw - 0.5, y, 0.5, 110.0)] {
                px_rect(bx, by, bw, bh, border);
            }
            self.bank.god_icons[d.god as usize].draw(x + cw / 2.0, y + 14.0, false, 0.5, WHITE, false);
            if let Some(p) = d.partner {
                self.bank.god_icons[p as usize].draw(x + cw / 2.0 + 14.0, y + 14.0, false, 0.4, WHITE, false);
            }
            let mut ly = y + 28.0;
            for l in font::wrap(d.name, 22) {
                font::draw_centered(&l, x + cw / 2.0, ly, 1.0, WHITE);
                ly += 7.0;
            }
            font::draw_centered(o.rarity.name(), x + cw / 2.0, ly + 1.0, 1.0, rc);
            ly += 11.0;
            for l in font::wrap(&describe(o), 22) {
                font::draw(&l, x + 4.0, ly, 1.0, hex(0xdddddd));
                ly += 7.0;
            }
            if let Some(c) = d.curse {
                ly += 3.0;
                for l in font::wrap(&format!("Maldición: {}", c.text()), 22) {
                    font::draw(&l, x + 4.0, ly, 1.0, hex(0xd08aff));
                    ly += 7.0;
                }
            }
        }
        if ch.pact() {
            let sel = ch.sel == n;
            let c = if sel { WHITE } else { hex(0x888888) };
            draw_rectangle(VW / 2.0 - 40.0, 156.0, 80.0, 11.0, with_alpha(hex(0x2a1a30), 0.9));
            font::draw_centered("Rechazar", VW / 2.0, 159.0, 1.0, c);
        }
        font::draw_centered("Izq/Der: elegir   Enter / Z: tomar", VW / 2.0, 171.0, 1.0, hex(0x999999));
    }
}
