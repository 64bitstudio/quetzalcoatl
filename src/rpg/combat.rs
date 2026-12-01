//! El combate dentro del mundo cenital (ticket 032): acciones del héroe, golpes contra los enemigos, daño al
//! héroe con esquiva perfecta, números de daño y efectos. La lógica de reglas vive en `fight.rs`.

use macroquad::prelude::*;

use super::fight::{self, Action, Dodge, FText};
use super::motion;
use super::world::{Input, World, FEET};
use crate::art::{hex, with_alpha};
use crate::font;

impl World {
    /// Acciones del héroe a partir de la entrada.
    pub(super) fn update_fight(&mut self, dt: f32, input: &Input) {
        let h = &mut self.hero;
        h.dodge_cd = (h.dodge_cd - dt).max(0.0);
        if h.frenzy_t > 0.0 {
            h.frenzy_t = (h.frenzy_t - dt).max(0.0);
        }
        let herido = matches!(h.action, Action::Herido { .. });
        if !herido {
            let dir = motion::input_dir(input.left, input.right, input.up, input.down);
            if input.dodge && h.dodge_cd <= 0.0 && !matches!(h.action, Action::Esquiva { .. }) {
                // esquivar cancela cualquier ataque
                let d = if dir == Vec2::ZERO { fight::facing_vec(h.facing) } else { dir };
                h.facing = motion::Facing::from_dir(d, h.facing);
                h.action = Action::Esquiva { t: 0.0, dir: d };
                h.dodge_cd = fight::DODGE_DUR + fight::DODGE_COOLDOWN;
            } else if input.special && h.action == Action::Libre {
                if let Some(t) = fight::spend(h.tonalli, fight::SPECIAL_COST) {
                    h.tonalli = t;
                    h.action = Action::Especial { t: 0.0 };
                }
            } else if input.frenzy && h.frenzy >= 100.0 && h.frenzy_t <= 0.0 {
                h.frenzy = 0.0;
                h.frenzy_t = fight::FRENZY_TIME;
                self.shake = 3.0;
                self.ftexts.push(FText { pos: self.hero.pos + vec2(5.0, -26.0), text: "¡Frenesí!".into(), t: 0.0, big: true });
            }
        }
        let h = &mut self.hero;
        // al empezar a golpear, el héroe gira hacia donde apunta la entrada
        if h.action == Action::Libre && input.attack {
            let dir = motion::input_dir(input.left, input.right, input.up, input.down);
            h.facing = motion::Facing::from_dir(dir, h.facing);
        }
        h.action = fight::step(h.action, dt, input.attack, input.attack_down);
        // número de golpe: cambia con cada golpe nuevo
        let key = match h.action {
            Action::Golpe { hit, .. } => (1, hit),
            Action::Giro { .. } => (2, 0),
            Action::Especial { .. } => (3, 0),
            _ => (0, 0),
        };
        if key != h.swing_key {
            h.swing_key = key;
            if key.0 != 0 {
                h.swing += 1;
            }
        }
        self.resolve_hero_hits();
    }

    /// Forma del golpe activo este cuadro: (origen, dirección, radio, medio ángulo, daño, empuje, fuerte).
    fn active_strike(&self) -> Option<(Vec2, Vec2, f32, f32, i32, f32, bool)> {
        let h = &self.hero;
        let c = self.hero_center() + vec2(0.0, -6.0);
        match h.action {
            Action::Golpe { hit, t, .. } if fight::active(fight::HIT_ACTIVE[hit], t) => {
                let (r, half) = fight::HIT_ARC[hit];
                Some((c, fight::facing_vec(h.facing), r, half, fight::HIT_DMG[hit], fight::HIT_KNOCK[hit], hit == 2))
            }
            Action::Giro { t } if fight::active(fight::SPIN_ACTIVE, t) => Some((c, fight::facing_vec(h.facing), fight::SPIN_RADIUS, std::f32::consts::PI, fight::SPIN_DMG, fight::SPIN_KNOCK, true)),
            Action::Especial { t } if fight::active(fight::SPECIAL_ACTIVE, t) => Some((c, fight::facing_vec(h.facing), fight::SPECIAL_RADIUS, std::f32::consts::PI, fight::SPECIAL_DMG, fight::SPECIAL_KNOCK, true)),
            _ => None,
        }
    }

