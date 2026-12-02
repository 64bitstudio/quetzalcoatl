//! Efectos de los dones y Códices en el combate cenital (ticket 042). Las reglas (cuánto, cuándo) vienen de los
//! enganches puros de `boons.rs` y `codex.rs`; aquí se aplican al mundo: rayos, cadenas, quemaduras, mojado,
//! vendavales, escudo, renacer, proyectiles del especial, remolino, lluvia de fuego y explosiones.

use macroquad::prelude::*;

use super::fight::{self, FText};
use super::foe::Foe;
use super::gifts::{self, Gifts};
use super::stats::Attrs;
use super::world::World;
use crate::art::{hex, with_alpha};
use crate::boons::{BoonId, Curse, HitKind};
use crate::codex::CodexId;

/// Proyectil del héroe: Xiuhcóatl del especial o cuchilla de viento.
#[derive(Clone, Copy, Debug)]
pub struct HeroProj {
    pub pos: Vec2,
    pub vel: Vec2,
    pub dmg: i32,
    pub ttl: f32,
    pub burn: bool,
    /// Golpe al que pertenece (cada proyectil daña una vez a cada enemigo).
    pub swing: u32,
    /// Efectos de la habilidad que lo lanzó (080): aturdir, mojar, empujar...
    pub efectos: [Option<super::habilidades::Efecto>; 3],
}

/// Un proyectil del héroe que alcanzó a un enemigo: índice, daño, si quema, golpe, efectos y velocidad.
type ImpactoProyectil = (usize, i32, bool, u32, [Option<super::habilidades::Efecto>; 3], Vec2);

/// Efecto visual de corta vida.
#[derive(Clone, Copy, Debug)]
pub enum Fx {
    Rayo(Vec2),
    Explosion(Vec2, f32),
    Fuego(Vec2),
}

impl World {
    /// Tiempo actual de los dones: profundidad (nivel de la mazmorra) para las maldiciones.
    pub(super) fn gift_depth(&self) -> u8 {
        self.delve.as_ref().map(|d| d.d.level).unwrap_or(1)
    }

    /// Recalcula los atributos que dan los dones (vida extra, maldición de vida, maíz).
    pub fn apply_gifts(&mut self) {
        let m = self.hero.gifts.build.stat_mods(self.gift_depth());
        // en el juego anterior la vida era de corazones; aquí cada corazón vale 3
        let vida = m.max_hp_add * 3 + if self.hero.gifts.build.active_curses(self.gift_depth()).contains(&Curse::MenosVida) { -1 } else { 0 } + self.hero.gifts.maize;
        self.hero.boons = Attrs { vida, ..Attrs::default() };
        self.hero.recompute();
    }

    /// Se pierden los dones y Códices (al salir de la mazmorra o al caer).
    pub fn clear_gifts(&mut self) {
        self.hero.gifts = Gifts::default();
        self.apply_gifts();
    }

    /// Toma un don (el Espejo lo duplica si hubo esquiva perfecta).
    pub fn take_boon(&mut self, o: crate::boons::Owned) {
        let depth = self.gift_depth();
        let times = if self.hero.gifts.codices.doubles_next_boon(self.hero.gifts.mirror_pending) { 2 } else { 1 };
        self.hero.gifts.mirror_pending = false;
        for _ in 0..times {
            self.hero.gifts.build.add(o, depth);
        }
        self.apply_gifts();
        let name = crate::boons::def(o.id).name;
        self.ftexts.push(FText { pos: self.hero.pos + vec2(5.0, -34.0), text: if times == 2 { format!("{name} ×2") } else { name.to_string() }, t: 0.0, big: true });
    }

    /// Curación respetando los pactos (Noche sin luna) y el Códice del Jaguar.
    pub fn heal(&mut self, n: i32) {
        let depth = self.gift_depth();
        if !self.hero.gifts.build.can_heal(depth) || n <= 0 {
            return;
        }
        let n = self.hero.gifts.codices.heal_amount(n, (self.time * 7.3).fract());
        self.hero.hp = (self.hero.hp + n).min(self.hero.max_hp);
    }

