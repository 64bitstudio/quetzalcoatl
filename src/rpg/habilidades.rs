//! Habilidades (ticket 080, `docs/definiciones/combate-mouse-y-build.md` HU-3 y D4): las da el equipo y se lanzan
//! hacia el cursor. Los datos viven en `assets/datos/habilidades.ron`; `objetos.ron` dice qué pieza da cuál.
use std::sync::OnceLock;

use macroquad::prelude::*;
use serde::Deserialize;

use super::fight::{self, Action, FText};
use super::inventory::{equip_def, Ranura};
use super::motion::Facing;
use super::orden::Tecla;
use super::world::World;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Tipo {
    Proyectil,
    Cono,
    Area,
    Embestida,
    Objetivo,
    Propia,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub enum Efecto {
    Aturdir(f32),
    Empujar(f32),
    Quemar(i32, f32),
    Mojar(f32),
    Curar(i32),
    Someter,
    Frenesi,
    Rafaga,
    Planeo,
    Esquiva,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Habilidad {
    pub id: String,
    pub nombre: String,
    pub tipo: Tipo,
    pub alcance: f32,
    #[serde(default)]
    pub radio: f32,
    pub enfriamiento: f32,
    #[serde(default)]
    pub costo: f32,
    #[serde(default)]
    pub dano: i32,
    #[serde(default)]
    pub efectos: Vec<Efecto>,
    pub desc: String,
}

/// Un don de un dios que mejora una habilidad dentro de la mazmorra (P6).
#[derive(Clone, Debug, Deserialize)]
pub struct MejoraDivina {
    pub dios: crate::boons::God,
    pub tecla: TeclaDato,
    pub efecto: Efecto,
    pub texto: String,
}

/// Las teclas en los datos.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum TeclaDato {
    Q,
    W,
    E,
    R,
    D,
    F,
}

impl TeclaDato {
    fn es(self, t: Tecla) -> bool {
        matches!((self, t), (TeclaDato::Q, Tecla::Q) | (TeclaDato::W, Tecla::W) | (TeclaDato::E, Tecla::E) | (TeclaDato::R, Tecla::R) | (TeclaDato::D, Tecla::D) | (TeclaDato::F, Tecla::F))
    }
}

#[derive(Deserialize)]
struct Archivo {
    habilidades: Vec<Habilidad>,
    #[serde(default)]
    innatas: Vec<(TeclaDato, String)>,
    #[serde(default)]
    mejoras_divinas: Vec<MejoraDivina>,
}

fn archivo() -> &'static Archivo {
    static A: OnceLock<Archivo> = OnceLock::new();
    A.get_or_init(|| ron::from_str(include_str!("../../assets/datos/habilidades.ron")).expect("assets/datos/habilidades.ron"))
}

pub fn habilidad(id: &str) -> Option<&'static Habilidad> {
    archivo().habilidades.iter().find(|h| h.id == id)
}

pub fn mejoras_divinas() -> &'static [MejoraDivina] {
    &archivo().mejoras_divinas
}

/// El índice de cada tecla en las listas de seis.
pub fn indice(t: Tecla) -> usize {
    match t {
        Tecla::Q => 0,
        Tecla::W => 1,
        Tecla::E => 2,
        Tecla::R => 3,
        Tecla::D => 4,
        Tecla::F => 5,
    }
}

pub const TECLAS: [Tecla; 6] = [Tecla::Q, Tecla::W, Tecla::E, Tecla::R, Tecla::D, Tecla::F];

impl super::inventory::Inventory {
    /// La habilidad de cada tecla según lo puesto: el arma da Q, W y E; el pectoral R; el tocado D; las sandalias F.
    /// Sin pieza, la innata (si hay).
    pub fn habilidad(&self, t: Tecla) -> Option<&'static Habilidad> {
        let pieza = |r: Ranura| self.worn[r.index()].as_deref().and_then(equip_def);
        let id = match t {
            Tecla::Q | Tecla::W | Tecla::E => pieza(Ranura::Arma).and_then(|d| d.habilidades.get(indice(t)).cloned()),
            Tecla::R => pieza(Ranura::Pectoral).and_then(|d| d.habilidad.clone()),
            Tecla::D => pieza(Ranura::Cabeza).and_then(|d| d.habilidad.clone()),
            Tecla::F => pieza(Ranura::Sandalias).and_then(|d| d.habilidad.clone()),
        };
        let id = id.or_else(|| archivo().innatas.iter().find(|(k, _)| k.es(t)).map(|(_, h)| h.clone()))?;
        habilidad(&id)
    }
}

