//! Grupo y compañeros con IA (tickets 045–047, HU-5 y D5 de `docs/definiciones/rpg-cenital.md`).
//!
//! - **Órdenes:** seguir, atacar al objetivo del líder, defender al líder o mantener distancia. La IA obedece
//!   hasta nueva orden.
//! - **Rutas con A*** (`path.rs`) cuando no hay línea recta, recalculadas cada 0.25 s como máximo.
//! - **Atorados:** si un compañero quiere moverse y casi no avanza durante 2 s, o se queda muy lejos, aparece junto
//!   al líder.
//! - **Caer y levantarse:** un compañero sin vida queda caído hasta que no haya enemigos cerca y se levanta con
//!   un poco de vida (ticket 046).

use macroquad::prelude::*;

use super::motion::{self, Facing, Grid, TS};
use super::path::{self, Tile};
use super::stats::Level;
use super::zone::Zone;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AllyKind {
    /// El xoloitzcuintle, gemelo de Quetzalcóatl: muerde rápido.
    Xolotl,
    Cihuacoatl,
    Aguila,
    Mictecacihuatl,
}

impl AllyKind {
    pub fn name(self) -> &'static str {
        match self {
            AllyKind::Xolotl => "Xólotl",
            AllyKind::Cihuacoatl => "Cihuacóatl",
            AllyKind::Aguila => "Guerrero águila",
            AllyKind::Mictecacihuatl => "Mictecacíhuatl",
        }
    }

    /// Vida base, daño, alcance del golpe, enfriamiento entre golpes y velocidad.
    pub fn base(self) -> (i32, i32, f32, f32, f32) {
        match self {
            AllyKind::Xolotl => (10, 2, 14.0, 0.55, 92.0),
            AllyKind::Cihuacoatl => (12, 2, 16.0, 0.9, 78.0),
            AllyKind::Aguila => (11, 2, 90.0, 1.1, 82.0),
            AllyKind::Mictecacihuatl => (14, 3, 18.0, 1.0, 76.0),
        }
    }

    /// Identificador para el guardado.
    pub fn id(self) -> &'static str {
        match self {
            AllyKind::Xolotl => "xolotl",
            AllyKind::Cihuacoatl => "cihuacoatl",
            AllyKind::Aguila => "aguila",
            AllyKind::Mictecacihuatl => "mictecacihuatl",
        }
    }

    pub fn from_id(s: &str) -> Option<AllyKind> {
        [AllyKind::Xolotl, AllyKind::Cihuacoatl, AllyKind::Aguila, AllyKind::Mictecacihuatl].into_iter().find(|k| k.id() == s)
    }

    /// Ataca de lejos (el águila con su átlatl).
    pub fn ranged(self) -> bool {
        self == AllyKind::Aguila
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Order {
    #[default]
    Seguir,
    Atacar,
    Defender,
    Distancia,
}

pub const ORDERS: [Order; 4] = [Order::Seguir, Order::Atacar, Order::Defender, Order::Distancia];

impl Order {
    pub fn name(self) -> &'static str {
        match self {
            Order::Seguir => "seguir",
            Order::Atacar => "atacar",
            Order::Defender => "defender",
            Order::Distancia => "mantener distancia",
        }
    }
    pub fn next(self) -> Order {
        ORDERS[(ORDERS.iter().position(|o| *o == self).unwrap_or(0) + 1) % ORDERS.len()]
    }
}

/// Qué está haciendo la IA en este momento (lo decide la orden y la situación).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mind {
    Sigue,
    /// Va contra el enemigo (índice en la lista de enemigos del mundo).
    Pelea(usize),
    Defiende,
    Retrocede,
    /// Caído: segundos que lleva en el suelo.
    Caido(f32),
}