    /// Daño de un golpe del héroe con los dones: plano, multiplicador, crítico, contraataque y aturdidos (Luna).
    pub(super) fn gift_damage(&mut self, base: i32, f: &Foe) -> (i32, bool) {
        let g = &mut self.hero.gifts;
        let m = g.build.stat_mods(self.delve.as_ref().map(|d| d.d.level).unwrap_or(1));
        g.hits += 1;
        let mut mult = m.dmg_mult * if self.hero.frenzy_t > 0.0 { fight::FRENZY_DMG } else { 1.0 };
        let roll = ((self.time * 13.7 + g.hits as f32 * 0.618).fract()).abs();
        let crit = roll < m.crit || (g.codices.has(CodexId::Obsidiana) && g.hits.is_multiple_of(5));
        if crit {
            mult *= 2.0;
        }
        if self.hero.counter_t > 0.0 {
            mult *= self.hero.counter_mult as f32;
            self.hero.counter_t = 0.0;
        }
        if g.codices.has(CodexId::Luna) && f.stunned() {
            mult *= 2.0;
        }
        // grito de guerra del águila
        mult *= self.war_cry_mult();
        let flat = m.melee_flat + if m.melee_burn { 1 } else { 0 };
        (fight::damage(base + flat, self.hero.fuerza, mult, f.kind.defense()), crit)
    }

    /// Efectos al acertar un golpe (rayo del remate, cadena, mojar, quemar, aturdir, cuchilla de viento).
    pub(super) fn on_hit_effects(&mut self, target: usize, finisher: bool, spin: bool) {
        let depth = self.gift_depth();
        let roll = ((self.time * 31.1 + target as f32 * 0.37).fract()).abs();
        let kind = if finisher { HitKind::Finisher } else { HitKind::Normal };
        let hit = self.hero.gifts.build.on_hit(kind, roll);
        let m = self.hero.gifts.build.stat_mods(depth);
        let burn_dmg = 1 + m.burn_mult_add;
        let tpos = self.foes[target].center();
        if m.melee_burn {
            self.foes[target].ignite(3.0, burn_dmg);
        }
        if hit.wet {
            self.foes[target].wet = 4.0;
        }
        if let Some(d) = hit.lightning {
            self.bolt(target, d, hit.wet_bonus, hit.burning_bolts, burn_dmg);
        }
        if let Some((d, n)) = hit.chain {
            let mut near: Vec<usize> = (0..self.foes.len()).filter(|&i| i != target && self.foes[i].hittable() && (self.foes[i].center() - tpos).length() < 56.0).collect();
            near.sort_by(|a, b| (self.foes[*a].center() - tpos).length().total_cmp(&(self.foes[*b].center() - tpos).length()));
            for i in near.into_iter().take(n) {
                self.bolt(i, d, hit.wet_bonus, hit.burning_bolts, burn_dmg);
            }
        }
        if finisher && self.hero.gifts.codices.finisher_launches() {
            self.foes[target].stun(0.6);
        }
        if finisher && self.hero.gifts.codices.has(CodexId::Ehecatl) {
            let d = fight::facing_vec(self.hero.facing);
            self.hero_projs.push(HeroProj { pos: self.hero_center() + vec2(0.0, -6.0), vel: d * 220.0, dmg: 3, ttl: 0.6, burn: false, swing: self.hero.swing + 10_000, efectos: [None; 3] });
        }
        if spin {
            let slam = self.hero.gifts.build.on_slam();
            let launch = self.hero.gifts.build.on_launch();
            if slam.burn {
                self.foes[target].ignite(3.0, burn_dmg);
            }
            if let Some(d) = launch.snakes {
                self.foes[target].hurt_by_effect(d);
            }
        }
    }

    /// Rayo sobre un enemigo (con el bono de mojado y la quemadura de Lluvia de fuego).
    fn bolt(&mut self, i: usize, dmg: i32, wet_bonus: f32, burns: bool, burn_dmg: i32) {
        let f = &mut self.foes[i];
        let d = if f.wet > 0.0 { (dmg as f32 * wet_bonus).round() as i32 } else { dmg };
        f.hurt_by_effect(d);
        if burns {
            f.ignite(3.0, burn_dmg);
        }
        let p = f.body();
        self.fx.push((Fx::Rayo(p), 0.25));
        self.ftexts.push(FText { pos: p + vec2(0.0, -10.0), text: d.to_string(), t: 0.0, big: false });
    }