    fn resolve_hero_hits(&mut self) {
        let Some((o, dir, r, half, base, knock, heavy)) = self.active_strike() else { return };
        let swing = self.hero.swing;
        let mult = if self.hero.frenzy_t > 0.0 { fight::FRENZY_DMG } else { 1.0 };
        let fuerza = self.hero.fuerza;
        let mut landed = 0;
        for f in self.foes.iter_mut().filter(|f| f.alive() && f.last_swing != swing) {
            if !fight::in_arc(o, dir, f.body(), r + 4.0, half) {
                continue;
            }
            let dmg = fight::damage(base, fuerza, mult, f.kind.defense());
            let push = (f.center() - (o + vec2(0.0, 6.0))).normalize_or(dir) * knock;
            f.take(dmg, push, swing);
            self.ftexts.push(FText { pos: f.body() + vec2(0.0, -8.0), text: dmg.to_string(), t: 0.0, big: heavy });
            landed += 1;
        }
        if landed > 0 {
            let h = &mut self.hero;
            h.tonalli = fight::gain(h.tonalli, fight::TONALLI_PER_HIT * landed as f32 * if h.frenzy_t > 0.0 { 2.0 } else { 1.0 });
            if h.frenzy_t <= 0.0 {
                h.frenzy = (h.frenzy + fight::FRENZY_PER_HIT * landed as f32).min(100.0);
            }
            self.hitstop = if heavy { fight::HITSTOP_HEAVY } else { fight::HITSTOP };
            self.shake = self.shake.max(if heavy { 2.5 } else { 1.0 });
        }
    }

    pub(super) fn update_foes(&mut self, dt: f32) {
        let hc = self.hero_center();
        for f in self.foes.iter_mut() {
            f.update(&self.zone, dt);
            // separación suave: nadie se encima en el héroe
            let d = f.center() - hc;
            let min = 11.0;
            if f.alive() && d.length() < min {
                let push = d.normalize_or(vec2(1.0, 0.0)) * (min - d.length()).min(2.0);
                f.pos = motion::move_and_slide(&self.zone, f.pos, f.kind.size(), push).0;
            }
        }
        for t in self.ftexts.iter_mut() {
            t.t += dt;
        }
        self.ftexts.retain(|t| t.t < 0.8);
    }

    /// Un golpe enemigo alcanza al héroe desde `from`. Devuelve qué pasó (para que el enemigo reaccione).
    /// Lo usan los enemigos del ticket 033.
    #[allow(dead_code)]
    pub fn hurt_hero(&mut self, dmg: i32, from: Vec2) -> Dodge {
        let h = &mut self.hero;
        let dodge_t = match h.action {
            Action::Esquiva { t, .. } => Some(t),
            _ => None,
        };
        let out = fight::dodge_outcome(dodge_t);
        match out {
            Dodge::Perfecta => {
                h.perfects += 1;
                h.tonalli = fight::gain(h.tonalli, 20.0);
                self.slowmo = 0.5;
                let p = self.hero.pos + vec2(5.0, -26.0);
                self.ftexts.push(FText { pos: p, text: "¡Perfecta!".into(), t: 0.0, big: true });
            }
            Dodge::Esquivado => {}
            Dodge::Recibe => {
                if h.safe_t > 0.0 || h.fall_t.is_some() {
                    return Dodge::Esquivado;
                }
                let dmg = fight::damage(dmg, 0, 1.0, h.defensa);
                h.hp = (h.hp - dmg).max(0);
                h.action = Action::Herido { t: 0.0 };
                h.safe_t = 0.9;
                let push = (self.hero.pos + FEET / 2.0 - from).normalize_or_zero() * 12.0;
                self.hero.pos = motion::move_and_slide(&self.zone, self.hero.pos, FEET, push).0;
                self.shake = 3.0;
                let p = self.hero.pos + vec2(5.0, -26.0);
                self.ftexts.push(FText { pos: p, text: format!("-{dmg}"), t: 0.0, big: false });
            }
        }
        out
    }

    /// Piloto de pelea (`QZ_AUTO=pelea`): va hacia el enemigo vivo más cercano y lo ataca con el combo.
    pub fn auto_fight(&self, frame: u32) -> Input {
        let c = self.hero_center();
        let Some(target) = self.foes.iter().filter(|f| f.alive()).min_by(|a, b| (a.center() - c).length().total_cmp(&(b.center() - c).length())) else {
            return Input::default();
        };
        let d = target.center() - c;
        let mut i = Input::default();
        let far = d.length() > 16.0;
        let lean = if far { 4.0 } else { 0.5 };
        i.left = d.x < -lean;
        i.right = d.x > lean;
        i.up = d.y < -lean;
        i.down = d.y > lean;
        if !far {
            // a distancia de golpe: mira al enemigo por su eje dominante y encadena
            if d.x.abs() > d.y.abs() {
                i.up = false;
                i.down = false;
            } else {
                i.left = false;
                i.right = false;
            }
            i.attack = frame.is_multiple_of(7);
            i.attack_down = i.attack;
        }
        i.special = self.hero.tonalli >= 100.0 && frame.is_multiple_of(97);
        i.frenzy = self.hero.frenzy >= 100.0;
        i
    }