#[derive(Clone, Debug)]
pub struct Ally {
    pub kind: AllyKind,
    /// Esquina superior izquierda de la caja de pies.
    pub pos: Vec2,
    pub facing: Facing,
    pub hp: i32,
    pub max_hp: i32,
    pub level: Level,
    pub order: Order,
    pub mind: Mind,
    path: Vec<Tile>,
    repath: f32,
    /// Segundos queriendo moverse sin avanzar.
    pub stuck_t: f32,
    /// Veces que apareció junto al líder por atorarse (para medir la IA).
    pub teleports: u32,
    pub attack_cd: f32,
    /// Golpe en curso (para la animación): segundos desde que mordió o golpeó.
    pub strike_t: f32,
    pub walk: f32,
    pub hurt_t: f32,
}

/// Caja de pies de los compañeros.
pub const SIZE: Vec2 = Vec2::new(10.0, 6.0);
/// Distancia a la que se aparece junto al líder si se queda atrás.
pub const LEASH: f32 = 220.0;
/// Segundos atorado antes de aparecer junto al líder.
pub const STUCK_TIME: f32 = 2.0;

/// Lo que un compañero pide al mundo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AllyEvent {
    /// Golpe cuerpo a cuerpo (o tiro del águila) al enemigo `target`.
    Golpe { target: usize, dmg: i32 },
}

/// Lo que ve la IA: líder, enemigos (centro, vivo) y la zona.
pub struct View<'a> {
    pub leader: Vec2,
    pub leader_facing: Vec2,
    pub foes: &'a [(Vec2, bool)],
    pub zone: &'a Zone,
    /// Lugar en la formación (0 o 1): a la izquierda o a la derecha detrás del líder.
    pub slot: usize,
}

impl Ally {
    pub fn new(kind: AllyKind, pos: Vec2) -> Ally {
        let (hp, ..) = kind.base();
        Ally {
            kind,
            pos,
            facing: Facing::Abajo,
            hp,
            max_hp: hp,
            level: Level::default(),
            order: Order::Seguir,
            mind: Mind::Sigue,
            path: Vec::new(),
            repath: 0.0,
            stuck_t: 0.0,
            teleports: 0,
            attack_cd: 0.0,
            strike_t: 9.0,
            walk: 0.0,
            hurt_t: 0.0,
        }
    }

    pub fn center(&self) -> Vec2 {
        self.pos + SIZE / 2.0
    }

    pub fn down(&self) -> bool {
        matches!(self.mind, Mind::Caido(_))
    }

    /// Cambia la orden: la IA la obedece desde el siguiente cuadro.
    pub fn set_order(&mut self, o: Order) {
        self.order = o;
        if !self.down() {
            self.mind = match o {
                Order::Defender => Mind::Defiende,
                Order::Distancia => Mind::Retrocede,
                _ => Mind::Sigue,
            };
        }
    }

    /// Lugar de la formación detrás del líder (si cae en un muro o abismo, junto al líder).
    fn formation(&self, v: &View) -> Vec2 {
        let back = -v.leader_facing.normalize_or(vec2(0.0, 1.0));
        let side = vec2(-back.y, back.x) * if v.slot == 0 { 1.0 } else { -1.0 };
        let p = v.leader + back * 14.0 + side * 12.0;
        if path::walkable(v.zone, tile_of(p)) && line_clear(v.zone, v.leader, p) {
            p
        } else {
            v.leader
        }
    }

    /// Enemigo vivo más cercano a un punto, dentro de `range`.
    fn nearest_foe(v: &View, to: Vec2, range: f32) -> Option<usize> {
        v.foes.iter().enumerate().filter(|(_, (p, alive))| *alive && (*p - to).length() <= range).min_by(|a, b| (a.1 .0 - to).length().total_cmp(&(b.1 .0 - to).length())).map(|(i, _)| i)
    }