/// Por qué una habilidad no sale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoSale {
    SinHabilidad,
    Enfriando,
    SinTonalli,
}

impl World {
    /// Los efectos de la habilidad de esa tecla, con las mejoras de los dioses si se está en una mazmorra y se tiene
    /// un don de ese dios (P6).
    pub fn efectos_de(&self, t: Tecla, h: &Habilidad) -> Vec<Efecto> {
        let mut e = h.efectos.clone();
        if self.zone.dungeon {
            for m in mejoras_divinas() {
                let tiene = self.hero.gifts.build.owned.iter().any(|o| crate::boons::def(o.id).god == m.dios);
                if m.tecla.es(t) && tiene {
                    e.push(m.efecto);
                }
            }
        }
        e
    }

    /// Lanza la habilidad de la tecla hacia el punto (píxeles del mundo). Si no sale, dice por qué.
    pub fn lanzar_habilidad(&mut self, t: Tecla, punto: Vec2) -> Result<(), NoSale> {
        let h = self.hero.inv.habilidad(t).ok_or(NoSale::SinHabilidad)?;
        let k = indice(t);
        if self.enfriamientos[k] > 0.0 {
            return Err(NoSale::Enfriando);
        }
        if self.hero.tonalli < h.costo {
            self.notice = Some((format!("Sin tonalli para {}", h.nombre), 1.2));
            return Err(NoSale::SinTonalli);
        }
        self.hero.tonalli -= h.costo;
        self.enfriamientos[k] = h.enfriamiento;
        let efectos = self.efectos_de(t, h);
        let c = self.hero_center();
        let dir = (punto - c).normalize_or(fight::facing_vec(self.hero.facing));
        self.hero.facing = Facing::from_dir(dir, self.hero.facing);
        self.hero.swing += 1;
        let swing = self.hero.swing + 50_000;
        let empuje = efectos.iter().find_map(|e| if let Efecto::Empujar(f) = e { Some(*f) } else { None }).unwrap_or(60.0);
        let golpeables = |w: &World| (0..w.foes.len()).filter(|&i| w.foes[i].hittable()).collect::<Vec<_>>();
        match h.tipo {
            Tipo::Cono => {
                let half = (h.radio / 2.0).to_radians();
                for i in golpeables(self) {
                    if fight::in_arc(c, dir, self.foes[i].body(), h.alcance + 4.0, half) {
                        self.golpear(i, h.dano, dir * empuje, swing, &efectos);
                    }
                }
            }
            Tipo::Area => {
                let centro = if h.alcance > 0.0 { c + (punto - c).clamp_length_max(h.alcance) } else { c };
                for i in golpeables(self) {
                    if (self.foes[i].body() - centro).length() <= h.radio + 4.0 {
                        let d = (self.foes[i].center() - centro).normalize_or(dir);
                        self.golpear(i, h.dano, d * empuje, swing, &efectos);
                    }
                }
                self.fx_area = Some((centro, h.radio, 0.0));
            }
            Tipo::Proyectil => {
                let vel = 260.0;
                let quema = efectos.iter().any(|e| matches!(e, Efecto::Quemar(..)));
                self.hero_projs.push(super::gift_fx::HeroProj { pos: c + vec2(0.0, -6.0), vel: dir * vel, dmg: h.dano.max(1), ttl: h.alcance / vel, burn: quema, swing, efectos: [efectos.first().copied(), efectos.get(1).copied(), efectos.get(2).copied()] });
            }
            Tipo::Embestida => {
                let fin = c + dir * h.alcance;
                if h.dano > 0 || !efectos.is_empty() {
                    for i in golpeables(self) {
                        if distancia_a_segmento(self.foes[i].body(), c, fin) <= h.radio + 6.0 {
                            self.golpear(i, h.dano, dir * empuje, swing, &efectos);
                        }
                    }
                }
                self.soplo = super::world::Soplo::Rafaga(h.alcance / super::world::RAFAGA_VEL, dir);
            }
            Tipo::Objetivo => {
                let cerca = golpeables(self).into_iter().filter(|&i| (self.foes[i].body() - punto).length() < 24.0 && (self.foes[i].body() - c).length() <= h.alcance + 8.0).min_by(|&a, &b| (self.foes[a].body() - punto).length().total_cmp(&(self.foes[b].body() - punto).length()));
                if let Some(i) = cerca {
                    self.golpear(i, h.dano, dir * empuje * 0.3, swing, &efectos);
                }
            }
            Tipo::Propia => {}
        }
        // los efectos sobre el héroe
        for e in &efectos {
            match *e {
                Efecto::Curar(n) => self.hero.hp = (self.hero.hp + n).min(self.hero.max_hp),
                Efecto::Frenesi => {
                    self.hero.frenzy = 0.0;
                    self.hero.frenzy_t = fight::FRENZY_TIME;
                    self.ftexts.push(FText { pos: c + vec2(0.0, -26.0), text: "¡Frenesí!".into(), t: 0.0, big: true });
                }
                Efecto::Rafaga if h.tipo == Tipo::Propia => self.soplo = super::world::Soplo::Rafaga(super::world::RAFAGA_DUR, dir),
                Efecto::Planeo => {
                    let alt0 = self.zone.abierto.as_ref().map_or(0, |m| m.casilla((c.x / 16.0) as i32, (c.y / 16.0) as i32).alt as i32);
                    self.soplo = super::world::Soplo::Planeo(super::world::PLANEO_DUR, dir, alt0);
                }
                Efecto::Esquiva => self.hero.action = Action::Esquiva { t: 0.0, dir },
                _ => {}
            }
        }
        self.sfx.push(super::music::Sfx::Viento);
        Ok(())
    }