    /// Radio y daño extra del giro cargado (Clavado sísmico) y jalón (Vendaval de tierra).
    pub(super) fn spin_mods(&mut self) -> (f32, i32) {
        let slam = self.hero.gifts.build.on_slam();
        let launch = self.hero.gifts.build.on_launch();
        if let Some(area) = launch.area {
            let c = self.hero_center();
            for f in self.foes.iter_mut().filter(|f| f.hittable()) {
                let d = c - f.center();
                if d.length() < area + 20.0 && d.length() > 12.0 {
                    f.vel = d.normalize() * 120.0;
                }
            }
        }
        (slam.radius_mult, slam.extra_dmg)
    }

    /// Al empezar una esquiva: vendaval, cortes, huracán, ráfaga del Colibrí y costo del Viento.
    pub(super) fn on_dodge_start(&mut self) {
        let od = self.hero.gifts.build.on_dodge(false);
        let c = self.hero_center();
        let mut hits: Vec<(usize, i32)> = Vec::new();
        if let Some(d) = od.gust {
            for (i, f) in self.foes.iter().enumerate() {
                if f.hittable() && (f.center() - c).length() < 32.0 {
                    hits.push((i, d));
                }
            }
            self.fx.push((Fx::Explosion(c, 32.0), 0.25));
        }
        if self.hero.gifts.codices.has(CodexId::Colibri) {
            for (i, f) in self.foes.iter().enumerate() {
                if f.hittable() && (f.center() - c).length() < 24.0 {
                    hits.push((i, 2));
                }
            }
        }
        for (i, d) in hits {
            self.foes[i].hurt_by_effect(d);
        }
        if let Some(d) = od.storm {
            let near: Vec<usize> = (0..self.foes.len()).filter(|&i| self.foes[i].hittable() && (self.foes[i].center() - c).length() < 64.0).take(3).collect();
            for i in near {
                self.bolt(i, d, 1.0, false, 1);
            }
        }
        self.hero.dodge_cut = od.cut;
        self.hero.dodge_cut_hit.clear();
        if self.hero.gifts.codices.has(CodexId::Viento) {
            self.hero.tonalli = (self.hero.tonalli - self.hero.gifts.codices.dash_cost()).max(0.0);
        }
    }

    /// Cortes de la Ráfaga cortante: a quien se atraviese durante la esquiva.
    pub(super) fn dodge_cuts(&mut self) {
        let Some(d) = self.hero.dodge_cut else { return };
        if !matches!(self.hero.action, fight::Action::Esquiva { .. }) {
            return;
        }
        let c = self.hero_center();
        for i in 0..self.foes.len() {
            if self.foes[i].hittable() && (self.foes[i].center() - c).length() < 12.0 && !self.hero.dodge_cut_hit.contains(&i) {
                self.hero.dodge_cut_hit.push(i);
                self.foes[i].hurt_by_effect(d);
            }
        }
    }

    /// Esquiva perfecta: tonalli y contraataque (Esquiva divina) y el Espejo.
    pub(super) fn on_perfect_dodge(&mut self) {
        let od = self.hero.gifts.build.on_dodge(true);
        let max = self.hero.tonalli_max();
        self.hero.tonalli = fight::gain(self.hero.tonalli, od.energy, max);
        self.hero.counter_t = 1.2;
        self.hero.counter_mult = od.counter_mult;
        if self.hero.gifts.codices.has(CodexId::Espejo) {
            self.hero.gifts.mirror_pending = true;
        }
    }