    /// Un cuadro de IA. Devuelve el golpe que da, si da alguno.
    pub fn think(&mut self, v: &View, dt: f32) -> Option<AllyEvent> {
        self.attack_cd = (self.attack_cd - dt).max(0.0);
        self.strike_t += dt;
        self.hurt_t = (self.hurt_t - dt).max(0.0);
        if let Mind::Caido(t) = self.mind {
            self.mind = Mind::Caido(t + dt);
            return None;
        }
        let c = self.center();
        let (_, dmg, reach, cd, speed) = self.kind.base();
        let dmg = dmg + self.level.level as i32 / 3;
        // ¿a quién pelear según la orden?
        let target = match self.order {
            Order::Seguir => None,
            Order::Atacar => Ally::nearest_foe(v, v.leader, 140.0),
            Order::Defender => Ally::nearest_foe(v, v.leader, 44.0),
            Order::Distancia => Ally::nearest_foe(v, c, if self.kind.ranged() { 110.0 } else { 0.0 }),
        };
        self.mind = match (self.order, target) {
            (_, Some(t)) => Mind::Pelea(t),
            (Order::Defender, None) => Mind::Defiende,
            (Order::Distancia, None) => Mind::Retrocede,
            _ => Mind::Sigue,
        };
        let mut event = None;
        let goal = match self.mind {
            Mind::Pelea(t) => {
                let fp = v.foes[t].0;
                let d = fp - c;
                if d.length() <= reach {
                    self.facing = Facing::from_dir(snap4(d), self.facing);
                    if self.attack_cd <= 0.0 {
                        self.attack_cd = cd;
                        self.strike_t = 0.0;
                        event = Some(AllyEvent::Golpe { target: t, dmg });
                    }
                    // los de lejos se quedan donde están; los de cerca se pegan un poco
                    if self.kind.ranged() { c } else { fp - d.normalize_or_zero() * (reach * 0.7) }
                } else {
                    fp
                }
            }
            Mind::Defiende => v.leader + v.leader_facing * 10.0,
            Mind::Retrocede => {
                // a distancia del enemigo más cercano, sin alejarse del líder
                match Ally::nearest_foe(v, c, 90.0) {
                    Some(i) => c + (c - v.foes[i].0).normalize_or_zero() * 30.0,
                    None => self.formation(v),
                }
            }
            _ => self.formation(v),
        };
        // moverse hacia la meta (recto o por A*)
        let to_goal = goal - c;
        let close = if matches!(self.mind, Mind::Sigue) { 10.0 } else { 3.0 };
        let mut moved = 0.0;
        if to_goal.length() > close {
            let dir = self.steer(v.zone, c, goal, dt);
            let before = self.pos;
            let mut step = dir * speed * dt;
            // si va lejos del líder, corre
            if (v.leader - c).length() > 80.0 {
                step *= 1.5;
            }
            self.pos = motion::move_and_slide(v.zone, self.pos, SIZE, step).0;
            if motion::over_pit(v.zone, self.pos, SIZE) {
                self.pos = before;
            }
            moved = (self.pos - before).length();
            self.walk += moved;
            if dir != Vec2::ZERO {
                self.facing = Facing::from_dir(snap4(dir), self.facing);
            }
            // atorado: quiere moverse y casi no avanza
            if moved < speed * dt * 0.2 {
                self.stuck_t += dt;
            } else {
                self.stuck_t = (self.stuck_t - dt * 2.0).max(0.0);
            }
        } else {
            self.stuck_t = 0.0;
        }
        let _ = moved;
        if self.stuck_t > STUCK_TIME || (v.leader - c).length() > LEASH {
            self.teleport_near(v);
        }
        event
    }