    /// Efectos del combate en el mundo (cámara de mundo activa): estela de los golpes, giro, onda del especial,
    /// aura de frenesí y números.
    pub(super) fn draw_fight_fx(&self) {
        let h = &self.hero;
        let c = self.hero_center() + vec2(0.0, -6.0);
        let gold = hex(0xfff0b0);
        let arc = |r: f32, a0: f32, a1: f32, col: Color, w: f32| {
            let n = 14;
            for k in 0..n {
                let t0 = a0 + (a1 - a0) * k as f32 / n as f32;
                let t1 = a0 + (a1 - a0) * (k + 1) as f32 / n as f32;
                let fade = 0.35 + 0.65 * (k as f32 / n as f32);
                draw_line(c.x + t0.cos() * r, c.y + t0.sin() * r, c.x + t1.cos() * r, c.y + t1.sin() * r, w, with_alpha(col, fade));
            }
        };
        match h.action {
            Action::Golpe { hit, t, .. } if t >= fight::HIT_ACTIVE[hit].0 && t < fight::HIT_ACTIVE[hit].1 + 0.06 => {
                let f = fight::facing_vec(h.facing);
                let base = f.y.atan2(f.x);
                let (r, half) = fight::HIT_ARC[hit];
                let k = ((t - fight::HIT_ACTIVE[hit].0) / (fight::HIT_ACTIVE[hit].1 - fight::HIT_ACTIVE[hit].0)).clamp(0.0, 1.0);
                // el tajo barre el arco; el segundo golpe va en sentido contrario
                let (a0, a1) = if hit == 1 { (base + half, base + half - 2.0 * half * k) } else { (base - half, base - half + 2.0 * half * k) };
                let w = if hit == 2 { 3.0 } else { 2.0 };
                arc(r * 0.85, a0, a1, gold, w);
                arc(r * 0.65, a0, a1, with_alpha(WHITE, 0.6), 1.0);
            }
            Action::Carga { t } => {
                let ready = t >= fight::CHARGE_READY;
                let pulse = ((self.time * 18.0).sin() + 1.0) * 0.5;
                let col = if ready { with_alpha(hex(0x9affc8), 0.5 + pulse * 0.4) } else { with_alpha(gold, 0.25) };
                draw_circle_lines(c.x, c.y + 6.0, 10.0 + (t / fight::CHARGE_READY).min(1.0) * 6.0, 1.0, col);
            }
            Action::Giro { t } => {
                let a = t / fight::SPIN_DUR * std::f32::consts::TAU * 1.5;
                arc(fight::SPIN_RADIUS * 0.8, a, a + 4.5, hex(0x9affc8), 3.0);
            }
            Action::Especial { t } => {
                let k = (t / fight::SPECIAL_DUR).min(1.0);
                let r = fight::SPECIAL_RADIUS * (0.3 + 0.7 * k);
                draw_circle_lines(c.x, c.y + 6.0, r, 2.0, with_alpha(hex(0x9ad8ff), 1.0 - k));
                draw_circle_lines(c.x, c.y + 6.0, r * 0.7, 1.0, with_alpha(WHITE, (1.0 - k) * 0.6));
            }
            _ => {}
        }
        if h.frenzy_t > 0.0 {
            let pulse = ((self.time * 10.0).sin() + 1.0) * 0.5;
            draw_circle_lines(c.x, c.y + 6.0, 12.0 + pulse * 2.0, 1.0, with_alpha(hex(0xff6a5a), 0.4 + pulse * 0.3));
        }
        for t in &self.ftexts {
            let a = (1.0 - t.t / 0.8).clamp(0.0, 1.0);
            let y = t.pos.y - t.t * 22.0;
            let col = if t.big { hex(0xffd23f) } else { WHITE };
            font::draw_centered(&t.text, t.pos.x + 1.0, y + 1.0, 1.0, with_alpha(BLACK, a * 0.7));
            font::draw_centered(&t.text, t.pos.x, y, 1.0, with_alpha(col, a));
        }
    }