    /// Daño y efectos de una habilidad sobre un enemigo (golpe pesado: rompe guardias).
    pub(super) fn golpear(&mut self, i: usize, dano: i32, empuje: Vec2, swing: u32, efectos: &[Efecto]) {
        let from = self.hero_center();
        if dano > 0 {
            let (d, crit) = {
                let f = self.foes[i].clone();
                self.gift_damage(dano, &f)
            };
            let f = &mut self.foes[i];
            f.receive(d, empuje, swing, true, from);
            self.ftexts.push(FText { pos: f.body() + vec2(0.0, -8.0), text: if crit { format!("{d}!") } else { d.to_string() }, t: 0.0, big: crit });
        } else {
            self.foes[i].vel = empuje;
        }
        aplicar(&mut self.foes[i], efectos);
    }
}

/// Los efectos que caen sobre un enemigo.
pub fn aplicar(f: &mut super::foe::Foe, efectos: &[Efecto]) {
    for e in efectos {
        match *e {
            Efecto::Aturdir(s) => f.stun(s),
            Efecto::Quemar(d, s) => f.ignite(s, d),
            Efecto::Mojar(s) => f.wet = f.wet.max(s),
            _ => {}
        }
    }
}

fn distancia_a_segmento(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-3)).clamp(0.0, 1.0);
    (a + ab * t - p).length()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpg::foe::{Foe, FoeKind};

    /// El patio con el héroe lleno de tonalli y muñecos donde se pidan (relativos al héroe).
    fn patio(munecos: &[Vec2]) -> World {
        let mut w = World::at("patio");
        w.hero.tonalli = 200.0;
        let c = w.hero_center();
        w.foes = munecos
            .iter()
            .map(|&d| {
                let mut f = Foe::new(FoeKind::Muneco, c + d - FoeKind::Muneco.size() / 2.0);
                (f.hp, f.max_hp) = (500, 500);
                f
            })
            .collect();
        w
    }

    thread_local! {
        /// Qué muñecos quedaron heridos en algún momento del último `lanzar` (el muñeco se cura solo).
        static HERIDOS: std::cell::RefCell<Vec<bool>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    fn herido(_: &World, i: usize) -> bool {
        HERIDOS.with(|h| h.borrow().get(i).copied().unwrap_or(false))
    }

    /// Lanza y deja correr un poco el mundo (para los proyectiles y las embestidas), anotando a quién hirió.
    fn lanzar(w: &mut World, t: Tecla, hacia: Vec2) -> Result<(), NoSale> {
        let c = w.hero_center();
        let mut heridos = vec![false; w.foes.len()];
        let r = w.lanzar_habilidad(t, c + hacia);
        for _ in 0..60 {
            for (i, f) in w.foes.iter().enumerate() {
                heridos[i] |= f.hp < f.max_hp || f.rendido();
            }
            w.update(1.0 / 60.0, Default::default());
        }
        HERIDOS.with(|h| *h.borrow_mut() = heridos);
        r
    }

    #[test]
    fn the_equipment_gives_the_kit_and_changing_weapon_changes_qwe() {
        let mut w = World::at("patio");
        let id = |w: &World, t| w.hero.inv.habilidad(t).map(|h| h.id.clone());
        assert_eq!(id(&w, Tecla::Q).as_deref(), Some("tajo"), "el macuahuitl da el tajo");
        assert_eq!(id(&w, Tecla::D).as_deref(), Some("canto-guerra"), "el penacho da D");
        assert_eq!(id(&w, Tecla::F).as_deref(), Some("rafaga"), "sin sandalias, la ráfaga innata");
        assert_eq!(id(&w, Tecla::R), None, "sin pectoral no hay R");
        w.hero.inv.add("lanza-jade", 1);
        assert!(w.hero.inv.equip("lanza-jade"));
        assert_eq!(id(&w, Tecla::Q).as_deref(), Some("estocada"));
        assert_eq!(id(&w, Tecla::E).as_deref(), Some("lanzamiento"));
    }

    #[test]
    fn every_ability_named_by_an_item_exists() {
        for d in &super::super::inventory::catalogo().equipo {
            for h in d.habilidades.iter().chain(d.habilidad.iter()) {
                assert!(habilidad(h).is_some(), "{}: la habilidad {h} no existe", d.id);
            }
        }
    }

    #[test]
    fn a_cone_hits_in_front_and_not_behind() {
        let mut w = patio(&[vec2(24.0, 0.0), vec2(-24.0, 0.0)]);
        lanzar(&mut w, Tecla::Q, vec2(50.0, 0.0)).unwrap();
        assert!(herido(&w, 0) && !herido(&w, 1));
    }

    #[test]
    fn an_area_around_the_hero_hits_all_sides_and_not_far() {
        let mut w = patio(&[vec2(20.0, 0.0), vec2(-20.0, 0.0), vec2(0.0, 80.0)]);
        lanzar(&mut w, Tecla::W, vec2(10.0, 0.0)).unwrap();
        assert!(herido(&w, 0) && herido(&w, 1) && !herido(&w, 2));
    }

    #[test]
    fn a_projectile_flies_to_the_cursor_and_hits_what_it_meets() {
        let mut w = patio(&[vec2(90.0, -6.0), vec2(0.0, 90.0)]);
        w.hero.inv.add("baston-ehecatl", 1);
        w.hero.inv.equip("baston-ehecatl");
        lanzar(&mut w, Tecla::Q, vec2(120.0, 0.0)).unwrap();
        assert!(herido(&w, 0) && !herido(&w, 1));
    }

    #[test]
    fn a_dash_moves_the_hero_and_stuns_who_it_crosses() {
        let mut w = patio(&[vec2(40.0, 0.0)]);
        let c0 = w.hero_center();
        lanzar(&mut w, Tecla::E, vec2(72.0, 0.0)).unwrap();
        assert!(w.hero_center().x > c0.x + 30.0, "se lanzó");
        assert!(herido(&w, 0));
    }

    #[test]
    fn a_targeted_ability_hits_the_one_under_the_cursor() {
        let mut w = patio(&[vec2(80.0, 0.0), vec2(60.0, 40.0)]);
        w.hero.inv.add("yelmo-xiuhcoatl", 1);
        w.hero.inv.equip("yelmo-xiuhcoatl");
        let p = w.foes[1].body() - w.hero_center();
        lanzar(&mut w, Tecla::D, p).unwrap();
        assert!(!herido(&w, 0) && herido(&w, 1));
    }

    #[test]
    fn a_self_ability_heals() {
        let mut w = patio(&[]);
        w.hero.inv.add("collar-jade", 1);
        w.hero.inv.equip("collar-jade");
        w.hero.hp = 3;
        lanzar(&mut w, Tecla::R, vec2(10.0, 0.0)).unwrap();
        assert!(w.hero.hp >= 9);
    }

    #[test]
    fn cooldown_or_missing_tonalli_stop_the_ability() {
        let mut w = patio(&[vec2(24.0, 0.0)]);
        lanzar(&mut w, Tecla::Q, vec2(50.0, 0.0)).unwrap();
        let hp = w.foes[0].hp;
        assert_eq!(w.lanzar_habilidad(Tecla::Q, w.hero_center() + vec2(50.0, 0.0)), Err(NoSale::Enfriando));
        assert_eq!(w.foes[0].hp, hp);
        w.enfriamientos = [0.0; 6];
        w.hero.tonalli = 0.0;
        assert_eq!(w.lanzar_habilidad(Tecla::Q, w.hero_center() + vec2(50.0, 0.0)), Err(NoSale::SinTonalli));
        assert_eq!(w.lanzar_habilidad(Tecla::R, w.hero_center()), Err(NoSale::SinHabilidad));
    }

    #[test]
    fn an_ability_that_empties_a_human_leaves_him_surrendered_never_dead() {
        let mut w = patio(&[]);
        let c = w.hero_center();
        let mut g = Foe::humano(FoeKind::Esqueleto, c + vec2(20.0, 0.0) - FoeKind::Esqueleto.size() / 2.0);
        g.hp = 2;
        w.foes = vec![g];
        lanzar(&mut w, Tecla::W, vec2(10.0, 0.0)).unwrap();
        assert!(w.foes.len() == 1 && w.foes[0].rendido(), "rendido, no muerto");
    }

    #[test]
    fn a_god_gift_improves_its_key_inside_the_dungeon_and_not_outside() {
        let mut w = patio(&[]);
        let don = crate::boons::BoonId::RayoDeTlaloc;
        w.hero.gifts.build.add(crate::boons::Owned { id: don, rarity: crate::boons::Rarity::Comun }, 1);
        let q = w.hero.inv.habilidad(Tecla::Q).unwrap();
        assert_eq!(w.efectos_de(Tecla::Q, q), q.efectos, "fuera de la mazmorra, nada");
        w.zone.dungeon = true;
        let con = w.efectos_de(Tecla::Q, q);
        assert!(con.contains(&Efecto::Mojar(3.0)), "Tláloc moja la Q: {con:?}");
        assert_eq!(w.efectos_de(Tecla::W, w.hero.inv.habilidad(Tecla::W).unwrap()).len(), w.hero.inv.habilidad(Tecla::W).unwrap().efectos.len(), "solo la Q");
    }
}