    /// Control directo del jugador (cuando este compañero es el líder, ticket 046): camina con la entrada y
    /// golpea al enemigo que tenga enfrente al atacar.
    pub fn control(&mut self, dir: Vec2, attack: bool, v: &View, dt: f32) -> Option<AllyEvent> {
        self.attack_cd = (self.attack_cd - dt).max(0.0);
        self.strike_t += dt;
        self.hurt_t = (self.hurt_t - dt).max(0.0);
        if self.down() {
            return None;
        }
        let (_, dmg, reach, cd, speed) = self.kind.base();
        let before = self.pos;
        self.pos = motion::move_and_slide(v.zone, self.pos, SIZE, dir * speed * dt).0;
        if motion::over_pit(v.zone, self.pos, SIZE) {
            self.pos = before;
        }
        self.walk += (self.pos - before).length();
        if dir != Vec2::ZERO {
            self.facing = Facing::from_dir(dir, self.facing);
        }
        self.stuck_t = 0.0;
        if attack && self.attack_cd <= 0.0 {
            self.attack_cd = cd;
            self.strike_t = 0.0;
            let c = self.center();
            let f = super::fight::facing_vec(self.facing);
            // el enemigo más cercano enfrente, dentro del alcance
            let target = v
                .foes
                .iter()
                .enumerate()
                .filter(|(_, (p, alive))| *alive && (*p - c).length() <= reach + 8.0 && (*p - c).normalize_or_zero().dot(f) > 0.2)
                .min_by(|a, b| (a.1 .0 - c).length().total_cmp(&(b.1 .0 - c).length()))
                .map(|(i, _)| i);
            if let Some(t) = target {
                return Some(AllyEvent::Golpe { target: t, dmg: dmg + self.level.level as i32 / 3 });
            }
        }
        None
    }

    /// Dirección hacia la meta: recta si se ve, si no por A* (recalculada cada 0.25 s).
    fn steer(&mut self, z: &Zone, from: Vec2, goal: Vec2, dt: f32) -> Vec2 {
        if line_clear(z, from, goal) {
            self.path.clear();
            return (goal - from).normalize_or_zero();
        }
        self.repath -= dt;
        if self.repath <= 0.0 || self.path.is_empty() {
            self.repath = 0.25;
            let pass = |t: Tile| path::walkable(z, t);
            self.path = path::astar(&pass, tile_of(from), tile_of(goal), 800).unwrap_or_default();
        }
        while let Some(&t) = self.path.first() {
            let p = vec2(t.0 as f32 * TS + 8.0, t.1 as f32 * TS + 8.0);
            if (p - from).length() < 4.0 {
                self.path.remove(0);
            } else {
                return (p - from).normalize_or_zero();
            }
        }
        (goal - from).normalize_or_zero()
    }

    /// Aparece en un tile libre junto al líder.
    pub fn teleport_near(&mut self, v: &View) {
        let lt = tile_of(v.leader);
        for r in 1..4 {
            for (dx, dy) in [(-1, 0), (1, 0), (0, 1), (0, -1), (-1, 1), (1, 1), (-1, -1), (1, -1)] {
                let t = (lt.0 + dx * r, lt.1 + dy * r);
                if path::walkable(v.zone, t) {
                    self.pos = vec2(t.0 as f32 * TS + 8.0, t.1 as f32 * TS + 8.0) - SIZE / 2.0;
                    self.stuck_t = 0.0;
                    self.path.clear();
                    self.teleports += 1;
                    return;
                }
            }
        }
    }

    /// Recibe daño; al quedarse sin vida, cae.
    pub fn take(&mut self, dmg: i32) {
        if self.down() {
            return;
        }
        self.hp = (self.hp - dmg).max(0);
        self.hurt_t = 0.3;
        if self.hp == 0 {
            self.mind = Mind::Caido(0.0);
        }
    }

    /// Se levanta con un poco de vida (al terminar el combate).
    pub fn get_up(&mut self) {
        if self.down() {
            self.hp = (self.max_hp * 3 / 10).max(1);
            self.mind = Mind::Sigue;
            self.set_order(self.order);
        }
    }
}

fn tile_of(p: Vec2) -> Tile {
    ((p.x / TS).floor() as i32, (p.y / TS).floor() as i32)
}

/// ¿Se puede ir en línea recta? (sin sólidos ni abismos en medio)
pub fn line_clear(z: &Zone, a: Vec2, b: Vec2) -> bool {
    let n = ((b - a).length() / 5.0).ceil().max(1.0) as i32;
    (1..=n).all(|k| {
        let p = a.lerp(b, k as f32 / n as f32);
        let t = tile_of(p);
        !z.solid(t.0, t.1) && !z.pit(t.0, t.1)
    })
}