    /// Barras del héroe en el HUD: vida, tonalli y frenesí.
    pub(super) fn draw_fight_hud(&self) {
        let h = &self.hero;
        let (x, y, w) = (8.0, 22.0, 70.0);
        let bar = |y: f32, frac: f32, col: Color, label: &str| {
            draw_rectangle(x - 1.0, y - 1.0, w + 2.0, 6.0, Color::new(0.03, 0.02, 0.05, 0.85));
            draw_rectangle(x, y, w * frac.clamp(0.0, 1.0), 4.0, col);
            font::draw(label, x + w + 4.0, y - 3.0, 1.0, with_alpha(col, 0.9));
        };
        bar(y, h.hp as f32 / h.max_hp as f32, hex(0xe0473c), &format!("{}/{}", h.hp, h.max_hp));
        bar(y + 8.0, h.tonalli / fight::TONALLI_MAX, hex(0x3fc8e0), "tonalli");
        let fr = if h.frenzy_t > 0.0 { h.frenzy_t / fight::FRENZY_TIME } else { h.frenzy / 100.0 };
        let fcol = if h.frenzy_t > 0.0 || h.frenzy >= 100.0 { hex(0xff6a5a) } else { hex(0x8a5a5a) };
        bar(y + 16.0, fr, fcol, if h.frenzy >= 100.0 && h.frenzy_t <= 0.0 { "F: frenesí" } else { "frenesí" });
    }
}

#[cfg(test)]
mod tests {
    use super::super::motion::Facing;
    use super::super::zone;
    use super::*;

    fn arena() -> World {
        World::at("arena")
    }

    fn run(w: &mut World, i: Input, frames: usize) {
        for _ in 0..frames {
            w.update(1.0 / 60.0, i);
        }
    }

    #[test]
    fn hitting_the_dummy_damages_it_once_per_swing_and_fills_the_bars() {
        let mut w = arena();
        let target = w.foes[0].center();
        // a la izquierda del muñeco, mirando hacia él
        w.hero.pos = target - FEET / 2.0 + vec2(-14.0, 0.0);
        w.hero.facing = Facing::Derecha;
        w.hero.tonalli = 0.0;
        let hp0 = w.foes[0].hp;
        run(&mut w, Input { attack: true, attack_down: true, ..Default::default() }, 1);
        run(&mut w, Input::default(), 40);
        let dealt = hp0 - w.foes[0].hp;
        assert_eq!(dealt, fight::HIT_DMG[0], "un golpe, un solo daño");
        assert!(w.hero.tonalli > 0.0 && w.hero.frenzy > 0.0);
        assert!(!w.ftexts.is_empty() || dealt > 0);
        assert!(w.foes[0].center().x > target.x, "el muñeco sale empujado");
    }

    #[test]
    fn the_autopilot_knocks_down_every_dummy() {
        let mut w = arena();
        let mut downs = 0;
        let mut prev: Vec<bool> = w.foes.iter().map(|f| f.alive()).collect();
        for f in 0..3600 {
            let i = w.auto_fight(f);
            w.update(1.0 / 60.0, i);
            for (k, foe) in w.foes.iter().enumerate() {
                if prev[k] && !foe.alive() {
                    downs += 1;
                }
                prev[k] = foe.alive();
            }
        }
        assert!(downs >= 3, "derribó {downs} muñecos");
    }

    #[test]
    fn a_perfect_dodge_slows_time_and_a_late_one_takes_damage() {
        let mut w = arena();
        w.hero.action = Action::Esquiva { t: 0.02, dir: vec2(1.0, 0.0) };
        assert_eq!(w.hurt_hero(3, w.hero_center() + vec2(10.0, 0.0)), Dodge::Perfecta);
        assert!(w.slowmo > 0.0);
        let hp = w.hero.hp;
        w.hero.action = Action::Libre;
        assert_eq!(w.hurt_hero(3, w.hero_center() + vec2(10.0, 0.0)), Dodge::Recibe);
        assert_eq!(w.hero.hp, hp - 3);
        // recién herido es invulnerable un momento
        assert_eq!(w.hurt_hero(3, w.hero_center()), Dodge::Esquivado);
        assert_eq!(w.hero.hp, hp - 3);
    }

    #[test]
    fn the_special_spends_tonalli_and_hits_all_around() {
        let mut w = arena();
        // los tres muñecos alrededor del héroe
        let c = w.hero_center();
        for (k, f) in w.foes.iter_mut().enumerate() {
            let a = k as f32 * 2.1;
            f.pos = c + vec2(a.cos(), a.sin()) * 30.0 - f.kind.size() / 2.0 + vec2(0.0, 8.0);
        }
        let t0 = w.hero.tonalli;
        run(&mut w, Input { special: true, ..Default::default() }, 1);
        run(&mut w, Input::default(), 40);
        assert_eq!(w.hero.tonalli, t0 - fight::SPECIAL_COST + fight::TONALLI_PER_HIT * 3.0);
        assert!(w.foes.iter().all(|f| f.hp < f.kind.max_hp()), "golpeó a los tres");
        let _ = zone::FEET;
    }
}
