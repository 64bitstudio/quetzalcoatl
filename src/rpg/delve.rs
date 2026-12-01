//! Recorrer una mazmorra del Mictlán (ticket 040): entrar por el portal, cambiar de sala, recoger llaves,
//! abrir candados, saquear cofres, marcar salas limpias y vencer al guardián.

use macroquad::prelude::*;

use super::dungeon::{self, Dungeon, RoomKind};
use super::fight::FText;
use super::inventory;
use super::motion::TS;
use super::rooms::{self, Progress};
use super::world::{World, NOTICE_TIME};
use super::zone::{self, Cell, Zone};
use crate::art::{hex, with_alpha};
use crate::rng::Rng;

/// La mazmorra en curso y lo que ya se hizo en ella.
#[derive(Clone, Debug)]
pub struct Delve {
    pub d: Dungeon,
    pub prog: Progress,
    /// Sala actual.
    pub room: usize,
}

/// Objeto en el suelo de una sala: `M` cofre, `N` llave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pickup {
    pub kind: u8,
    pub tile: (usize, usize),
}

impl Pickup {
    pub fn center(&self) -> Vec2 {
        vec2(self.tile.0 as f32 * TS + 8.0, self.tile.1 as f32 * TS + 8.0)
    }
}

impl World {
    /// Siguiente nivel por descender: el primero no superado (1–9).
    pub fn next_level(&self) -> u8 {
        (1..=9u8).find(|l| !self.dungeons.get(l).is_some_and(|m| m.superada)).unwrap_or(9)
    }

    /// Semilla base de la partida (se guarda en las banderas para que cada partida tenga sus mazmorras).
    fn base_seed(&mut self) -> u64 {
        if !self.flags.contains_key("semilla") {
            let s = (miniquad_time() as u64 ^ 0x5bd1_e995) as u32 as i32;
            self.flags.insert("semilla".into(), s);
        }
        self.flags["semilla"] as u32 as u64
    }

    /// Entra al nivel `level` del Mictlán: genera la mazmorra (otra semilla en cada visita) y aparece en la entrada.
    pub fn enter_dungeon(&mut self, level: u8) {
        let base = self.base_seed();
        let m = self.dungeons.entry(level).or_default();
        let visit = m.visitas;
        m.visitas += 1;
        let d = dungeon::generate(level, dungeon::dungeon_seed(base, level, visit));
        let entrance = d.entrance;
        self.delve = Some(Delve { d, prog: Progress::default(), room: entrance });
        self.enter(&rooms::room_id(level, entrance), b'E');
        self.notice = Some((format!("Mictlán, nivel {level}: {}", rooms::LEVEL_NAMES[(level - 1) as usize]), NOTICE_TIME));
        self.refresh_ctx();
    }

    /// Zona por id: una sala de la mazmorra en curso, o una zona de archivo.
    pub fn load_zone(&self, id: &str) -> Result<Zone, String> {
        if let (Some((level, room)), Some(dv)) = (rooms::parse_room_id(id), &self.delve) {
            if dv.d.level == level && room < dv.d.rooms.len() {
                return Ok(rooms::build(&dv.d, room, &dv.prog));
            }
        }
        zone::load(id)
    }