fn snap4(d: Vec2) -> Vec2 {
    if d.x.abs() > d.y.abs() {
        vec2(d.x.signum(), 0.0)
    } else if d.y != 0.0 {
        vec2(0.0, d.y.signum())
    } else {
        Vec2::ZERO
    }
}

/// El grupo: todos los reclutados y hasta 2 activos (los que acompañan).
#[derive(Clone, Debug, Default)]
pub struct Party {
    pub members: Vec<Ally>,
    /// Índices de los activos en `members` (a lo más 2).
    pub active: Vec<usize>,
}

impl Party {
    /// Recluta a un compañero (si aún no estaba) y, si hay lugar, lo pone activo.
    pub fn recruit(&mut self, kind: AllyKind, pos: Vec2) {
        if self.members.iter().any(|m| m.kind == kind) {
            return;
        }
        self.members.push(Ally::new(kind, pos));
        if self.active.len() < 2 {
            self.active.push(self.members.len() - 1);
        }
    }

    pub fn actives(&self) -> impl Iterator<Item = &Ally> {
        self.active.iter().map(|&i| &self.members[i])
    }

    /// Da la misma orden a los activos.
    pub fn order_all(&mut self, o: Order) {
        for &i in &self.active {
            self.members[i].set_order(o);
        }
    }

