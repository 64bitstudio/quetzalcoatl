//! El combate dentro del mundo cenital (ticket 032): acciones del héroe, golpes contra los enemigos, daño al
//! héroe con esquiva perfecta, números de daño y efectos. La lógica de reglas vive en `fight.rs`.

use macroquad::prelude::*;

use super::fight::{self, Action, Dodge, FText};
use super::foe::{Air, Event, Received};
use super::motion::{self, Grid, TS};
use super::traps::{Phase, TrapEvent, TrapKind};
use super::world::{Input, Proj, World, FEET};
use super::zone::Cell;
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
                let m = h.gifts.build.stat_mods(1);
                h.dodge_cd = if h.gifts.codices.has(crate::codex::CodexId::Viento) { fight::DODGE_DUR } else { fight::DODGE_DUR + fight::DODGE_COOLDOWN * m.dash_cd_mult };
                self.on_dodge_start();
            } else if input.special && h.action == Action::Libre {
                if let Some(t) = fight::spend(h.tonalli, fight::SPECIAL_COST) {
                    h.tonalli = t;
                    h.action = Action::Especial { t: 0.0 };
                    self.on_special_start();
                }
            } else if input.frenzy && h.frenzy >= 100.0 && h.frenzy_t <= 0.0 {
                h.frenzy = 0.0;
                h.frenzy_t = if h.gifts.build.has(crate::boons::BoonId::HumoNegro) { 12.0 } else { fight::FRENZY_TIME };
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
        let Some((o, dir, mut r, half, mut base, knock, heavy)) = self.active_strike() else { return };
        let spin = matches!(self.hero.action, Action::Giro { .. });
        let finisher = matches!(self.hero.action, Action::Golpe { hit: 2, .. });
        if spin {
            let (rm, extra) = self.spin_mods();
            r *= rm;
            base += extra;
        }
        let swing = self.hero.swing;
        let mut landed = 0;
        let from = self.hero_center();
        let targets: Vec<usize> = (0..self.foes.len()).filter(|&i| self.foes[i].hittable() && self.foes[i].last_swing != swing && fight::in_arc(o, dir, self.foes[i].body(), r + 4.0, half)).collect();
        for i in targets {
            let (dmg, crit) = {
                let f = self.foes[i].clone();
                self.gift_damage(base, &f)
            };
            let f = &mut self.foes[i];
            let push = (f.center() - (o + vec2(0.0, 6.0))).normalize_or(dir) * knock;
            match f.receive(dmg, push, swing, heavy, from) {
                Received::Bloqueo => self.ftexts.push(FText { pos: f.body() + vec2(0.0, -8.0), text: "bloqueo".into(), t: 0.0, big: false }),
                Received::Rompe => {
                    self.ftexts.push(FText { pos: f.body() + vec2(0.0, -8.0), text: "¡guardia rota!".into(), t: 0.0, big: true });
                    landed += 1;
                }
                Received::Dano => {
                    let text = if crit { format!("{dmg}!") } else { dmg.to_string() };
                    self.ftexts.push(FText { pos: f.body() + vec2(0.0, -8.0), text, t: 0.0, big: heavy || crit });
                    landed += 1;
                    self.on_hit_effects(i, finisher, spin);
                }
            }
        }
        if landed > 0 {
            let night = self.hero.gifts.build.has(crate::boons::BoonId::NocheSinLuna);
            let h = &mut self.hero;
            h.tonalli = fight::gain(h.tonalli, fight::TONALLI_PER_HIT * landed as f32 * if h.frenzy_t > 0.0 { 2.0 } else { 1.0 }, h.tonalli_max());
            if h.frenzy_t <= 0.0 {
                h.frenzy = (h.frenzy + fight::FRENZY_PER_HIT * landed as f32 * if night { 2.0 } else { 1.0 }).min(100.0);
            }
            self.hitstop = if heavy { fight::HITSTOP_HEAVY } else { fight::HITSTOP };
            self.shake = self.shake.max(if heavy { 2.5 } else { 1.0 });
        }
    }

    /// Compañeros: IA, golpes contra los enemigos, levantarse tras el combate y orden con G.
    pub(super) fn update_allies(&mut self, dt: f32, input: &Input) {
        if input.order {
            let next = self.party.active.first().map(|&i| self.party.members[i].order.next()).unwrap_or_default();
            self.party.order_all(next);
            self.notice = Some((format!("Orden al grupo: {}", next.name()), super::world::NOTICE_TIME));
        }
        // si el compañero al mando cae, el mando pasa a Quetzalcóatl o a otro en pie
        if let Some(l) = self.leader {
            if self.party.members[l].down() || !self.party.active.contains(&l) {
                self.leader = if self.hero_down { self.standing_ally() } else { None };
            }
        }
        let leader = self.leader_center();
        let lf = match self.leader {
            Some(l) => fight::facing_vec(self.party.members[l].facing),
            None => fight::facing_vec(self.hero.facing),
        };
        let foes: Vec<(Vec2, bool)> = self.foes.iter().map(|f| (f.center(), f.hittable() && f.kind != super::foe::FoeKind::Muneco)).collect();
        let fighting = foes.iter().any(|(p, alive)| *alive && (*p - leader).length() < 140.0);
        let busy = self.fade.busy();
        self.war_cry = (self.war_cry - dt).max(0.0);
        // el grupo en pie, para que Cihuacóatl sepa a quién curar
        let mut members: Vec<(super::party::Who, Vec2, i32, i32)> = Vec::new();
        if !self.hero_down {
            members.push((super::party::Who::Heroe, self.hero_center(), self.hero.hp, self.hero.max_hp));
        }
        for &i in &self.party.active {
            let m = &self.party.members[i];
            if !m.down() {
                members.push((super::party::Who::Ally(i), m.center(), m.hp, m.max_hp));
            }
        }
        let mut events = Vec::new();
        let mut slot = 0;
        for &i in &self.party.active.clone() {
            let a = &mut self.party.members[i];
            let ev = if self.leader == Some(i) {
                // al mando: lo mueve el jugador
                let dir = if busy { Vec2::ZERO } else { motion::input_dir(input.left, input.right, input.up, input.down) };
                let v = super::party::View { leader, leader_facing: lf, foes: &foes, zone: &self.zone, slot: 0, members: &members };
                a.control(dir, input.attack && !busy, &v, dt)
            } else {
                // los demás siguen al que lleve el mando (Quetzalcóatl incluido)
                let v = super::party::View { leader, leader_facing: lf, foes: &foes, zone: &self.zone, slot, members: &members };
                slot += 1;
                a.think(&v, dt)
            };
            events.extend(ev.into_iter().map(|e| (a.center(), e)));
            // tras el combate, los caídos se levantan
            if a.down() && !fighting {
                a.get_up();
            }
        }
        if self.hero_down && !fighting {
            self.hero_down = false;
            self.hero.hp = (self.hero.max_hp * 3 / 10).max(1);
            self.hero.safe_t = 1.0;
            self.notice = Some(("Quetzalcóatl se levanta".into(), super::world::NOTICE_TIME));
        }
        // el compañero al mando también cruza las salidas caminando hacia ellas
        if let Some(l) = self.leader {
            let a = &self.party.members[l];
            let moving = motion::input_dir(input.left, input.right, input.up, input.down) != Vec2::ZERO;
            if let Cell::Salida(x) = self.zone.cell_under(a.pos) {
                if moving && !busy && !self.sealed() {
                    if let Some((to, at)) = self.zone.exits.get(&x) {
                        self.fade = super::zone::Fade::Sale(0.0, to.clone(), *at);
                    }
                }
            }
        }
        for (from, e) in events {
            self.apply_ally_event(from, e);
        }
    }

    /// Multiplicador de daño del grito de guerra (1 si no está activo).
    pub fn war_cry_mult(&self) -> f32 {
        if self.war_cry > 0.0 {
            1.0 + self.war_cry_pct as f32 / 100.0
        } else {
            1.0
        }
    }

    /// Aplica lo que pide un compañero (golpes, dardos y habilidades, ticket 047).
    pub(super) fn apply_ally_event(&mut self, from: Vec2, e: super::party::AllyEvent) {
        use super::party::{AllyEvent as E, Who};
        let mult = self.war_cry_mult();
        match e {
            E::Golpe { target, dmg } => {
                self.ally_swing += 1;
                let swing = 50_000 + self.ally_swing;
                let Some(f) = self.foes.get_mut(target) else { return };
                if !f.hittable() {
                    return;
                }
                let push = (f.center() - from).normalize_or_zero() * 50.0;
                let dmg = fight::damage(dmg, 0, mult, f.kind.defense());
                if f.receive(dmg, push, swing, false, from) == Received::Dano {
                    let shown = f.cursed(dmg);
                    self.ftexts.push(FText { pos: f.body() + vec2(0.0, -8.0), text: shown.to_string(), t: 0.0, big: false });
                }
            }
            E::Dardo { from, to, dmg } => {
                self.ally_swing += 1;
                let d = (to - from).normalize_or(vec2(1.0, 0.0));
                let dmg = ((dmg as f32) * mult).round() as i32;
                self.hero_projs.push(super::gift_fx::HeroProj { pos: from + vec2(0.0, -6.0), vel: d * 200.0, dmg, ttl: 0.6, burn: false, swing: 60_000 + self.ally_swing, efectos: [None; 3] });
            }
            E::Aturde { c, r, secs } => {
                for f in self.foes.iter_mut().filter(|f| f.hittable() && (f.center() - c).length() <= r) {
                    f.stun(secs);
                }
                self.fx.push((super::gift_fx::Fx::Explosion(c, r), 0.3));
            }
            E::Onda { c, r, dmg } => {
                let dmg = ((dmg as f32) * mult).round() as i32;
                let mut texts = Vec::new();
                for f in self.foes.iter_mut().filter(|f| f.hittable() && (f.center() - c).length() <= r) {
                    texts.push((f.body(), f.cursed(dmg)));
                    f.hurt_by_effect(dmg);
                }
                for (p, d) in texts {
                    self.ftexts.push(FText { pos: p + vec2(0.0, -8.0), text: d.to_string(), t: 0.0, big: false });
                }
                self.fx.push((super::gift_fx::Fx::Explosion(c, r), 0.3));
            }
            E::Cura { who, pct } => {
                let (pos, n) = match who {
                    Who::Heroe => {
                        let n = (self.hero.max_hp * pct / 100).max(1);
                        let before = self.hero.hp;
                        self.heal(n);
                        (self.hero_center(), self.hero.hp - before)
                    }
                    Who::Ally(i) => {
                        let m = &mut self.party.members[i];
                        let n = (m.max_hp * pct / 100).max(1);
                        let before = m.hp;
                        m.hp = (m.hp + n).min(m.max_hp);
                        (m.center(), m.hp - before)
                    }
                };
                self.ftexts.push(FText { pos: pos + vec2(-4.0, -30.0), text: format!("+{n}"), t: 0.0, big: false });
            }
            E::Grito { pct, secs } => {
                self.war_cry = secs;
                self.war_cry_pct = pct;
                self.notice = Some((format!("¡Grito de guerra! +{pct}% de daño"), super::world::NOTICE_TIME));
            }
            E::Maldice { target, pct, secs } => {
                if let Some(f) = self.foes.get_mut(target) {
                    f.curse_for(pct, secs);
                    let p = f.body();
                    self.ftexts.push(FText { pos: p + vec2(0.0, -12.0), text: "maldito".into(), t: 0.0, big: false });
                }
            }
        }
    }

    /// Quiénes del grupo pueden recibir ataques: Quetzalcóatl (si no cayó) y los compañeros activos en pie.
    fn targets(&self) -> Vec<Vec2> {
        let mut t: Vec<Vec2> = self.party.active.iter().map(|&i| &self.party.members[i]).filter(|m| !m.down()).map(|m| m.center()).collect();
        if !self.hero_down {
            t.insert(0, self.hero_center());
        }
        t
    }

    pub(super) fn update_foes(&mut self, dt: f32) {
        let hc = self.hero_center();
        let targets = self.targets();
        let mut events = Vec::new();
        for (i, f) in self.foes.iter_mut().enumerate() {
            // cada enemigo va por el miembro en pie más cercano (el héroe gana los empates)
            let c = f.center();
            let goal = targets.iter().copied().min_by(|a, b| ((*a - c).length() - 0.5).total_cmp(&(*b - c).length())).unwrap_or(hc);
            if let Some(e) = f.update(&self.zone, goal, dt) {
                events.push((i, e));
            }
            // separación suave: nadie se encima en el héroe
            let d = f.center() - hc;
            let min = 11.0;
            if f.alive() && d.length() < min && f.kind.hover() == 0.0 {
                let push = d.normalize_or(vec2(1.0, 0.0)) * (min - d.length()).min(2.0);
                f.pos = motion::move_and_slide(&self.zone, f.pos, f.kind.size(), push).0;
            }
        }
        for (i, e) in events {
            match e {
                Event::Golpe { zone, dmg, push } => {
                    // los compañeros en la zona también reciben el golpe
                    for &a in &self.party.active {
                        let m = &mut self.party.members[a];
                        if !m.down() && zone.contains(m.center()) && m.hurt_t <= 0.0 {
                            m.take(dmg);
                        }
                    }
                    if self.hero_down || self.foes[i].hit_done || !zone.contains(self.hero_center()) {
                        continue;
                    }
                    self.foes[i].hit_done = true;
                    let from = self.foes[i].center();
                    match self.hurt_hero(dmg, from) {
                        // contraataque: el enemigo queda aturdido
                        Dodge::Perfecta => self.foes[i].stun(1.2),
                        Dodge::Recibe if push > 0.0 => {
                            let d = (self.hero_center() - from).normalize_or_zero() * push * 0.5;
                            self.hero.pos = motion::move_and_slide(&self.zone, self.hero.pos, FEET, d).0;
                        }
                        _ => {}
                    }
                }
                Event::Disparo { pos, vel, dmg } => self.projs.push(Proj { pos, vel, dmg, ttl: 1.6 }),
                Event::Invoca { kind, n, at } => {
                    // aparecen alrededor del guardián, en tiles pisables
                    let mut placed = 0;
                    for k in 0..16 {
                        if placed >= n {
                            break;
                        }
                        let a = k as f32 * 0.9;
                        let p = at + vec2(a.cos(), a.sin()) * (28.0 + (k / 6) as f32 * 12.0);
                        let t = ((p.x / TS).floor() as i32, (p.y / TS).floor() as i32);
                        if super::path::walkable(&self.zone, t) {
                            let mut f = super::foe::Foe::new(kind, p - kind.size() / 2.0);
                            f.state = super::foe::State::Persigue;
                            self.foes.push(f);
                            placed += 1;
                        }
                    }
                    self.notice = Some(("¡El guardián llama a los suyos!".into(), super::world::NOTICE_TIME));
                }
            }
        }
        // flechas
        let mut hits = Vec::new();
        for (k, p) in self.projs.iter_mut().enumerate() {
            p.pos += p.vel * dt;
            p.ttl -= dt;
            let t = ((p.pos.x / TS).floor() as i32, (p.pos.y / TS).floor() as i32);
            if Air(&self.zone).solid(t.0, t.1) {
                p.ttl = 0.0;
            } else if !self.hero_down && (p.pos - hc).length() < 7.0 {
                hits.push((k, p.dmg, p.pos - p.vel.normalize_or_zero() * 10.0));
                p.ttl = 0.0;
            } else {
                // las flechas también alcanzan a los compañeros
                for &a in &self.party.active {
                    let m = &mut self.party.members[a];
                    if !m.down() && (p.pos - m.center()).length() < 7.0 {
                        m.take(p.dmg);
                        p.ttl = 0.0;
                        break;
                    }
                }
            }
        }
        for (_, dmg, from) in hits {
            self.hurt_hero(dmg, from);
        }
        self.projs.retain(|p| p.ttl > 0.0);
        // al caer un enemigo: efectos de los dones (una vez por enemigo)
        let fresh: Vec<(Vec2, bool)> = self.foes.iter_mut().filter(|f| !f.alive() && !f.reported && f.kind != super::foe::FoeKind::Muneco).map(|f| {
            f.reported = true;
            (f.center(), f.burn > 0.0)
        }).collect();
        for (p, burning) in fresh {
            self.on_kill_effects(p, burning);
        }
        // los derrotados dan experiencia (ticket 036)
        let xp: u32 = self.foes.iter().filter(|f| f.gone()).map(|f| f.kind.stats().xp).sum();
        let before = self.foes.len();
        self.foes.retain(|f| !f.gone());
        self.kills += (before - self.foes.len()) as u32;
        if xp > 0 {
            self.gain_xp(xp);
        }
        for t in self.ftexts.iter_mut() {
            t.t += dt;
        }
        self.ftexts.retain(|t| t.t < 0.8);
    }

    /// Suma experiencia al héroe; al subir de nivel se cura y lo anuncia.
    pub fn gain_xp(&mut self, xp: u32) {
        let p = self.hero.pos + vec2(5.0, -34.0);
        // cada derrota da también cacao (la mitad de su experiencia, redondeada hacia arriba)
        let cacao = xp.div_ceil(2) * if self.hero.gifts.codices.has(crate::codex::CodexId::Huesos) { 2 } else { 1 };
        self.hero.cacao += cacao;
        self.room_xp += xp;
        self.ftexts.push(FText { pos: p + vec2(0.0, 8.0), text: format!("+{xp} xp  +{cacao} cacao"), t: 0.0, big: false });
        // los compañeros activos ganan la misma experiencia; los que esperan en la aldea, una parte (datos)
        for i in 0..self.party.members.len() {
            let gain = if self.party.active.contains(&i) { xp } else { super::party::inactive_xp(xp) };
            self.party.members[i].gain(gain);
        }
        let ups = self.hero.level.gain(xp);
        if ups > 0 {
            self.hero.recompute();
            self.hero.hp = self.hero.max_hp;
            self.hero.tonalli = self.hero.tonalli_max();
            self.ftexts.push(FText { pos: p, text: format!("¡Nivel {}!", self.hero.level.level), t: 0.0, big: true });
            self.shake = 2.0;
        }
    }

    /// Trampas: avanza su ciclo, daña al héroe que esté en su zona (una vez por activación), dispara dardos y
    /// hunde o repara el suelo quebradizo.
    pub(super) fn update_traps(&mut self, dt: f32) {
        let hc = self.hero_center();
        let ht = ((hc.x / TS).floor() as usize, (hc.y / TS).floor() as usize);
        let standing = self.hero.fall_t.is_none();
        let mut hurts = Vec::new();
        for (i, t) in self.traps.iter_mut().enumerate() {
            match t.update(dt, standing && t.tile == ht) {
                Some(TrapEvent::Dano { zone, dmg }) => {
                    if !t.fired && zone.contains(hc) {
                        t.fired = true;
                        hurts.push((i, dmg));
                    }
                }
                Some(TrapEvent::Dardo { pos, vel, dmg }) => self.projs.push(Proj { pos, vel, dmg, ttl: 2.0 }),
                Some(TrapEvent::Hunde) => self.zone.set(t.tile.0, t.tile.1, Cell::Abismo),
                Some(TrapEvent::Repara) => self.zone.set(t.tile.0, t.tile.1, Cell::Trampa(b'%')),
                None => {}
            }
        }
        for (i, dmg) in hurts {
            let from = self.traps[i].center();
            self.hurt_hero(dmg, from);
        }
    }

    /// Un golpe enemigo alcanza al héroe desde `from`. Devuelve qué pasó (para que el enemigo reaccione).
    pub fn hurt_hero(&mut self, dmg: i32, from: Vec2) -> Dodge {
        // modo dios (los pilotos, `QZ_DIOS`): nada le hace daño
        if self.hero_down || self.dios {
            return Dodge::Esquivado;
        }
        let h = &mut self.hero;
        let dodge_t = match h.action {
            Action::Esquiva { t, .. } => Some(t),
            _ => None,
        };
        let out = fight::dodge_outcome(dodge_t);
        match out {
            Dodge::Perfecta => {
                h.perfects += 1;
                let max = h.tonalli_max();
                h.tonalli = fight::gain(h.tonalli, 20.0, max);
                self.slowmo = 0.5;
                let p = self.hero.pos + vec2(5.0, -26.0);
                self.ftexts.push(FText { pos: p, text: "¡Perfecta!".into(), t: 0.0, big: true });
                self.on_perfect_dodge();
            }
            Dodge::Esquivado => {}
            Dodge::Recibe => {
                if h.safe_t > 0.0 || h.fall_t.is_some() {
                    return Dodge::Esquivado;
                }
                let (dmg, stagger) = self.gift_hurt(dmg);
                // el chimalli y los mantos detienen parte del golpe (081)
                let bloqueo = self.hero.inv.pasiva(|p| if let super::inventory::Pasiva::Bloqueo(v) = p { Some(v) } else { None }).min(75.0);
                let dmg = if dmg > 0 && bloqueo > 0.0 { ((dmg as f32) * (1.0 - bloqueo / 100.0)).round().max(1.0) as i32 } else { dmg };
                if dmg == 0 {
                    self.hero.safe_t = 0.5;
                    return Dodge::Esquivado;
                }
                let h = &mut self.hero;
                let dmg = fight::damage(dmg, 0, 1.0, h.defensa);
                h.hp = (h.hp - dmg).max(0);
                if stagger {
                    h.action = Action::Herido { t: 0.0 };
                }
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
        let Some(target) = self.foes.iter().filter(|f| f.hittable()).min_by(|a, b| (a.center() - c).length().total_cmp(&(b.center() - c).length())) else {
            // si solo quedan enemigos bajo tierra, camina un poco para que salgan
            let mut i = Input::default();
            i.right = (frame / 60).is_multiple_of(2);
            i.left = !i.right;
            return i;
        };
        self.pelear_contra(target, frame)
    }

    /// Las teclas para pelear contra `target`: acercarse rodeando muros, mirarlo y encadenar golpes (también lo usa la
    /// orden de atacar, 077).
    pub fn pelear_contra(&self, target: &super::foe::Foe, frame: u32) -> Input {
        let c = self.hero_center();
        let mut d = target.center() - c;
        let mut i = Input::default();
        let far = d.length() > 16.0;
        if far {
            // rodea muros y abismos con A* hacia el tile del enemigo
            let tile = |p: Vec2| ((p.x / TS).floor() as i32, (p.y / TS).floor() as i32);
            // el piloto no pisa salidas (no quiere irse de la sala a media pelea)
            let pass = |t: super::path::Tile| super::path::walkable(&self.zone, t) && !matches!(self.zone.at(t.0, t.1), super::zone::Cell::Salida(_));
            if let Some(next) = super::path::astar(&pass, tile(c), tile(target.center()), 800).and_then(|p| p.first().copied()) {
                d = vec2(next.0 as f32 * TS + 8.0, next.1 as f32 * TS + 8.0) - c;
            }
        }
        if !far {
            // de cerca apunta al cuerpo (los que vuelan lo tienen más arriba que los pies), que es lo que golpea
            d = target.body() - (c + vec2(0.0, -6.0));
        }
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
        // el piloto nunca camina hacia una salida
        let step = motion::input_dir(i.left, i.right, i.up, i.down) * 10.0;
        let ahead = c + step;
        if !far && matches!(self.zone.at((ahead.x / TS).floor() as i32, (ahead.y / TS).floor() as i32), super::zone::Cell::Salida(_)) {
            i.left = false;
            i.right = false;
            i.up = false;
            i.down = false;
        }
        i.special = self.hero.tonalli >= self.hero.tonalli_max() && frame.is_multiple_of(97);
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

    /// Zonas marcadas en el suelo por los enemigos que preparan un golpe y por las trampas que avisan (antes de
    /// las entidades), y las trampas mismas.
    pub(super) fn draw_telegraphs(&self) {
        self.draw_traps();
        for f in self.foes.iter().filter(|f| f.alive()) {
            if let super::foe::State::Prepara { t, zone } = f.state {
                mark(zone, (t / f.kind.stats().windup).clamp(0.0, 1.0), self.time);
            }
        }
        for t in &self.traps {
            if t.phase() == Phase::Aviso && t.kind != TrapKind::Quebradizo {
                let (p, w, a) = t.kind.timing();
                let k = ((t.t.rem_euclid(p) - (p - a - w)) / w).clamp(0.0, 1.0);
                mark(t.zone(), k, self.time);
            }
        }
        // flechas en vuelo
        for p in &self.projs {
            let d = p.vel.normalize_or_zero();
            let tail = p.pos - d * 8.0;
            draw_line(tail.x, tail.y - 6.0, p.pos.x, p.pos.y - 6.0, 1.0, hex(0x8a5a2b));
            draw_line(p.pos.x - d.x * 2.0, p.pos.y - 6.0 - d.y * 2.0, p.pos.x, p.pos.y - 6.0, 1.5, hex(0x3a3250));
            draw_circle(p.pos.x, p.pos.y, 1.5, Color::new(0.0, 0.0, 0.0, 0.25));
        }
    }

    /// Las trampas sobre el terreno horneado.
    fn draw_traps(&self) {
        for t in &self.traps {
            let c = t.center();
            let (x, y) = (c.x - 8.0, c.y - 8.0);
            let ph = t.phase();
            match t.kind {
                TrapKind::Pinchos => {
                    draw_rectangle(x + 1.5, y + 1.5, 13.0, 13.0, hex(0x2a2428));
                    draw_rectangle_lines(x + 1.5, y + 1.5, 13.0, 13.0, 0.5, hex(0x5a5058));
                    let h = match ph {
                        Phase::Calma => 0.0,
                        Phase::Aviso => 1.5 + ((self.time * 20.0).sin() > 0.0) as i32 as f32 * 0.5,
                        Phase::Activo => 6.0,
                    };
                    for (dx, dy) in [(4.0, 5.0), (11.0, 5.0), (4.0, 12.0), (11.0, 12.0), (7.5, 8.5)] {
                        let (px, py) = (x + dx, y + dy);
                        draw_circle(px, py, 1.0, hex(0x0e0a0e));
                        if h > 0.0 {
                            draw_triangle(vec2(px - 1.2, py), vec2(px + 1.2, py), vec2(px, py - h), hex(0xc8c0c8));
                            draw_line(px - 0.4, py - 0.2, px, py - h, 0.5, hex(0xffffff));
                        }
                    }
                }
                TrapKind::Fumarola => {
                    draw_circle(c.x, c.y, 5.5, hex(0x1a0c0a));
                    draw_circle(c.x, c.y, 3.0, if ph == Phase::Calma { hex(0x5a1a0a) } else { hex(0xff6a10) });
                    if ph == Phase::Activo {
                        for k in 0..7 {
                            let f = k as f32 / 7.0;
                            let wob = (self.time * 20.0 + k as f32).sin() * 1.5;
                            let col = [hex(0xfff4a0), hex(0xffd23f), hex(0xffb020), hex(0xff6a10), hex(0xd8343a)][k.min(4)];
                            draw_circle(c.x + wob, c.y - f * 26.0, 7.0 * (1.0 - f * 0.6), with_alpha(col, 0.9 - f * 0.5));
                        }
                    }
                }
                TrapKind::Lanzador(d) => {
                    // boca de serpiente de piedra en la cara del muro
                    let mx = c.x + d as f32 * 6.0;
                    draw_circle(mx, c.y + 2.0, 3.0, hex(0x2a1a14));
                    draw_circle(mx, c.y + 2.0, 1.6, if ph == Phase::Aviso { hex(0xffd23f) } else { hex(0x0a0606) });
                    draw_rectangle(mx - 3.0, c.y - 2.0, 6.0, 1.0, hex(0x8a7a6a));
                }
                TrapKind::Quebradizo => {
                    if let Some(s) = t.sunk {
                        // hundido: el abismo con su borde
                        let k = (s / 0.15).min(1.0);
                        draw_rectangle(x, y, 16.0, 16.0, Color::new(0.02, 0.015, 0.03, k));
                        draw_rectangle(x, y, 16.0, 3.0, Color::new(0.25, 0.15, 0.15, k));
                    } else {
                        let shake = t.crack.map(|cr| ((self.time * 50.0).sin() * cr * 1.5).round() * 0.5).unwrap_or(0.0);
                        let col = if t.crack.is_some() { hex(0x0a0606) } else { Color::new(0.0, 0.0, 0.0, 0.7) };
                        // borde de losa suelta, para que se distinga del suelo firme
                        draw_rectangle_lines(x + 0.5, y + 0.5, 15.0, 15.0, 0.5, Color::new(0.0, 0.0, 0.0, 0.35));
                        draw_line(x + 1.0, y + 1.0, x + 15.0, y + 1.0, 0.5, Color::new(1.0, 0.85, 0.75, 0.12));
                        let k = t.crack.map(|cr| 1.0 + cr * 2.0).unwrap_or(1.0);
                        draw_line(x + 3.0 + shake, y + 4.0, x + 8.0 + shake, y + 8.0 * k.min(1.6), 0.5, col);
                        draw_line(x + 8.0 + shake, y + 8.0, x + 13.0 + shake, y + 6.0, 0.5, col);
                        draw_line(x + 8.0 + shake, y + 8.0, x + 9.0 + shake, y + 13.0, 0.5, col);
                    }
                }
            }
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
        bar(y + 8.0, h.tonalli / h.tonalli_max(), hex(0x3fc8e0), "tonalli");
        // atajo de curación: qué se usaría con R y cuántos quedan
        if let Some(id) = h.inv.first_healing() {
            let name = super::inventory::consum_def(&id).map(|d| d.nombre.clone()).unwrap_or_default();
            font::draw(&format!("R: {name} ×{}", h.inv.count(&id)), x, y + 34.0, 1.0, with_alpha(hex(0xf2e6c9), 0.85));
        }
        // nivel y experiencia
        font::draw(&format!("Nv {}", h.level.level), x, y + 24.0, 1.0, hex(0xf2c14e));
        draw_rectangle(x + 22.0, y + 27.0, 48.0, 2.0, Color::new(0.03, 0.02, 0.05, 0.85));
        draw_rectangle(x + 22.0, y + 27.0, 48.0 * h.level.progress(), 2.0, hex(0xf2c14e));
        let fr = if h.frenzy_t > 0.0 { h.frenzy_t / fight::FRENZY_TIME } else { h.frenzy / 100.0 };
        let fcol = if h.frenzy_t > 0.0 || h.frenzy >= 100.0 { hex(0xff6a5a) } else { hex(0x8a5a5a) };
        bar(y + 16.0, fr, fcol, if h.frenzy >= 100.0 && h.frenzy_t <= 0.0 { "F: frenesí" } else { "frenesí" });
        self.draw_party_hud();
    }

    /// HUD de grupo (ticket 046): abajo a la izquierda, una fila por miembro con su vida; marca quién lleva el
    /// mando y quién está caído.
    fn draw_party_hud(&self) {
        if self.party.active.is_empty() || self.talk.is_some() {
            return;
        }
        let mut rows: Vec<(&str, i32, i32, bool, bool)> = vec![("Quetzalcóatl", self.hero.hp, self.hero.max_hp, self.leader.is_none(), self.hero_down)];
        for &i in &self.party.active {
            let m = &self.party.members[i];
            rows.push((m.kind.name(), m.hp, m.max_hp, self.leader == Some(i), m.down()));
        }
        let (x, w, rh) = (8.0, 112.0, 11.0);
        let y0 = crate::art::VH - 8.0 - rows.len() as f32 * rh - 10.0;
        draw_rectangle(x - 4.0, y0 - 4.0, w + 8.0, rows.len() as f32 * rh + 16.0, Color::new(0.05, 0.04, 0.06, 0.72));
        for (k, (name, hp, max, lead, down)) in rows.iter().enumerate() {
            let y = y0 + k as f32 * rh;
            let col = if *down { hex(0x8a8494) } else if *lead { hex(0xf2c14e) } else { hex(0xf2e6c9) };
            if *lead {
                font::draw(">", x - 2.0, y, 1.0, col);
            }
            font::draw(name, x + 6.0, y, 1.0, col);
            let (bx, bw) = (x + 70.0, 40.0);
            draw_rectangle(bx - 1.0, y + 2.0, bw + 2.0, 5.0, Color::new(0.03, 0.02, 0.05, 0.9));
            if *down {
                font::draw("caído", bx + 6.0, y, 1.0, col);
            } else {
                let frac = *hp as f32 / (*max).max(1) as f32;
                let c = if frac < 0.3 { hex(0xe0473c) } else { hex(0x6fe08a) };
                draw_rectangle(bx, y + 3.0, bw * frac.clamp(0.0, 1.0), 3.0, c);
            }
        }
        font::draw("Q: cambiar  G: orden", x + 6.0, y0 + rows.len() as f32 * rh, 1.0, with_alpha(hex(0xf2e6c9), 0.55));
    }
}

/// Marca roja en el suelo: la zona que va a dañar, que se llena conforme llega el golpe (`k` de 0 a 1).
fn mark(zone: super::foe::Telegraph, k: f32, time: f32) {
    let pulse = ((time * 14.0).sin() + 1.0) * 0.5;
    let fill = Color::new(0.95, 0.15, 0.1, 0.12 + k * 0.22 + pulse * 0.05);
    let edge = Color::new(1.0, 0.35, 0.25, 0.5 + k * 0.4);
    match zone {
        super::foe::Telegraph::Circulo { c, r } => {
            draw_circle(c.x, c.y, r, fill);
            draw_circle_lines(c.x, c.y, r, 1.0, edge);
            draw_circle_lines(c.x, c.y, r * k, 0.5, edge);
        }
        super::foe::Telegraph::Linea { a, b, w } => {
            let d = (b - a).normalize_or_zero();
            let n = vec2(-d.y, d.x) * w;
            let fill_to = a.lerp(b, k);
            draw_triangle(a + n, b + n, b - n, Color::new(fill.r, fill.g, fill.b, fill.a * 0.6));
            draw_triangle(a + n, b - n, a - n, Color::new(fill.r, fill.g, fill.b, fill.a * 0.6));
            draw_triangle(a + n, fill_to + n, fill_to - n, fill);
            draw_triangle(a + n, fill_to - n, a - n, fill);
            draw_line(a.x + n.x, a.y + n.y, b.x + n.x, b.y + n.y, 0.5, edge);
            draw_line(a.x - n.x, a.y - n.y, b.x - n.x, b.y - n.y, 0.5, edge);
        }
        super::foe::Telegraph::Anillo { c, r_in, r } => {
            // onda de choque: anillo que se llena desde dentro
            let rr = r_in + (r - r_in) * k;
            draw_circle_lines(c.x, c.y, r, 1.0, edge);
            draw_circle_lines(c.x, c.y, r_in, 0.5, edge);
            for q in 0..4 {
                draw_circle_lines(c.x, c.y, r_in + (rr - r_in) * q as f32 / 3.0, 1.5, fill);
            }
        }
        super::foe::Telegraph::Cruz { c, len, w, diag } => {
            for d in super::foe::cross_dirs(diag) {
                mark(super::foe::Telegraph::Linea { a: c, b: c + d * len, w }, k, time);
            }
        }
        super::foe::Telegraph::Rocas { c, n, r } => {
            for q in c.iter().take(n as usize) {
                mark(super::foe::Telegraph::Circulo { c: *q, r }, k, time);
            }
        }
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
    fn the_autopilot_clears_a_room_with_all_five_enemy_kinds() {
        let mut w = World::at("sala5");
        assert_eq!(w.foes.len(), 5);
        // piloto aguantador: lo que se mide es que la sala se puede limpiar, no el balance
        w.hero.boons.vida = 9999;
        w.hero.recompute();
        w.hero.hp = w.hero.max_hp;
        let mut frames = 0;
        // se cuentan los golpes recibidos: al subir de nivel la vida se llena, así que la vida final no lo dice
        let (mut golpes, mut hp) = (0, w.hero.hp);
        while !w.foes.is_empty() && frames < 60 * 180 {
            let i = w.auto_fight(frames);
            w.update(1.0 / 60.0, i);
            if w.hero.hp < hp {
                golpes += 1;
            }
            hp = w.hero.hp;
            frames += 1;
        }
        assert_eq!(w.zone.id, "sala5", "no se salió de la sala");
        assert!(w.foes.is_empty(), "quedan {:?} tras {frames} cuadros", w.foes.iter().map(|f| f.kind).collect::<Vec<_>>());
        assert_eq!(w.kills, 5);
        assert!(golpes > 0, "los enemigos sí atacaron");
    }

    #[test]
    fn traps_in_the_world_hurt_once_per_activation_and_crumbling_floor_drops_you() {
        let mut w = World::at("trampas");
        assert!(w.traps.len() > 30);
        // parado en un pincho: daña una vez por ciclo
        w.hero.pos = zone::tile_center(5, 2);
        w.hero.hp = 100;
        w.hero.max_hp = 100;
        let idle = Input::default();
        let mut hits = 0;
        let mut last = w.hero.hp;
        for _ in 0..(60.0 * 3.0 * 2.0) as usize {
            w.hero.safe_t = 0.0;
            w.update(1.0 / 60.0, idle);
            if w.hero.hp < last {
                hits += 1;
                last = w.hero.hp;
            }
        }
        assert_eq!(hits, 2, "dos ciclos, dos pinchazos");
        // sobre el suelo quebradizo: cruje, se hunde y caes
        let mut w = World::at("trampas");
        w.hero.pos = zone::tile_center(6, 7);
        for _ in 0..120 {
            w.update(1.0 / 60.0, idle);
        }
        assert!(w.hero.falls >= 1, "el suelo se hundió bajo los pies");
        // y el tile se repara después
        for _ in 0..(60.0 * 3.5) as usize {
            w.update(1.0 / 60.0, idle);
        }
        assert_eq!(w.zone.at(6, 7), Cell::Trampa(b'%'));
    }

    /// Umbral de atascos del ticket 045: a lo más 3 apariciones junto al líder por minuto de pelea.
    const MAX_TELEPORTS_PER_MIN: f32 = 3.0;

    #[test]
    fn with_the_autopilot_xolotl_rarely_gets_stuck() {
        for zone in ["sala5", "bestias", "trampas"] {
            let mut w = World::at(zone);
            w.hero.boons.vida = 9999;
            w.hero.recompute();
            w.hero.hp = w.hero.max_hp;
            let frames = 60 * 60 * 2;
            for f in 0..frames {
                let i = w.auto_fight(f);
                w.update(1.0 / 60.0, i);
            }
            let x = &w.party.members[0];
            let per_min = x.teleports as f32 / 2.0;
            assert!(per_min <= MAX_TELEPORTS_PER_MIN, "{zone}: Xólotl apareció {} veces en 2 min", x.teleports);
        }
    }

    #[test]
    fn xolotl_bites_enemies_when_told_to_attack() {
        let mut w = World::at("sala5");
        w.party.order_all(super::super::party::Order::Atacar);
        let hp0: i32 = w.foes.iter().map(|f| f.hp).sum();
        // el héroe quieto; Xólotl pelea solo
        w.hero.boons.vida = 9999;
        w.hero.recompute();
        w.hero.hp = w.hero.max_hp;
        let target = w.foes[0].center();
        w.hero.pos = target - FEET / 2.0 + vec2(40.0, 0.0);
        for _ in 0..600 {
            w.update(1.0 / 60.0, Input::default());
        }
        let hp1: i32 = w.foes.iter().map(|f| f.hp.max(0)).sum();
        assert!(hp1 < hp0 || w.kills > 0, "Xólotl hizo daño");
    }

    fn press_switch(w: &mut World) {
        w.update(1.0 / 60.0, Input { switch: true, ..Default::default() });
    }

    #[test]
    fn switching_leader_hands_over_control_and_camera() {
        // una sala abierta con Xólotl en el grupo
        let mut w = World::at("patio");
        let p = w.hero.pos;
        w.party.recruit(super::super::party::AllyKind::Xolotl, p);
        w.party.gather(w.hero_center(), &w.zone);
        press_switch(&mut w);
        assert_eq!(w.leader, Some(0), "Xólotl al mando");
        let x0 = w.party.members[0].center();
        let h0 = w.hero_center();
        for _ in 0..90 {
            w.update(1.0 / 60.0, Input { right: true, ..Default::default() });
        }
        let x1 = w.party.members[0].center();
        assert!(x1.x > x0.x + 40.0, "la entrada mueve a Xólotl: {x0:?} -> {x1:?}");
        assert!((w.hero_center() - x1).length() < 60.0, "Quetzalcóatl lo sigue");
        assert!(w.hero_center().x > h0.x, "Quetzalcóatl no se quedó atrás");
        // la cámara sigue al líder: Xólotl queda dentro de la zona muerta del centro
        let on_screen = x1 - w.cam;
        assert!((on_screen.x - crate::art::VW / 2.0).abs() <= 49.0, "cámara sobre Xólotl: {on_screen:?}");
        // y de vuelta a Quetzalcóatl
        press_switch(&mut w);
        assert_eq!(w.leader, None);
    }

    #[test]
    fn if_the_leader_falls_control_passes_to_a_standing_member() {
        let mut w = World::at("sala5");
        w.hero.hp = 0;
        w.update(1.0 / 60.0, Input::default());
        assert!(w.dead.is_none(), "con Xólotl en pie no es derrota");
        assert!(w.hero_down);
        assert_eq!(w.leader, Some(0), "el control pasa a Xólotl");
        assert_eq!(w.leader_center(), w.party.members[0].center());
        // si ahora cae Xólotl al mando, ya no queda nadie: derrota
        w.party.members[0].take(999);
        w.update(1.0 / 60.0, Input::default());
        assert!(w.dead.is_some(), "derrota con todo el grupo caído");
        assert_eq!(w.deaths, 1);
    }

    #[test]
    fn a_fallen_companion_at_the_helm_returns_control_to_the_hero() {
        let mut w = World::at("sala5");
        press_switch(&mut w);
        assert_eq!(w.leader, Some(0));
        w.party.members[0].take(999);
        w.update(1.0 / 60.0, Input::default());
        assert_eq!(w.leader, None, "vuelve a Quetzalcóatl");
        assert!(w.dead.is_none());
        // sin nadie más en pie, cambiar de líder no hace nada
        press_switch(&mut w);
        assert_eq!(w.leader, None);
    }

    #[test]
    fn the_fallen_get_up_when_the_fight_ends() {
        let mut w = World::new();
        w.hero.hp = 0;
        w.update(1.0 / 60.0, Input::default());
        // en la aldea no hay enemigos: el combate ya terminó y se levanta
        w.update(1.0 / 60.0, Input::default());
        assert!(!w.hero_down && w.hero.hp > 0 && w.dead.is_none());
    }

    #[test]
    fn ally_abilities_take_effect_in_the_world() {
        use super::super::party::{AllyEvent as E, Who};
        let mut w = World::at("sala5");
        let i = 0;
        let c = w.foes[i].center();
        // maldición: el mismo golpe hace 50 % más
        let hp0 = w.foes[i].hp;
        w.apply_ally_event(c, E::Golpe { target: i, dmg: 4 });
        let plain = hp0 - w.foes[i].hp;
        w.apply_ally_event(c, E::Maldice { target: i, pct: 50, secs: 5.0 });
        assert!(w.foes[i].curse > 0.0);
        let hp1 = w.foes[i].hp;
        w.apply_ally_event(c, E::Golpe { target: i, dmg: 4 });
        assert!(hp1 - w.foes[i].hp > plain, "maldito recibe más: {} vs {plain}", hp1 - w.foes[i].hp);
        // grito de guerra: el héroe pega más
        let f = w.foes[i].clone();
        let base = w.gift_damage(4, &f).0;
        w.apply_ally_event(c, E::Grito { pct: 25, secs: 5.0 });
        assert!(w.gift_damage(4, &f).0 > base);
        // curación del héroe
        w.hero.hp = 2;
        w.apply_ally_event(c, E::Cura { who: Who::Heroe, pct: 35 });
        assert_eq!(w.hero.hp, 2 + w.hero.max_hp * 35 / 100);
        // aturdir y onda
        w.apply_ally_event(c, E::Aturde { c, r: 20.0, secs: 1.5 });
        assert!(w.foes[i].stunned());
        let hp2 = w.foes[i].hp;
        w.apply_ally_event(c, E::Onda { c, r: 20.0, dmg: 2 });
        assert!(w.foes[i].hp < hp2);
        // dardo: sale un proyectil
        w.apply_ally_event(c, E::Dardo { from: c - vec2(40.0, 0.0), to: c, dmg: 2 });
        assert_eq!(w.hero_projs.len(), 1);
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