    /// Al usar el especial: Xiuhcóatl (una o dos), remolino y lluvia de fuego.
    pub(super) fn on_special_start(&mut self) {
        let b = &self.hero.gifts.build;
        let m = b.stat_mods(self.gift_depth());
        let c = self.hero_center() + vec2(0.0, -6.0);
        let d = fight::facing_vec(self.hero.facing);
        if b.has(BoonId::SerpienteDeFuego) {
            let angles: &[f32] = if b.has(BoonId::SerpienteDoble) { &[-0.25, 0.25] } else { &[0.0] };
            for a in angles {
                let v = vec2(d.x * a.cos() - d.y * a.sin(), d.x * a.sin() + d.y * a.cos()) * 170.0;
                self.hero_projs.push(HeroProj { pos: c, vel: v, dmg: 3 + m.fire_flat, ttl: 0.9, burn: true, swing: self.hero.swing + 20_000, efectos: [None; 3] });
            }
        }
        if b.has(BoonId::Torbellino) {
            self.whirl_t = 3.0;
        }
        if b.has(BoonId::FuegoNuevo) {
            for k in 1..=3 {
                let p = c + d * (22.0 * k as f32);
                self.fire_rain.push((p, 0.35 + k as f32 * 0.12));
            }
        }
    }

    /// Al recibir un golpe: escudo de jade, maldiciones y Códice del Jaguar. Devuelve el daño final (0 si el escudo
    /// lo absorbió) y si el golpe debe frenar al héroe.
    pub(super) fn gift_hurt(&mut self, dmg: i32) -> (i32, bool) {
        let depth = self.gift_depth();
        let m = self.hero.gifts.build.stat_mods(depth);
        if m.shield && self.hero.gifts.shield_cd <= 0.0 {
            self.hero.gifts.shield_cd = 8.0;
            self.ftexts.push(FText { pos: self.hero.pos + vec2(5.0, -30.0), text: "escudo".into(), t: 0.0, big: false });
            return (0, false);
        }
        let oh = self.hero.gifts.build.on_hurt(dmg, depth);
        if oh.lose_whole_combo {
            self.hero.frenzy = 0.0;
        }
        self.room_hurt = true;
        (oh.dmg, !self.hero.gifts.codices.keeps_combo_on_hurt())
    }

    /// Renacer: al caer en la mazmorra, una vez.
    pub fn try_rebirth(&mut self) -> bool {
        if self.delve.is_some() && self.hero.gifts.build.has(BoonId::Renacer) && !self.hero.gifts.reborn {
            self.hero.gifts.reborn = true;
            self.hero.hp = (self.hero.max_hp / 2).max(1);
            self.notice = Some(("Coatlicue te devuelve a la vida.".into(), super::world::NOTICE_TIME));
            self.hero.safe_t = 2.0;
            return true;
        }
        false
    }

    /// Al morir un enemigo: curaciones, tonalli, rayo de la Lluvia, frenesí del Fuego Nuevo y explosión de la
    /// Combustión.
    pub(super) fn on_kill_effects(&mut self, pos: Vec2, burning: bool) {
        let roll = ((self.time * 17.9 + pos.x * 0.01).fract()).abs();
        let ok = self.hero.gifts.build.on_kill(roll);
        if ok.heal > 0 {
            self.heal(2);
        }
        if self.hero.gifts.build.has(BoonId::SangrePreciosa) {
            let max = self.hero.tonalli_max();
            self.hero.tonalli = fight::gain(self.hero.tonalli, 10.0, max);
            if roll < 0.25 {
                self.heal(1);
            }
        }
        if self.hero.gifts.codices.bolt_on_kill() {
            if let Some(i) = (0..self.foes.len()).filter(|&i| self.foes[i].hittable()).min_by(|a, b| (self.foes[*a].center() - pos).length().total_cmp(&(self.foes[*b].center() - pos).length())) {
                self.bolt(i, 3, 1.0, false, 1);
            }
        }
        if self.hero.gifts.codices.has(CodexId::FuegoNuevo) && self.hero.frenzy_t > 0.0 {
            self.hero.frenzy_t += 1.0;
        }
        if burning && self.hero.gifts.build.has(BoonId::Combustion) {
            for f in self.foes.iter_mut().filter(|f| f.hittable() && (f.center() - pos).length() < 30.0) {
                f.hurt_by_effect(3);
            }
            self.fx.push((Fx::Explosion(pos, 30.0), 0.3));
        }
    }