#[cfg(test)]
mod tests_equipo {
    use super::*;
    use crate::rpg::foe::{Foe, FoeKind};
    use crate::rpg::inventory::{catalogo, Pasiva, Ranura};

    #[test]
    fn every_piece_gives_what_its_slot_promises() {
        for d in &catalogo().equipo {
            match d.ranura {
                Ranura::Arma => {
                    assert_eq!(d.habilidades.len(), 3, "{}: un arma da Q, W y E", d.id);
                    assert!(d.ataque.is_some(), "{}: un arma tiene ataque", d.id);
                }
                Ranura::Cabeza | Ranura::Pectoral | Ranura::Sandalias => assert!(d.habilidad.is_some(), "{}: da su habilidad", d.id),
                Ranura::Capa | Ranura::Chimalli => assert!(d.pasiva.is_some(), "{}: da su pasiva", d.id),
            }
        }
        // hay de cada casilla nueva y armas de tiro
        assert!(catalogo().equipo.iter().filter(|d| d.ranura == Ranura::Chimalli).count() >= 3);
        assert!(catalogo().equipo.iter().filter(|d| d.ataque.is_some_and(|a| a.proyectil)).count() >= 3);
        assert!(catalogo().consumibles.iter().any(|c| c.comida) && catalogo().consumibles.iter().any(|c| !c.comida));
    }