    /// Un cuadro dentro de la mazmorra: objetos, candados, sala limpia y guardián.
    pub(super) fn update_delve(&mut self, dt: f32) {
        self.lock_hint = (self.lock_hint - dt).max(0.0);
        let Some((level, room)) = rooms::parse_room_id(&self.zone.id) else { return };
        let Some(dv) = self.delve.as_mut() else { return };
        dv.room = room;
        let hc = self.hero.pos + super::world::FEET / 2.0;
        // objetos: se toman al pisarlos
        let mut taken = None;
        for (i, p) in self.pickups.iter().enumerate() {
            if (p.center() - hc).length() < 11.0 {
                taken = Some(i);
            }
        }
        if let Some(i) = taken {
            let p = self.pickups.remove(i);
            dv.prog.looted.push(room);
            match p.kind {
                b'N' => {
                    if let RoomKind::Llave(k) = dv.d.rooms[room].kind {
                        dv.prog.keys.push(k);
                    }
                    self.notice = Some(("Tomaste una llave de jade.".into(), NOTICE_TIME));
                }
                _ => {
                    let seed = dv.d.seed ^ (room as u64 * 31);
                    let (item, cacao) = chest_loot(level, seed, &self.hero.inv);
                    self.hero.cacao += cacao;
                    let name = item.as_deref().and_then(|id| inventory::equip_def(id).map(|d| d.nombre.clone()).or_else(|| inventory::consum_def(id).map(|d| d.nombre.clone())));
                    if let Some(id) = &item {
                        if !self.hero.inv.add(id, 1) {
                            self.notice = Some(("La bolsa está llena.".into(), NOTICE_TIME));
                        }
                    }
                    let text = match name {
                        Some(n) => format!("Cofre: {n} y {cacao} de cacao."),
                        None => format!("Cofre: {cacao} de cacao."),
                    };
                    self.notice = Some((text, NOTICE_TIME));
                }
            }
        }
        // candados: al llegar con su llave, se abren
        let dv = self.delve.as_mut().unwrap();
        let mut open = None;
        for (x, y) in (0..self.zone.h).flat_map(|y| (0..self.zone.w).map(move |x| (x, y))) {
            if let Cell::Candado(k) = self.zone.at(x as i32, y as i32) {
                let c = vec2(x as f32 * TS + 8.0, y as f32 * TS + 8.0);
                if (c - hc).length() < 20.0 {
                    if dv.prog.keys.contains(&k) {
                        open = Some(k);
                    } else if self.lock_hint <= 0.0 {
                        self.lock_hint = 3.0;
                        self.notice = Some(("Esta puerta pide una llave de jade.".into(), NOTICE_TIME));
                    }
                }
            }
        }
        if let Some(k) = open {
            dv.prog.opened.push(k);
            dv.prog.keys.retain(|x| *x != k);
            // se rearma la sala con la puerta abierta, sin volver a poner enemigos ni objetos
            let foes = std::mem::take(&mut self.foes);
            let pickups = std::mem::take(&mut self.pickups);
            self.zone = rooms::build(&dv.d, room, &dv.prog);
            self.ground = super::ground::Ground::new(&self.zone);
            self.foes = foes;
            self.pickups = pickups;
            self.notice = Some(("La llave abre la puerta de piedra.".into(), NOTICE_TIME));
        }
        // sala limpia: cuando caen todos sus enemigos
        let dv = self.delve.as_mut().unwrap();
        if self.room_had_foes && self.foes.iter().all(|f| !f.alive()) && !dv.prog.cleared.contains(&room) {
            dv.prog.cleared.push(room);
            if self.zone.guardian {
                let m = self.dungeons.entry(level).or_default();
                m.superada = true;
                self.want_save = true;
                self.notice = Some((format!("¡Venciste al guardián de {}!", rooms::LEVEL_NAMES[(level - 1) as usize]), NOTICE_TIME + 1.0));
                let p = self.hero.pos + vec2(5.0, -40.0);
                self.ftexts.push(FText { pos: p, text: "¡Nivel superado!".into(), t: 0.0, big: true });
                self.refresh_ctx();
            }
        }
    }