    /// Un cuadro de los efectos persistentes: proyectiles, remolino, lluvia de fuego, escudo y Humo negro.
    pub(super) fn update_gift_fx(&mut self, dt: f32) {
        let g = &mut self.hero.gifts;
        g.shield_cd = (g.shield_cd - dt).max(0.0);
        self.hero.counter_t = (self.hero.counter_t - dt).max(0.0);
        // Humo negro: el frenesí cura
        if self.hero.frenzy_t > 0.0 && self.hero.gifts.build.has(BoonId::HumoNegro) {
            self.humo_t += dt;
            if self.humo_t >= 2.0 {
                self.humo_t = 0.0;
                self.heal(1);
            }
        }
        // proyectiles del héroe
        let mut hits: Vec<ImpactoProyectil> = Vec::new();
        for p in self.hero_projs.iter_mut() {
            p.pos += p.vel * dt;
            p.ttl -= dt;
            let t = ((p.pos.x / super::motion::TS).floor() as i32, (p.pos.y / super::motion::TS).floor() as i32);
            if super::motion::Grid::solid(&super::foe::Air(&self.zone), t.0, t.1) {
                p.ttl = 0.0;
                continue;
            }
            for (i, f) in self.foes.iter().enumerate() {
                if f.hittable() && (f.body() - p.pos).length() < 9.0 && f.last_swing != p.swing {
                    hits.push((i, p.dmg, p.burn, p.swing, p.efectos, p.vel));
                }
            }
        }
        for (i, d, burn, swing, efectos, vel) in hits {
            self.foes[i].last_swing = swing;
            self.foes[i].hurt_by_effect(d);
            let efectos: Vec<super::habilidades::Efecto> = efectos.iter().flatten().copied().collect();
            if let Some(f) = efectos.iter().find_map(|e| if let super::habilidades::Efecto::Empujar(f) = e { Some(*f) } else { None }) {
                self.foes[i].vel = vel.normalize_or_zero() * f;
            }
            super::habilidades::aplicar(&mut self.foes[i], &efectos);
            if burn {
                self.foes[i].ignite(3.0, 1 + self.hero.gifts.build.stat_mods(1).burn_mult_add);
            }
            let p = self.foes[i].body();
            self.ftexts.push(FText { pos: p + vec2(0.0, -10.0), text: d.to_string(), t: 0.0, big: false });
        }
        self.hero_projs.retain(|p| p.ttl > 0.0);
        // remolino del Torbellino
        if self.whirl_t > 0.0 {
            self.whirl_t -= dt;
            self.whirl_tick += dt;
            if self.whirl_tick >= 0.3 {
                self.whirl_tick = 0.0;
                let c = self.hero_center();
                for f in self.foes.iter_mut().filter(|f| f.hittable() && (f.center() - c).length() < 28.0) {
                    f.hurt_by_effect(1);
                }
            }
        }
        // lluvia de fuego: cae tras su retraso
        let mut landed = Vec::new();
        for (p, t) in self.fire_rain.iter_mut() {
            *t -= dt;
            if *t <= 0.0 {
                landed.push(*p);
            }
        }
        self.fire_rain.retain(|(_, t)| *t > 0.0);
        for p in landed {
            for f in self.foes.iter_mut().filter(|f| f.hittable() && (f.center() - p).length() < 16.0) {
                f.hurt_by_effect(4);
                f.ignite(2.0, 1);
            }
            self.fx.push((Fx::Fuego(p), 0.35));
        }
        for (_, t) in self.fx.iter_mut() {
            *t -= dt;
        }
        self.fx.retain(|(_, t)| *t > 0.0);
    }