    fn poner(w: &mut World, id: &str) {
        w.hero.inv.add(id, 1);
        assert!(w.hero.inv.equip(id), "se pone {id}");
    }

    #[test]
    fn the_chimalli_blocks_part_of_the_blow() {
        let golpe = |chimalli: Option<&str>| {
            let mut w = World::at("patio");
            if let Some(c) = chimalli {
                poner(&mut w, c);
            }
            let hp = w.hero.hp;
            w.hurt_hero(8, w.hero_center() + vec2(10.0, 0.0));
            hp - w.hero.hp
        };
        let (sin, con) = (golpe(None), golpe(Some("chimalli-jade")));
        assert!(con < sin && con >= 1, "con chimalli de jade duele menos: {con} contra {sin}");
    }

    #[test]
    fn capes_give_speed_faster_cooldowns_and_tonalli() {
        let mut w = World::at("patio");
        assert_eq!(w.hero.inv.pasivas(), vec![Pasiva::Velocidad(8.0)], "la capa de plumas inicial");
        poner(&mut w, "capa-viento");
        w.enfriamientos = [1.0; 6];
        w.update(0.5, Default::default());
        assert!(w.enfriamientos[0] < 0.5, "enfría más rápido: {}", w.enfriamientos[0]);
        poner(&mut w, "capa-ignea");
        w.hero.tonalli = 0.0;
        for _ in 0..60 {
            w.update(1.0 / 60.0, Default::default());
        }
        assert!(w.hero.tonalli >= 1.4, "recupera tonalli solo: {}", w.hero.tonalli);
    }