    /// Objetos y candados de la sala (antes de las entidades).
    pub(super) fn draw_delve(&self) {
        for p in &self.pickups {
            let c = p.center();
            let bob = ((self.time * 3.0).sin() * 1.0).round();
            match p.kind {
                b'N' => {
                    // llave de jade que flota y brilla
                    draw_ellipse(c.x, c.y + 6.0, 4.0, 1.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
                    draw_circle(c.x - 2.0, c.y - 2.0 + bob, 2.5, hex(0x3ec9a0));
                    draw_circle(c.x - 2.0, c.y - 2.0 + bob, 1.0, hex(0x0b3e32));
                    draw_rectangle(c.x, c.y - 2.5 + bob, 6.0, 1.2, hex(0x3ec9a0));
                    draw_rectangle(c.x + 4.0, c.y - 1.3 + bob, 1.0, 2.0, hex(0x3ec9a0));
                    draw_circle_lines(c.x, c.y - 2.0 + bob, 7.0 + (self.time * 4.0).sin(), 0.5, with_alpha(hex(0xa8f4d8), 0.5));
                }
                _ => {
                    // cofre de madera con herrajes de oro
                    draw_ellipse(c.x, c.y + 6.0, 8.0, 2.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
                    draw_rectangle(c.x - 7.0, c.y - 4.0, 14.0, 9.0, hex(0x6e4422));
                    draw_rectangle(c.x - 7.0, c.y - 7.0, 14.0, 4.0, hex(0x8a5a2b));
                    draw_rectangle(c.x - 7.0, c.y - 3.5, 14.0, 1.0, hex(0xe8b430));
                    draw_rectangle(c.x - 1.0, c.y - 4.0, 2.0, 3.0, hex(0xfff28a));
                    draw_rectangle_lines(c.x - 7.0, c.y - 7.0, 14.0, 13.0, 0.5, hex(0x2a1408));
                }
            }
        }
        // candados: puerta de piedra con un disco de jade
        for (x, y) in (0..self.zone.h).flat_map(|y| (0..self.zone.w).map(move |x| (x, y))) {
            if let Cell::Candado(_) = self.zone.at(x as i32, y as i32) {
                let (px, py) = (x as f32 * TS, y as f32 * TS);
                draw_rectangle(px + 1.0, py + 1.0, 14.0, 14.0, hex(0x4a4038));
                draw_rectangle_lines(px + 1.0, py + 1.0, 14.0, 14.0, 0.5, hex(0x1a1410));
                draw_circle(px + 8.0, py + 8.0, 3.5, hex(0x1d7a62));
                draw_circle(px + 8.0, py + 8.0, 1.5, hex(0xa8f4d8));
            }
        }
    }
}

/// Botín de un cofre: una pieza de equipo que aún no se tiene (o un consumible) y cacao según el nivel.
pub fn chest_loot(level: u8, seed: u64, inv: &inventory::Inventory) -> (Option<String>, u32) {
    let mut r = Rng::new(seed);
    let cat = inventory::catalogo();
    let owned = |id: &str| inv.count(id) > 0 || inv.worn.iter().flatten().any(|w| w == id);
    let missing: Vec<&inventory::EquipDef> = cat.equipo.iter().filter(|e| e.precio > 0 && !owned(&e.id)).collect();
    let item = if !missing.is_empty() && r.chance(0.55) {
        Some(missing[r.next_u32() as usize % missing.len()].id.clone())
    } else {
        Some(cat.consumibles[r.next_u32() as usize % cat.consumibles.len()].id.clone())
    };
    let cacao = 10 + level as u32 * 6 + r.next_u32() % 10;
    (item, cacao)
}

fn miniquad_time() -> f64 {
    macroquad::miniquad::date::now()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpg::world::Input;

    /// Lleva al héroe a una sala por su id, como si cruzara una puerta.
    fn go(w: &mut World, room: usize) {
        let level = w.delve.as_ref().unwrap().d.level;
        w.enter(&rooms::room_id(level, room), b'A');
    }

    #[test]
    fn the_temple_portal_leads_into_the_next_level_of_the_mictlan() {
        let mut w = World::new();
        w.flags.insert("semilla".into(), 42);
        w.enter("mictlan", b'E');
        let dv = w.delve.as_ref().expect("dentro de la mazmorra");
        assert_eq!(dv.d.level, 1);
        assert_eq!(w.zone.id, rooms::room_id(1, dv.d.entrance));
        assert!(w.zone.dungeon);
        assert_eq!(w.dungeons[&1].visitas, 1);
        // salir por la escalera de la entrada regresa a Tamoanchan y olvida la mazmorra
        w.enter("tamoanchan", b'A');
        assert!(w.delve.is_none());
        // la segunda visita es otra mazmorra
        w.enter("mictlan", b'E');
        assert_eq!(w.dungeons[&1].visitas, 2);
    }

    #[test]
    fn a_key_opens_its_lock_and_beating_the_guardian_clears_the_level() {
        let mut w = World::new();
        w.flags.insert("semilla".into(), 7);
        w.enter_dungeon(2);
        let d = w.delve.as_ref().unwrap().d.clone();
        // ir a la sala de la llave y tomarla
        let key_room = (0..d.rooms.len()).find(|&i| matches!(d.rooms[i].kind, RoomKind::Llave(0))).unwrap();
        go(&mut w, key_room);
        let key = w.pickups.iter().find(|p| p.kind == b'N').copied().expect("la llave está en el suelo");
        w.hero.pos = key.center() - super::super::world::FEET / 2.0;
        w.update(1.0 / 60.0, Input::default());
        assert_eq!(w.delve.as_ref().unwrap().prog.keys, vec![0]);
        // la puerta con el candado 0
        let (room, dir) = d.rooms.iter().enumerate().find_map(|(i, r)| r.doors.iter().position(|x| x.is_some_and(|x| x.lock == Some(0))).map(|dir| (i, dir))).unwrap();
        go(&mut w, room);
        let (x, y) = rooms::door_tiles(dir)[0];
        assert!(matches!(w.zone.at(x as i32, y as i32), Cell::Candado(0)));
        let inside = match dir {
            0 => (x, y + 1),
            1 => (x - 1, y),
            2 => (x, y - 1),
            _ => (x + 1, y),
        };
        w.hero.pos = zone::tile_center(inside.0, inside.1);
        w.foes.clear();
        w.update(1.0 / 60.0, Input::default());
        assert!(matches!(w.zone.at(x as i32, y as i32), Cell::Salida(_)), "el candado se abrió");
        // el guardián: élite; al vencerlo el nivel queda superado
        go(&mut w, d.guardian);
        assert!(w.zone.guardian);
        assert!(!w.foes.is_empty() && w.foes.iter().all(|f| f.elite));
        for f in w.foes.iter_mut() {
            f.receive(9999, Vec2::ZERO, 777, true, Vec2::ZERO);
        }
        for _ in 0..60 {
            w.update(1.0 / 60.0, Input::default());
        }
        assert!(w.dungeons[&2].superada, "nivel 2 superado");
        assert_eq!(w.next_level(), 1, "el 1 sigue pendiente");
        assert!(w.want_save);
    }

    #[test]
    fn a_cleared_room_stays_empty_when_you_come_back() {
        let mut w = World::new();
        w.flags.insert("semilla".into(), 3);
        w.enter_dungeon(1);
        let d = w.delve.as_ref().unwrap().d.clone();
        let fight = (0..d.rooms.len()).find(|&i| d.rooms[i].kind == RoomKind::Combate).unwrap();
        go(&mut w, fight);
        assert!(!w.foes.is_empty());
        for f in w.foes.iter_mut() {
            f.receive(9999, Vec2::ZERO, 1, true, Vec2::ZERO);
        }
        for _ in 0..60 {
            w.update(1.0 / 60.0, Input::default());
        }
        go(&mut w, d.entrance);
        go(&mut w, fight);
        assert!(w.foes.is_empty(), "no reaparecen");
    }

    #[test]
    fn chests_give_something_you_lack() {
        let inv = inventory::Inventory::default();
        for s in 0..50 {
            let (item, cacao) = chest_loot(3, s, &inv);
            let id = item.unwrap();
            assert!(inventory::equip_def(&id).is_some() || inventory::consum_def(&id).is_some());
            assert!(!inv.worn.iter().flatten().any(|w| *w == id), "no da lo que ya traes puesto");
            assert!(cacao >= 28);
        }
    }
}