    /// Dibujo de los efectos de los dones (cámara de mundo).
    pub(super) fn draw_gift_fx(&self) {
        for f in self.foes.iter().filter(|f| f.alive()) {
            let b = f.body();
            if f.burn > 0.0 {
                for k in 0..3 {
                    let ph = self.time * 9.0 + k as f32 * 2.1;
                    draw_circle(b.x - 3.0 + k as f32 * 3.0, b.y - 6.0 - (ph.sin() + 1.0) * 2.0, 1.2, with_alpha(hex(0xff8a20), 0.8));
                }
            }
            if f.wet > 0.0 {
                let y = b.y - 10.0 + ((self.time * 3.0).fract()) * 10.0;
                draw_rectangle(b.x + 4.0, y, 0.6, 2.0, with_alpha(hex(0x6fb3ff), 0.8));
            }
        }
        for p in &self.hero_projs {
            let d = p.vel.normalize_or_zero();
            for k in 0..5 {
                let q = p.pos - d * k as f32 * 3.0;
                let col = if p.burn { [hex(0xfff4a0), hex(0xffd23f), hex(0xffb020), hex(0xff6a10), hex(0xd8343a)][k] } else { with_alpha(hex(0xd8ecff), 1.0 - k as f32 * 0.18) };
                draw_circle(q.x, q.y, 2.4 - k as f32 * 0.35, col);
            }
        }
        if self.whirl_t > 0.0 {
            let c = self.hero_center();
            for k in 0..3 {
                let a = self.time * 8.0 + k as f32 * 2.1;
                draw_circle_lines(c.x, c.y - 2.0, 18.0 + k as f32 * 4.0, 0.6, with_alpha(hex(0xd8ecff), 0.5));
                draw_circle(c.x + a.cos() * 22.0, c.y - 2.0 + a.sin() * 10.0, 1.5, hex(0xffffff));
            }
        }
        for (p, t) in &self.fire_rain {
            draw_circle_lines(p.x, p.y, 10.0 + t * 10.0, 0.6, with_alpha(hex(0xff6a10), 0.7));
        }
        for (fx, t) in &self.fx {
            match *fx {
                Fx::Rayo(p) => {
                    let mut prev = p + vec2(0.0, -70.0);
                    for k in 1..=6 {
                        let q = p + vec2(((k * 37) % 7) as f32 - 3.0, -70.0 + k as f32 * 70.0 / 6.0);
                        draw_line(prev.x, prev.y, q.x, q.y, 1.2, with_alpha(hex(0xf0f4ff), t * 4.0));
                        prev = q;
                    }
                }
                Fx::Explosion(p, r) => draw_circle(p.x, p.y, r * (1.0 - t * 2.0).max(0.2), with_alpha(hex(0xffb050), t * 2.0)),
                Fx::Fuego(p) => {
                    for k in 0..5 {
                        draw_circle(p.x + (k as f32 - 2.0) * 3.0, p.y - k as f32 * 2.0, 4.0, with_alpha(hex(0xff6a10), t * 2.5));
                    }
                }
            }
        }
        // escudo de jade listo
        if self.hero.gifts.build.has(BoonId::EscudoDeJade) && self.hero.gifts.shield_cd <= 0.0 {
            let c = self.hero_center();
            draw_circle_lines(c.x, c.y - 8.0, 12.0, 0.5, with_alpha(hex(0x3ec9a0), 0.6));
        }
    }
}