    #[test]
    fn dodge_sandals_keep_the_perfect_dodge() {
        let mut w = World::at("patio");
        poner(&mut w, "cactli");
        assert_eq!(w.hero.inv.habilidad(Tecla::F).map(|h| h.id.as_str()), Some("esquiva"));
        let c = w.hero_center();
        w.lanzar_habilidad(Tecla::F, c + vec2(40.0, 0.0)).unwrap();
        assert!(matches!(w.hero.action, Action::Esquiva { .. }));
        assert_eq!(w.hurt_hero(3, c + vec2(10.0, 0.0)), fight::Dodge::Perfecta, "justo a tiempo: perfecta");
    }

    #[test]
    fn a_throwing_weapon_hits_from_afar_without_closing_in() {
        let mut w = World::at("patio");
        poner(&mut w, "atlatl");
        let c = w.hero_center();
        let mut m = Foe::new(FoeKind::Muneco, c + vec2(100.0, 0.0) - FoeKind::Muneco.size() / 2.0);
        (m.hp, m.max_hp) = (500, 500);
        let id = m.id;
        w.foes = vec![m];
        w.ordenar(super::super::orden::Intencion::Atacar(id));
        let mut herido = false;
        for _ in 0..180 {
            w.mandar(1.0 / 60.0, Default::default());
            herido |= w.foes[0].hp < w.foes[0].max_hp;
        }
        assert!(herido, "el dardo llegó");
        assert!((w.foes[0].center() - w.hero_center()).length() > 60.0, "sin acercarse a golpear");
    }

    #[test]
    fn keys_one_and_two_use_the_consumable_and_the_food() {
        use super::super::orden::Intencion;
        let mut w = World::at("patio");
        w.hero.inv.add("cacao", 1);
        w.hero.tonalli = 0.0;
        w.mandar(1.0 / 60.0, super::super::orden::Mando::orden(Intencion::Usar(1)));
        assert!(w.hero.tonalli > 30.0 && w.hero.inv.count("cacao") == 0, "1: el cacao");
        let tamales = w.hero.inv.count("tamal");
        w.hero.hp = 2;
        w.mandar(1.0 / 60.0, super::super::orden::Mando::orden(Intencion::Usar(2)));
        assert!(w.hero.hp > 2 && w.hero.inv.count("tamal") == tamales - 1, "2: el tamal");
    }

    #[test]
    fn the_chimalli_and_the_quick_slots_survive_saving() {
        let mut w = World::at("patio");
        poner(&mut w, "chimalli-plumas");
        w.hero.inv.add("copal", 2);
        w.hero.inv.rapidos[0] = Some("copal".into());
        let otra = World::from_partida(&w.to_partida());
        assert_eq!(otra.hero.inv.worn[Ranura::Chimalli.index()].as_deref(), Some("chimalli-plumas"));
        assert_eq!(otra.hero.inv.rapido(false).as_deref(), Some("copal"));
    }
}
