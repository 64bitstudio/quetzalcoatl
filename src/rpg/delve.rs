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
    /// Mazmorra del día (ticket 057): día juliano y segundos que lleva dentro.
    pub daily: Option<(i64, f32)>,
}

/// Récord local de la mazmorra del día (ticket 057), por fecha.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct DailyRecord {
    pub intentos: u32,
    /// Mejor tiempo hasta vencer al guardián (segundos), si se venció.
    pub mejor: Option<f32>,
}

/// Nivel del Mictlán de la mazmorra del día: sale de la fecha, igual para todos.
pub fn daily_level(jdn: i64) -> u8 {
    1 + jdn.rem_euclid(9) as u8
}

/// La mazmorra del día: misma fecha, misma mazmorra (no depende de la partida).
pub fn daily_dungeon(jdn: i64) -> Dungeon {
    dungeon::generate(daily_level(jdn), crate::calendar::daily_seed(jdn))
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
    /// Navegación de la oferta de un dios: izquierda/derecha eligen, aceptar toma el don, volver la deja para
    /// después (la ofrenda sigue en la sala).
    pub fn offer_input(&mut self, i: super::menu::MenuInput) {
        use super::menu::MenuInput as I;
        let Some(o) = self.offer.as_mut() else { return };
        let n = o.options.len().max(1);
        match i {
            I::Left | I::Up => o.cursor = (o.cursor + n - 1) % n,
            I::Right | I::Down => o.cursor = (o.cursor + 1) % n,
            I::Back => {
                self.offer = None;
                self.offer_cool = 1.5;
            }
            I::Accept => {
                let o = self.offer.take().unwrap();
                if let Some(choice) = o.options.get(o.cursor).copied() {
                    self.take_boon(choice);
                }
                self.pickups.retain(|p| p.kind != b'Q');
                if let Some(dv) = self.delve.as_mut() {
                    dv.prog.looted.push(o.room);
                }
            }
        }
    }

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
        self.delve = Some(Delve { d, prog: Progress::default(), room: entrance, daily: None });
        self.enter(&rooms::room_id(level, entrance), b'E');
        self.notice = Some((format!("Mictlán, nivel {level}: {}", rooms::LEVEL_NAMES[(level - 1) as usize]), NOTICE_TIME));
    }

    /// Entra a la mazmorra del día `jdn` (ticket 057). No toca la historia: no cuenta como visita ni como nivel
    /// superado, no dispara escenas y las misiones no avanzan mientras se está dentro.
    pub fn enter_daily(&mut self, jdn: i64) {
        let d = daily_dungeon(jdn);
        let (level, entrance) = (d.level, d.entrance);
        self.delve = Some(Delve { d, prog: Progress::default(), room: entrance, daily: Some((jdn, 0.0)) });
        self.tonalli.entry(crate::calendar::date_key(jdn)).or_default().intentos += 1;
        self.want_save = true;
        self.enter(&rooms::room_id(level, entrance), b'E');
        let t = crate::calendar::Tonalli::of(jdn);
        self.notice = Some((format!("Tonalli del día, {}: nivel {level}, {}", t.name(), rooms::LEVEL_NAMES[(level - 1) as usize]), NOTICE_TIME + 1.0));
    }

    /// ¿Se está dentro de la mazmorra del día?
    pub fn in_daily(&self) -> bool {
        self.delve.as_ref().is_some_and(|d| d.daily.is_some())
    }

    /// Zona por id: una sala de la mazmorra en curso, o una zona de archivo.
    pub fn load_zone(&self, id: &str) -> Result<Zone, String> {
        if let (Some((level, room)), Some(dv)) = (rooms::parse_room_id(id), &self.delve) {
            if dv.d.level == level && room < dv.d.rooms.len() {
                return Ok(rooms::build(&dv.d, room, &dv.prog));
            }
        }
        // el mundo abierto: el que se dejó al bajar, o uno nuevo con la semilla de la partida (067)
        if id == zone::MUNDO {
            if let Some((z, _)) = &self.mundo_vuelta {
                return Ok(z.clone());
            }
            // ya en el mundo abierto (reaparecer tras caer): el mismo, con sus habitantes y cambios
            if self.zone.abierto.is_some() {
                return Ok(self.zone.clone());
            }
            let semilla = self.flags.get("semilla").map(|&s| s as u64).unwrap_or(21);
            return Ok(Zone::abierta(std::sync::Arc::new(crate::mundo::Mundo::new(semilla))));
        }
        let mut z = zone::load(id)?;
        self.apply_works(&mut z);
        Ok(z)
    }

    /// Levanta las obras de la zona cuyas condiciones ya se cumplen (Tamoanchan crece con la historia, ticket 055).
    pub fn apply_works(&self, z: &mut Zone) {
        let works = z.works.clone();
        for ((x, y, w, h), cell, conds) in works {
            if self.with_facts(|f| conds.iter().all(|c| c.ok(f))) {
                for ty in y..y + h {
                    for tx in x..x + w {
                        z.set(tx, ty, cell);
                    }
                }
            }
        }
    }

    /// Un cuadro dentro de la mazmorra: objetos, candados, sala limpia y guardián.
    pub(super) fn update_delve(&mut self, dt: f32) {
        self.lock_hint = (self.lock_hint - dt).max(0.0);
        // reloj de la mazmorra del día (mientras su guardián siga en pie)
        let alive_boss = self.foes.iter().any(|f| f.boss.is_some() && f.alive());
        if let Some((_, t)) = self.delve.as_mut().and_then(|d| d.daily.as_mut()) {
            if alive_boss || !self.zone.guardian {
                *t += dt;
            }
        }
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
        // la ofrenda de un dios no se toma al pisarla: se abre su oferta (ticket 042)
        if let Some(i) = taken {
            if self.pickups[i].kind == b'Q' {
                if self.offer.is_none() && self.offer_cool <= 0.0 {
                    let seed = dv.d.seed ^ (room as u64 * 977);
                    self.offer = Some(super::gifts::make_offer(&self.hero.gifts.build, seed, level, room));
                }
                return;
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
                    // a veces el cofre guarda un Códice
                    if crate::rng::Rng::new(seed ^ 0xc0d1ce).chance(0.25) {
                        if let Some(c) = super::gifts::pick_codex(&self.hero.gifts.codices, seed) {
                            self.hero.gifts.codices.add(c);
                            *self.flags.entry("codices_hallados".into()).or_default() += 1;
                            self.notice = Some((super::gift_fx::codex_notice(c), NOTICE_TIME + 2.0));
                            return;
                        }
                    }
                    let (item, cacao) = chest_loot(level, seed, &self.hero.inv);
                    let cacao = if self.hero.gifts.codices.has(crate::codex::CodexId::Huesos) { cacao * 2 } else { cacao };
                    self.hero.cacao += cacao;
                    let name = item.as_deref().and_then(inventory::name_of);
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
            let kind = dv.d.rooms[room].kind;
            let seed = dv.d.seed ^ (room as u64 * 4099);
            // Códices de limpieza: Maíz (sin recibir daño) y Sol (en menos de 30 s)
            if !self.room_hurt && self.hero.gifts.codices.has(crate::codex::CodexId::Maiz) && self.hero.gifts.maize < 12 {
                self.hero.gifts.maize += 4;
                self.apply_gifts();
                self.ftexts.push(FText { pos: self.hero.pos + vec2(5.0, -40.0), text: "+4 vida máxima".into(), t: 0.0, big: true });
            }
            if self.room_time < 30.0 && self.hero.gifts.codices.has(crate::codex::CodexId::Sol) && self.room_xp > 0 {
                let xp = self.room_xp;
                self.gain_xp(xp);
            }
            // superar una sala de reto da un Códice
            if kind == RoomKind::Reto {
                if let Some(c) = super::gifts::pick_codex(&self.hero.gifts.codices, seed) {
                    self.hero.gifts.codices.add(c);
                    *self.flags.entry("codices_hallados".into()).or_default() += 1;
                    self.notice = Some((super::gift_fx::codex_notice(c), NOTICE_TIME + 2.0));
                }
            }
            if self.zone.guardian && self.in_daily() {
                // la mazmorra del día: solo el récord (la historia no se entera)
                let (jdn, secs) = self.delve.as_ref().and_then(|d| d.daily).unwrap_or_default();
                let r = self.tonalli.entry(crate::calendar::date_key(jdn)).or_default();
                let best = r.mejor.map_or(secs, |b| b.min(secs));
                r.mejor = Some(best);
                self.want_save = true;
                let mmss = |s: f32| format!("{}:{:02}", s as u32 / 60, s as u32 % 60);
                self.notice = Some((format!("¡Tonalli superado en {}! Récord del día: {}", mmss(secs), mmss(best)), NOTICE_TIME + 2.0));
                let p = self.hero.pos + vec2(5.0, -40.0);
                self.ftexts.push(FText { pos: p, text: "¡Tonalli superado!".into(), t: 0.0, big: true });
            } else if self.zone.guardian {
                let m = self.dungeons.entry(level).or_default();
                let first = !m.superada;
                m.superada = true;
                // escena de la primera vez que se supera el nivel (ticket 049)
                if first {
                    self.try_trigger(&super::scene::Disparador::Superar(level));
                }
                self.want_save = true;
                let text = if level == 9 {
                    "¡Mictlantecuhtli cae! Los huesos preciosos son tuyos.".to_string()
                } else {
                    format!("¡Venciste al guardián de {}!", rooms::LEVEL_NAMES[(level - 1) as usize])
                };
                self.notice = Some((text, NOTICE_TIME + 1.0));
                let p = self.hero.pos + vec2(5.0, -40.0);
                self.ftexts.push(FText { pos: p, text: "¡Nivel superado!".into(), t: 0.0, big: true });
            }
        }
    }

    /// ¿Está sellada la sala? (el guardián sigue vivo: no se puede salir).
    pub fn sealed(&self) -> bool {
        self.zone.guardian && self.foes.iter().any(|f| f.boss.is_some() && f.alive())
    }

    /// Objetos y candados de la sala (antes de las entidades).
    pub(super) fn draw_delve(&self) {
        // sellos de obsidiana en las puertas mientras viva el guardián
        if self.sealed() {
            for (x, y) in (0..self.zone.h).flat_map(|y| (0..self.zone.w).map(move |x| (x, y))) {
                if let Cell::Salida(_) = self.zone.at(x as i32, y as i32) {
                    let (px, py) = (x as f32 * TS, y as f32 * TS);
                    draw_rectangle(px + 1.0, py + 1.0, 14.0, 14.0, hex(0x1a1626));
                    for k in 0..3 {
                        draw_rectangle(px + 3.0 + k as f32 * 4.0, py + 1.0, 1.5, 14.0, hex(0x6a5a90));
                    }
                }
            }
        }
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
                b'Q' => {
                    // ofrenda: basamento con la pluma del dios, que brilla
                    let glow = ((self.time * 3.0).sin() + 1.0) * 0.5;
                    draw_ellipse(c.x, c.y + 6.0, 10.0, 3.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
                    draw_rectangle(c.x - 8.0, c.y - 2.0, 16.0, 8.0, hex(0x6a5e52));
                    draw_rectangle(c.x - 6.0, c.y - 6.0, 12.0, 4.0, hex(0x968672));
                    draw_rectangle_lines(c.x - 8.0, c.y - 2.0, 16.0, 8.0, 0.5, hex(0x2a2420));
                    draw_triangle(vec2(c.x, c.y - 20.0 + bob), vec2(c.x - 3.0, c.y - 7.0), vec2(c.x + 3.0, c.y - 7.0), hex(0x22c77a));
                    draw_line(c.x, c.y - 20.0 + bob, c.x, c.y - 7.0, 0.5, hex(0xd8343a));
                    draw_circle_lines(c.x, c.y - 10.0, 10.0 + glow * 3.0, 0.5, with_alpha(hex(0xf2c14e), 0.4 + glow * 0.4));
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
    } else if !cat.materiales.is_empty() && r.chance(0.4) {
        // un material para el artesano (ticket 055)
        Some(cat.materiales[r.next_u32() as usize % cat.materiales.len()].id.clone())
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
        w.enter(zone::MUNDO, b'A');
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
        // el guardián del nivel 2 (Tepetl); al vencerlo el nivel queda superado
        go(&mut w, d.guardian);
        assert!(w.zone.guardian);
        assert!(w.foes.iter().any(|f| f.kind == crate::rpg::foe::FoeKind::GuardianCerro));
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

    /// Lleva al héroe a la sala del guardián del nivel con vida de sobra.
    fn guardian_room(level: u8, review: bool) -> World {
        let mut w = World::new();
        w.flags.insert("semilla".into(), 21);
        if review {
            w.dungeons.entry(level).or_default().superada = true;
        }
        w.enter_dungeon(level);
        let d = w.delve.as_ref().unwrap().d.clone();
        go(&mut w, d.guardian);
        w.traps.clear();
        w.hero.boons.vida = 9999;
        w.hero.recompute();
        w.hero.hp = w.hero.max_hp;
        w
    }

    #[test]
    fn the_autopilot_beats_every_guardian_going_through_phase_two() {
        for level in [1u8, 2, 4, 5, 7, 8] {
            let mut w = guardian_room(level, false);
            let kind = crate::rpg::guardian::of_level(level).unwrap();
            assert!(w.foes.iter().any(|f| f.kind == kind), "nivel {level}: falta su guardián");
            assert!(w.boss_intro > 0.0, "presentación la primera vez");
            let mut phase2 = false;
            let mut frames = 0u32;
            let mut hurt = false;
            while !w.dungeons[&level].superada && frames < 60 * 240 {
                let i = w.auto_fight(frames);
                w.update(1.0 / 60.0, i);
                hurt |= w.hero.hp < w.hero.max_hp;
                phase2 |= w.foes.iter().any(|f| f.boss.is_some_and(|b| b.phase2));
                frames += 1;
            }
            assert!(w.dungeons[&level].superada, "nivel {level}: el piloto no venció a {kind:?} en {frames} cuadros");
            assert!(phase2, "nivel {level}: nunca entró en fase 2");
            assert!(hurt, "nivel {level}: el guardián sí atacó");
        }
    }

    #[test]
    fn the_autopilot_in_god_mode_finishes_each_major_boss_through_its_three_phases() {
        for level in [3u8, 6, 9] {
            let mut w = guardian_room(level, false);
            let kind = crate::rpg::guardian::of_level(level).unwrap();
            assert!(w.foes.iter().any(|f| f.kind == kind), "nivel {level}: falta {kind:?}");
            let mut phases = [false; 3];
            let mut frames = 0u32;
            while !w.dungeons[&level].superada && frames < 60 * 420 {
                // modo dios: vida llena siempre
                w.hero.hp = w.hero.max_hp;
                let i = w.auto_fight(frames);
                w.update(1.0 / 60.0, i);
                if let Some(b) = w.foes.iter().find_map(|f| f.boss) {
                    phases[b.phase() as usize] = true;
                }
                frames += 1;
            }
            assert!(w.dungeons[&level].superada, "nivel {level}: el piloto no venció a {kind:?} en {frames} cuadros; quedan {:?}", w.foes.iter().map(|f| (f.kind, f.hp, f.center(), f.state)).collect::<Vec<_>>());
            assert_eq!(phases, [true; 3], "nivel {level}: no pasó por las tres fases");
        }
    }

    #[test]
    fn the_guardian_room_is_sealed_until_the_guardian_falls() {
        let mut w = guardian_room(1, false);
        let d = w.delve.as_ref().unwrap().d.clone();
        let dir = d.rooms[d.guardian].doors.iter().position(|x| x.is_some()).unwrap();
        let (x, y) = rooms::door_tiles(dir)[0];
        let room = w.zone.id.clone();
        w.hero.pos = zone::tile_center(x, y);
        for _ in 0..30 {
            w.hero.hp = w.hero.max_hp;
            w.update(1.0 / 60.0, Input::default());
        }
        assert_eq!(w.zone.id, room, "no se puede salir con el guardián vivo");
        assert!(w.sealed());
        for f in w.foes.iter_mut() {
            f.hidden = false;
            f.hurt_by_effect(99_999);
        }
        assert!(!w.sealed(), "al caer el guardián se abre");
    }

    #[test]
    fn standing_on_a_sealed_door_never_traps_the_hero() {
        // hallazgo del ticket 047: la puerta contaba como punto seguro y la sala sellada regresaba al héroe a la
        // misma puerta en cada cuadro
        let mut w = guardian_room(1, false);
        let d = w.delve.as_ref().unwrap().d.clone();
        let dir = d.rooms[d.guardian].doors.iter().position(|x| x.is_some()).unwrap();
        let (x, y) = rooms::door_tiles(dir)[0];
        w.hero.pos = zone::tile_center(x, y) - crate::rpg::world::FEET / 2.0;
        w.hero.last_safe = w.hero.pos;
        // el guardián sigue vivo (la sala sellada) pero quieto y escondido, para que no estorbe
        w.foes.retain(|f| f.boss.is_some());
        for f in w.foes.iter_mut() {
            f.hidden = true;
            f.stun(99.0);
        }
        w.party = crate::rpg::party::Party::default();
        assert!(w.sealed());
        let start = w.hero_center();
        let inward = (zone::tile_center(12, 7) - start).normalize();
        let input = Input { left: inward.x < -0.3, right: inward.x > 0.3, up: inward.y < -0.3, down: inward.y > 0.3, ..Default::default() };
        for _ in 0..60 {
            w.hero.hp = w.hero.max_hp;
            w.update(1.0 / 60.0, input);
        }
        assert!((w.hero_center() - start).length() > 20.0, "se aleja de la puerta: {start:?} -> {:?}", w.hero_center());
        assert!(!matches!(w.zone.cell_under(w.hero.last_safe), crate::rpg::zone::Cell::Salida(_)));
    }

    #[test]
    fn a_repeated_dungeon_brings_the_review_version_of_its_guardian() {
        let w = guardian_room(4, true);
        let g = w.foes.iter().find(|f| f.boss.is_some()).unwrap();
        assert!(g.boss.unwrap().review);
        assert_eq!(g.max_hp, crate::rpg::guardian::review_hp(g.kind.max_hp()));
        assert_eq!(w.boss_intro, 0.0, "sin presentación");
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
            assert!(inventory::name_of(&id).is_some());
            assert!(!inv.worn.iter().flatten().any(|w| *w == id), "no da lo que ya traes puesto");
            assert!(cacao >= 28);
        }
    }
}