/// Texto corto del Códice para avisos.
pub fn codex_notice(c: CodexId) -> String {
    format!("{}: {}", c.name(), gifts::codex_adaptation(c).1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boons::{Owned, Rarity};
    use crate::rpg::dungeon::RoomKind;
    use crate::rpg::foe::FoeKind;
    use crate::rpg::world::{Input, FEET};
    use crate::rpg::{rooms, zone};

    fn give(w: &mut World, id: BoonId) {
        w.take_boon(Owned { id, rarity: Rarity::Comun });
    }

    /// Mazmorra de nivel 3 con el héroe solo y enemigos donde se pidan.
    fn arena(foes: &[(FoeKind, Vec2)]) -> World {
        let mut w = World::new();
        w.flags.insert("semilla".into(), 5);
        w.enter_dungeon(3);
        w.foes.clear();
        w.pickups.clear();
        w.traps.clear();
        let c = w.hero_center();
        for (k, off) in foes {
            w.foes.push(Foe::new(*k, c + *off - k.size() / 2.0));
        }
        w
    }

    fn step(w: &mut World, i: Input, n: usize) {
        for _ in 0..n {
            w.update(1.0 / 60.0, i);
        }
    }

    #[test]
    fn the_lightning_of_tlaloc_strikes_on_the_finisher_and_chains_wet_targets() {
        let mut w = arena(&[(FoeKind::Esqueleto, vec2(14.0, 0.0)), (FoeKind::Esqueleto, vec2(40.0, 0.0))]);
        give(&mut w, BoonId::RayoDeTlaloc);
        give(&mut w, BoonId::Diluvio);
        w.foes[1].wet = 4.0;
        let hp1 = w.foes[1].hp;
        // el rayo del remate sobre el primero
        w.foes[0].wet = 4.0;
        let hp0 = w.foes[0].hp;
        w.on_hit_effects(0, true, false);
        let rayo = crate::boons::value(BoonId::RayoDeTlaloc, Rarity::Comun);
        let bonus = 1.0 + crate::boons::value(BoonId::Diluvio, Rarity::Comun) as f32 / 100.0;
        assert_eq!(hp0 - w.foes[0].hp, (rayo as f32 * bonus).round() as i32, "rayo con bono de mojado");
        // un golpe normal no llama rayo
        let hp0 = w.foes[0].hp;
        w.on_hit_effects(0, false, false);
        assert_eq!(w.foes[0].hp, hp0);
        assert_eq!(w.foes[1].hp, hp1, "sin Tormenta encadenada no salta");
    }

    #[test]
    fn burning_ticks_and_combustion_makes_the_burning_dead_explode() {
        let mut w = arena(&[(FoeKind::Esqueleto, vec2(30.0, 0.0)), (FoeKind::Esqueleto, vec2(40.0, 0.0))]);
        give(&mut w, BoonId::FiloArdiente);
        give(&mut w, BoonId::Combustion);
        w.on_hit_effects(0, false, false);
        assert!(w.foes[0].burn > 0.0, "Filo ardiente quema");
        let hp = w.foes[0].hp;
        for f in w.foes.iter_mut() {
            f.state = crate::rpg::foe::State::Aturdido { t: -99.0 };
        }
        step(&mut w, Input::default(), 70);
        assert!(w.foes[0].hp < hp, "la quemadura hace daño con el tiempo");
        // muere quemándose: el vecino recibe la explosión
        let hp_next = w.foes[1].hp;
        w.foes[0].hurt_by_effect(999);
        step(&mut w, Input::default(), 2);
        assert!(w.foes[1].hp <= hp_next - 3, "explosión de la Combustión");
    }

    #[test]
    fn dodging_with_the_wind_hurts_whoever_is_near() {
        let mut w = arena(&[(FoeKind::Esqueleto, vec2(18.0, 0.0)), (FoeKind::Esqueleto, vec2(90.0, 0.0))]);
        give(&mut w, BoonId::PasoDelViento);
        let (near, far) = (w.foes[0].hp, w.foes[1].hp);
        step(&mut w, Input { dodge: true, ..Default::default() }, 1);
        assert!(w.foes[0].hp < near, "el vendaval alcanza al cercano");
        assert_eq!(w.foes[1].hp, far, "no al lejano");
    }

    #[test]
    fn the_jade_shield_absorbs_one_hit_and_rebirth_saves_you_once() {
        let mut w = arena(&[]);
        give(&mut w, BoonId::EscudoDeJade);
        let hp = w.hero.hp;
        w.hurt_hero(5, w.hero_center() + vec2(10.0, 0.0));
        assert_eq!(w.hero.hp, hp, "el escudo absorbe");
        w.hero.safe_t = 0.0;
        w.hurt_hero(5, w.hero_center() + vec2(10.0, 0.0));
        assert!(w.hero.hp < hp, "el siguiente golpe entra (recargando)");
        give(&mut w, BoonId::Renacer);
        w.hero.hp = 0;
        step(&mut w, Input::default(), 1);
        assert!(w.dead.is_none() && w.hero.hp > 0, "renace");
        // la segunda vez, con todo el grupo caído (si no, Xólotl tomaría el mando)
        w.party.members[0].take(999);
        w.hero.hp = 0;
        step(&mut w, Input::default(), 1);
        assert!(w.dead.is_some(), "solo una vez");
    }

    #[test]
    fn jade_skin_adds_life_and_pacts_bring_their_curses() {
        let mut w = arena(&[]);
        let base = w.hero.max_hp;
        give(&mut w, BoonId::PielDeJade);
        assert_eq!(w.hero.max_hp, base + crate::boons::value(BoonId::PielDeJade, Rarity::Comun) * 3);
        let mut w = arena(&[]);
        give(&mut w, BoonId::EspejoHumeante);
        let hp = w.hero.hp;
        w.hurt_hero(3, w.hero_center() + vec2(10.0, 0.0));
        assert_eq!(hp - w.hero.hp, 4, "Espejo humeante: +1 de daño recibido");
        let f = Foe::new(FoeKind::Esqueleto, Vec2::ZERO);
        let plain = crate::rpg::fight::damage(4, w.hero.fuerza, 1.0, 0);
        let (d, _) = w.gift_damage(4, &f);
        assert!(d >= (plain as f32 * 1.6).round() as i32 - 1, "+60% de daño");
    }

    #[test]
    fn the_obsidian_codex_makes_every_fifth_hit_critical_and_the_moon_doubles_on_stunned() {
        let mut w = arena(&[]);
        w.hero.gifts.codices.add(CodexId::Obsidiana);
        let f = Foe::new(FoeKind::Esqueleto, Vec2::ZERO);
        let crits: Vec<bool> = (0..10).map(|_| w.gift_damage(4, &f).1).collect();
        assert!(crits[4] && crits[9], "el quinto y el décimo son críticos");
        let mut w = arena(&[]);
        w.hero.gifts.codices.add(CodexId::Luna);
        let mut f = Foe::new(FoeKind::Esqueleto, Vec2::ZERO);
        f.stun(1.0);
        assert_eq!(w.gift_damage(4, &f).0, crate::rpg::fight::damage(4, w.hero.fuerza, 2.0, 0), "doble contra aturdidos");
    }

    #[test]
    fn the_gift_room_offers_a_boon_and_leaving_the_dungeon_loses_it() {
        let mut w = World::new();
        w.flags.insert("semilla".into(), 11);
        w.enter_dungeon(2);
        let d = w.delve.as_ref().unwrap().d.clone();
        let don = (0..d.rooms.len()).find(|&i| d.rooms[i].kind == RoomKind::Don).unwrap();
        w.enter(&rooms::room_id(2, don), b'A');
        let shrine = w.pickups.iter().find(|p| p.kind == b'Q').copied().expect("ofrenda en la sala");
        w.hero.pos = shrine.center() - FEET / 2.0;
        step(&mut w, Input::default(), 1);
        assert!(w.offer.is_some(), "se abre la oferta del dios");
        w.offer_input(crate::rpg::menu::MenuInput::Accept);
        assert_eq!(w.hero.gifts.build.owned.len(), 1);
        assert!(w.pickups.iter().all(|p| p.kind != b'Q'), "una ofrenda por sala");
        // volver a la sala no la repone
        w.enter(&rooms::room_id(2, d.entrance), b'A');
        w.enter(&rooms::room_id(2, don), b'A');
        assert!(w.pickups.iter().all(|p| p.kind != b'Q'));
        // salir a Tamoanchan pierde los dones
        w.enter(zone::MUNDO, b'A');
        assert!(w.hero.gifts.build.owned.is_empty());
        let _ = zone::FEET;
    }

    #[test]
    fn clearing_a_challenge_room_grants_a_codex() {
        let mut w = World::new();
        w.flags.insert("semilla".into(), 4);
        w.enter_dungeon(3);
        let d = w.delve.as_ref().unwrap().d.clone();
        let reto = (0..d.rooms.len()).find(|&i| d.rooms[i].kind == RoomKind::Reto).unwrap();
        w.enter(&rooms::room_id(3, reto), b'A');
        assert!(!w.foes.is_empty());
        w.traps.clear();
        for f in w.foes.iter_mut() {
            f.hidden = false;
            f.hurt_by_effect(9999);
        }
        step(&mut w, Input::default(), 60);
        assert_eq!(w.hero.gifts.codices.owned.len(), 1, "el reto da un Códice");
    }
}