    /// Pone a los activos junto al líder (al entrar a una zona).
    pub fn gather(&mut self, leader: Vec2, z: &Zone) {
        let foes: [(Vec2, bool); 0] = [];
        for (slot, &i) in self.active.clone().iter().enumerate() {
            let v = View { leader, leader_facing: vec2(0.0, 1.0), foes: &foes, zone: z, slot };
            self.members[i].teleport_near(&v);
            self.members[i].teleports -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpg::zone;

    fn z(rows: &str) -> Zone {
        zone::parse("t", &format!("---\n{rows}")).unwrap()
    }

    fn run(a: &mut Ally, leader: Vec2, foes: &[(Vec2, bool)], zone: &Zone, frames: usize) -> usize {
        let mut hits = 0;
        for _ in 0..frames {
            let v = View { leader, leader_facing: vec2(1.0, 0.0), foes, zone, slot: 0 };
            if a.think(&v, 1.0 / 60.0).is_some() {
                hits += 1;
            }
        }
        hits
    }

    #[test]
    fn companions_follow_the_leader_around_walls() {
        // muro en medio con un hueco abajo: hay que rodearlo
        let zn = z("##############\n#......#.....#\n#......#.....#\n#......#.....#\n#............#\n##############\n");
        let mut a = Ally::new(AllyKind::Xolotl, zone::tile_center(2, 1));
        let leader = zone::tile_center(11, 1) + vec2(5.0, 3.0);
        run(&mut a, leader, &[], &zn, 300);
        assert!((a.center() - leader).length() < 30.0, "llegó junto al líder: {:?}", a.center());
        assert_eq!(a.teleports, 0, "rodeó el muro sin aparecer de golpe");
    }

    #[test]
    fn a_stuck_companion_appears_next_to_the_leader_after_two_seconds() {
        // encerrado en un cuarto sin salida
        let zn = z("#############\n#.#.........#\n###.........#\n#...........#\n#############\n");
        let mut a = Ally::new(AllyKind::Xolotl, zone::tile_center(1, 1));
        let leader = zone::tile_center(8, 3) + vec2(5.0, 3.0);
        run(&mut a, leader, &[], &zn, 60);
        assert_eq!(a.teleports, 0, "antes de 2 s sigue atorado");
        run(&mut a, leader, &[], &zn, 120);
        assert_eq!(a.teleports, 1);
        assert!((a.center() - leader).length() < 40.0);
    }

    #[test]
    fn each_order_changes_what_the_ai_does() {
        let zn = z("################\n#..............#\n#..............#\n#..............#\n#..............#\n################\n");
        let leader = zone::tile_center(4, 2) + vec2(5.0, 3.0);
        let foe = leader + vec2(80.0, 0.0);
        let foes = [(foe, true)];
        let mut a = Ally::new(AllyKind::Xolotl, zone::tile_center(3, 3));
        // seguir: no ataca
        assert_eq!(run(&mut a, leader, &foes, &zn, 120), 0);
        assert_eq!(a.mind, Mind::Sigue);
        // atacar: va por el enemigo y lo muerde
        a.set_order(Order::Atacar);
        assert!(run(&mut a, leader, &foes, &zn, 180) > 0);
        assert!(matches!(a.mind, Mind::Pelea(0)));
        // defender: el enemigo está lejos del líder, se queda con él
        a.set_order(Order::Defender);
        run(&mut a, leader, &foes, &zn, 120);
        assert_eq!(a.mind, Mind::Defiende);
        assert!((a.center() - leader).length() < 30.0);
        // mantener distancia: se aleja del enemigo
        let mut b = Ally::new(AllyKind::Cihuacoatl, zone::tile_center(9, 2));
        b.set_order(Order::Distancia);
        let near = [(b.center() + vec2(20.0, 0.0), true)];
        let d0 = (b.center() - near[0].0).length();
        run(&mut b, leader, &near, &zn, 40);
        assert!((b.center() - near[0].0).length() > d0, "retrocede");
        assert_eq!(Order::Seguir.next(), Order::Atacar);
    }

    #[test]
    fn a_fallen_companion_stays_down_until_it_gets_up() {
        let zn = z("#######\n#.....#\n#######\n");
        let mut a = Ally::new(AllyKind::Xolotl, zone::tile_center(1, 1));
        a.take(99);
        assert!(a.down());
        run(&mut a, zone::tile_center(5, 1), &[], &zn, 60);
        assert!(a.down(), "caído no se mueve ni pelea");
        a.get_up();
        assert!(!a.down() && a.hp == a.max_hp * 3 / 10);
    }

    #[test]
    fn a_controlled_companion_walks_with_the_input_and_strikes_what_is_in_front() {
        let zn = z("############\n#..........#\n#..........#\n############\n");
        let mut a = Ally::new(AllyKind::Xolotl, zone::tile_center(2, 1));
        let foe = a.center() + vec2(30.0, 0.0);
        let foes = [(foe, true)];
        let v = View { leader: a.center(), leader_facing: vec2(1.0, 0.0), foes: &foes, zone: &zn, slot: 0 };
        let x0 = a.center().x;
        for _ in 0..10 {
            a.control(vec2(1.0, 0.0), false, &v, 1.0 / 60.0);
        }
        assert!(a.center().x > x0 + 10.0, "camina con la entrada");
        let ev = a.control(Vec2::ZERO, true, &v, 1.0 / 60.0);
        assert_eq!(ev, Some(AllyEvent::Golpe { target: 0, dmg: 2 }));
        // de espaldas no le pega
        let mut b = Ally::new(AllyKind::Xolotl, zone::tile_center(2, 1));
        b.facing = Facing::Izquierda;
        assert_eq!(b.control(Vec2::ZERO, true, &View { leader: b.center(), leader_facing: vec2(1.0, 0.0), foes: &[(b.center() + vec2(12.0, 0.0), true)], zone: &zn, slot: 0 }, 1.0 / 60.0), None);
    }

    #[test]
    fn the_party_keeps_at_most_two_active() {
        let mut p = Party::default();
        for k in [AllyKind::Xolotl, AllyKind::Cihuacoatl, AllyKind::Aguila, AllyKind::Xolotl] {
            p.recruit(k, Vec2::ZERO);
        }
        assert_eq!(p.members.len(), 3, "no se recluta dos veces");
        assert_eq!(p.active.len(), 2);
    }
}
