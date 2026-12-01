//! Menús del RPG (ticket 038): equipo, bolsa, estado y opciones, con la fuente y los marcos del rediseño.
//!
//! La navegación es lógica pura (`Menu::navigate`): pestañas con izquierda/derecha, cursor con arriba/abajo,
//! aceptar y volver. Lo que el jugador decide sale como `MenuAction` y el mundo lo aplica.

use macroquad::prelude::*;

use super::inventory::{self, Inventory, Ranura, RANURAS};
use super::stats::{self, Attrs};
use super::world::Hero;
use crate::art::hex;
use crate::font;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Equipo,
    Bolsa,
    Estado,
    Grupo,
    Diario,
    Codice,
    Opciones,
}

pub const TABS: [Tab; 7] = [Tab::Equipo, Tab::Bolsa, Tab::Estado, Tab::Grupo, Tab::Diario, Tab::Codice, Tab::Opciones];

impl Tab {
    pub fn name(self) -> &'static str {
        match self {
            Tab::Equipo => "Equipo",
            Tab::Bolsa => "Bolsa",
            Tab::Estado => "Estado",
            Tab::Grupo => "Grupo",
            Tab::Diario => "Diario",
            Tab::Codice => "Códice",
            Tab::Opciones => "Opciones",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuInput {
    Left,
    Right,
    Up,
    Down,
    Accept,
    Back,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum MenuAction {
    Equip(String),
    Unequip(Ranura),
    Use(String),
    /// Activar o dejar en la aldea al miembro del grupo (ticket 047).
    ToggleMember(usize),
    ToggleFullscreen,
    Quit,
    Close,
}

/// Opciones del menú de opciones.
pub const OPTIONS: [&str; 3] = ["Pantalla completa", "Volver al juego", "Salir del juego"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Menu {
    pub open: bool,
    pub tab: usize,
    pub cursor: usize,
    /// En Equipo: eligiendo pieza para esta ranura (cursor dentro de la lista de candidatas).
    pub picking: Option<usize>,
    pub pick_cursor: usize,
    /// Miembros del grupo (lo pone el mundo antes de navegar; la pestaña Grupo los lista).
    pub party_n: usize,
    /// Entradas del diario (también las pone el mundo).
    pub journal_n: usize,
    /// Entradas descubiertas del códice (075).
    pub codice_n: usize,
}

/// Piezas de la bolsa que caben en una ranura.
pub fn candidates(inv: &Inventory, r: Ranura) -> Vec<String> {
    let mut v: Vec<String> = inv.bag.iter().filter(|s| inventory::equip_def(&s.id).is_some_and(|d| d.ranura == r)).map(|s| s.id.clone()).collect();
    v.dedup();
    v
}

impl Menu {
    pub fn open_at(&mut self, tab: Tab) {
        *self = Menu { open: true, tab: TABS.iter().position(|t| *t == tab).unwrap_or(0), party_n: self.party_n, journal_n: self.journal_n, codice_n: self.codice_n, ..Default::default() };
    }

    pub fn tab(&self) -> Tab {
        TABS[self.tab]
    }

    fn len(&self, inv: &Inventory) -> usize {
        match self.tab() {
            Tab::Equipo => RANURAS.len(),
            Tab::Bolsa => inv.bag.len(),
            Tab::Estado => 0,
            Tab::Grupo => self.party_n,
            Tab::Diario => self.journal_n,
            Tab::Codice => self.codice_n,
            Tab::Opciones => OPTIONS.len(),
        }
    }

    /// Un paso de navegación. Devuelve la acción que el mundo debe aplicar, si hay.
    pub fn navigate(&mut self, i: MenuInput, inv: &Inventory) -> Option<MenuAction> {
        if let Some(slot) = self.picking {
            let cands = candidates(inv, RANURAS[slot]);
            // la última entrada de la lista es "quitar" (solo en ranuras que se pueden vaciar)
            let removable = matches!(RANURAS[slot], Ranura::Pectoral | Ranura::Sandalias) && inv.worn[slot].is_some();
            let n = cands.len() + removable as usize;
            match i {
                MenuInput::Up => self.pick_cursor = (self.pick_cursor + n.max(1) - 1) % n.max(1),
                MenuInput::Down => self.pick_cursor = (self.pick_cursor + 1) % n.max(1),
                MenuInput::Back | MenuInput::Left | MenuInput::Right => self.picking = None,
                MenuInput::Accept => {
                    self.picking = None;
                    if self.pick_cursor < cands.len() {
                        return Some(MenuAction::Equip(cands[self.pick_cursor].clone()));
                    } else if removable {
                        return Some(MenuAction::Unequip(RANURAS[slot]));
                    }
                }
            }
            return None;
        }
        let n = self.len(inv);
        match i {
            MenuInput::Left => {
                self.tab = (self.tab + TABS.len() - 1) % TABS.len();
                self.cursor = 0;
            }
            MenuInput::Right => {
                self.tab = (self.tab + 1) % TABS.len();
                self.cursor = 0;
            }
            MenuInput::Up if n > 0 => self.cursor = (self.cursor + n - 1) % n,
            MenuInput::Down if n > 0 => self.cursor = (self.cursor + 1) % n,
            MenuInput::Up | MenuInput::Down => {}
            MenuInput::Back => {
                self.open = false;
                return Some(MenuAction::Close);
            }
            MenuInput::Accept => match self.tab() {
                Tab::Equipo => {
                    self.picking = Some(self.cursor);
                    self.pick_cursor = 0;
                }
                Tab::Bolsa => {
                    let id = inv.bag.get(self.cursor)?.id.clone();
                    let act = if inventory::consum_def(&id).is_some() { MenuAction::Use(id) } else { MenuAction::Equip(id) };
                    // el cursor no se sale de la lista si la pila desaparece
                    return Some(act);
                }
                Tab::Estado => {}
                Tab::Grupo if self.cursor < self.party_n => return Some(MenuAction::ToggleMember(self.cursor)),
                Tab::Grupo | Tab::Diario | Tab::Codice => {}
                Tab::Opciones => {
                    return Some(match self.cursor {
                        0 => MenuAction::ToggleFullscreen,
                        1 => {
                            self.open = false;
                            MenuAction::Close
                        }
                        _ => MenuAction::Quit,
                    })
                }
            },
        }
        None
    }

    /// Ajusta el cursor si la lista se acortó (después de usar el último de algo).
    pub fn clamp(&mut self, inv: &Inventory) {
        let n = self.len(inv);
        if n == 0 {
            self.cursor = 0;
        } else if self.cursor >= n {
            self.cursor = n - 1;
        }
    }
}

/// Teclas del menú en este cuadro.
pub fn read_input() -> Option<MenuInput> {
    let p = |ks: &[KeyCode]| ks.iter().any(|k| is_key_pressed(*k));
    if p(&[KeyCode::Left, KeyCode::A, KeyCode::Q]) {
        Some(MenuInput::Left)
    } else if p(&[KeyCode::Right, KeyCode::D, KeyCode::Tab]) {
        Some(MenuInput::Right)
    } else if p(&[KeyCode::Up, KeyCode::W]) {
        Some(MenuInput::Up)
    } else if p(&[KeyCode::Down, KeyCode::S]) {
        Some(MenuInput::Down)
    } else if p(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Z, KeyCode::J, KeyCode::E]) {
        Some(MenuInput::Accept)
    } else if p(&[KeyCode::Escape, KeyCode::X, KeyCode::Backspace]) {
        Some(MenuInput::Back)
    } else {
        None
    }
}

// ---------------------------------------------------------------- dibujo

/// Fondo del panel y colores de texto (la prueba de contraste los revisa).
pub const PANEL: Color = Color { r: 0.05, g: 0.035, b: 0.07, a: 0.96 };
pub const TEXT: u32 = 0xf2e6c9;
pub const DIM: u32 = 0xb8aa90;
pub const GOLD: u32 = 0xf2c14e;
pub const UP: u32 = 0x6fe08a;
pub const DOWN: u32 = 0xff7a6a;
pub const SEL: Color = Color { r: 0.28, g: 0.16, b: 0.3, a: 0.95 };

fn attr_rows(a: Attrs) -> [(&'static str, i32); 5] {
    [("Vida", a.vida), ("Fuerza", a.fuerza), ("Tonalli", a.tonalli), ("Defensa", a.defensa), ("Agilidad", a.agilidad)]
}

/// Dibuja el menú abierto (cámara de pantalla activa).
/// Lo que la pestaña Estado muestra de la partida además del héroe: el final alcanzado (053), el récord del día
/// (057) y el registro de partida (058).
pub struct StatusInfo<'a> {
    pub ending: Option<&'a str>,
    /// Récord de hoy: (día del tonalpohualli, récord e intentos).
    pub daily: Option<(&'a str, &'a str)>,
    pub log: &'a super::save::Registro,
    /// Lo descubierto del códice, en orden (075).
    pub codice: &'a [&'static super::codice::Entrada],
}

pub fn draw(m: &Menu, hero: &Hero, party: &super::party::Party, journal: &[super::quests::Entry], info: &StatusInfo, time: f32) {
    let (ending, daily, log) = (info.ending, info.daily, info.log);
    let (x, y, w, h) = (14.0, 12.0, crate::art::VW - 28.0, crate::art::VH - 24.0);
    draw_rectangle(0.0, 0.0, crate::art::VW, crate::art::VH, Color::new(0.0, 0.0, 0.0, 0.45));
    draw_rectangle(x, y, w, h, PANEL);
    crate::codice::ornate_frame(x, y, w, h, hex(GOLD));
    // pestañas
    let mut tx = x + 12.0;
    for (i, t) in TABS.iter().enumerate() {
        let tw = font::text_width(t.name(), 1.0) + 10.0;
        if i == m.tab {
            draw_rectangle(tx - 2.0, y + 8.0, tw, 11.0, SEL);
        }
        font::draw(t.name(), tx + 3.0, y + 10.0, 1.0, hex(if i == m.tab { GOLD } else { DIM }));
        tx += tw + 4.0;
    }
    let inv = &hero.inv;
    let (lx, ly) = (x + 12.0, y + 28.0);
    let row = |i: usize| ly + i as f32 * 12.0;
    let sel = |i: usize, on: bool, wd: f32| {
        if on {
            draw_rectangle(lx - 3.0, row(i) - 2.0, wd, 11.0, SEL);
        }
    };
    let detail_x = x + w * 0.52;
    match m.tab() {
        Tab::Equipo => {
            for (i, r) in RANURAS.iter().enumerate() {
                sel(i, i == m.cursor && m.picking.is_none(), w * 0.47);
                font::draw(r.name(), lx, row(i), 1.0, hex(DIM));
                let name = inv.worn[i].as_deref().and_then(inventory::equip_def).map(|d| d.nombre.as_str()).unwrap_or("—");
                font::draw(name, lx + 52.0, row(i), 1.0, hex(TEXT));
            }
            if let Some(slot) = m.picking {
                // lista de candidatas con su comparación
                let cands = candidates(inv, RANURAS[slot]);
                font::draw_s(&format!("Elegir {}", RANURAS[slot].name().to_lowercase()), detail_x, ly - 2.0, 1.0, hex(GOLD));
                if cands.is_empty() && inv.worn[slot].is_none() {
                    font::draw("No tienes piezas para esta ranura.", detail_x, row(1), 1.0, hex(DIM));
                }
                for (k, id) in cands.iter().enumerate() {
                    let d = inventory::equip_def(id).unwrap();
                    if k == m.pick_cursor {
                        draw_rectangle(detail_x - 3.0, row(k + 1) - 2.0, w * 0.45, 11.0, SEL);
                    }
                    font::draw(&d.nombre, detail_x, row(k + 1), 1.0, hex(TEXT));
                }
                let removable = matches!(RANURAS[slot], Ranura::Pectoral | Ranura::Sandalias) && inv.worn[slot].is_some();
                if removable {
                    let k = cands.len();
                    if k == m.pick_cursor {
                        draw_rectangle(detail_x - 3.0, row(k + 1) - 2.0, w * 0.45, 11.0, SEL);
                    }
                    font::draw("Quitar", detail_x, row(k + 1), 1.0, hex(DIM));
                }
                if let Some(id) = cands.get(m.pick_cursor) {
                    draw_compare(inv, id, detail_x, row(cands.len() + 2) + 4.0);
                }
            } else if let Some(d) = inv.worn[m.cursor].as_deref().and_then(inventory::equip_def) {
                draw_item(&d.nombre, &d.desc, d.bonos.attrs(), detail_x, ly, w * 0.44);
            }
        }
        Tab::Bolsa => {
            if inv.bag.is_empty() {
                font::draw("La bolsa está vacía.", lx, row(0), 1.0, hex(DIM));
            }
            let start = m.cursor.saturating_sub(10);
            for (i, s) in inv.bag.iter().enumerate().skip(start).take(11) {
                let r = i - start;
                sel(r, i == m.cursor, w * 0.47);
                let name = inventory::name_of(&s.id).unwrap_or_default().to_string();
                font::draw(&name, lx, row(r), 1.0, hex(TEXT));
                if s.count > 1 {
                    let c = format!("×{}", s.count);
                    font::draw(&c, lx + w * 0.44 - font::text_width(&c, 1.0), row(r), 1.0, hex(DIM));
                }
            }
            font::draw(&format!("{}/{} lugares", inv.bag.len(), inventory::CAPACITY), lx, y + h - 29.0, 1.0, hex(DIM));
            if let Some(s) = inv.bag.get(m.cursor) {
                if let Some(d) = inventory::equip_def(&s.id) {
                    draw_item(&d.nombre, &d.desc, d.bonos.attrs(), detail_x, ly, w * 0.44);
                    draw_compare(inv, &s.id, detail_x, ly + 62.0);
                } else if let Some(d) = inventory::consum_def(&s.id) {
                    font::draw_s(&d.nombre, detail_x, ly, 1.0, hex(GOLD));
                    for (k, l) in font::wrap(&d.desc, 32).iter().enumerate() {
                        font::draw(l, detail_x, ly + 12.0 + k as f32 * 9.0, 1.0, hex(TEXT));
                    }
                    font::draw("Enter: usar", detail_x, ly + 40.0, 1.0, hex(DIM));
                } else if let Some(d) = inventory::material_def(&s.id) {
                    font::draw_s(&d.nombre, detail_x, ly, 1.0, hex(GOLD));
                    for (k, l) in font::wrap(&d.desc, 32).iter().enumerate() {
                        font::draw(l, detail_x, ly + 12.0 + k as f32 * 9.0, 1.0, hex(TEXT));
                    }
                    font::draw("Material: el artesano lo usa para mejorar.", detail_x, ly + 40.0, 1.0, hex(DIM));
                }
            }
        }
        Tab::Estado => {
            let a = hero.attrs();
            font::draw_s(&format!("Quetzalcóatl · nivel {}", hero.level.level), lx, row(0), 1.0, hex(GOLD));
            let next = stats::xp_to_next(hero.level.level);
            let xp = if next == 0 { "nivel máximo".to_string() } else { format!("experiencia {}/{}", hero.level.xp, next) };
            font::draw(&xp, lx, row(1), 1.0, hex(DIM));
            font::draw(&format!("Vida {}/{}   Tonalli {:.0}/{:.0}", hero.hp, hero.max_hp, hero.tonalli, hero.tonalli_max()), lx, row(2), 1.0, hex(TEXT));
            // desglose: nivel + equipo + dones
            let (lvl, eq, bo) = (stats::attrs_at(hero.level.level), inv.bonus(), hero.boons);
            font::draw("atributo", lx, row(4), 1.0, hex(DIM));
            for (col, head) in [(64.0, "total"), (100.0, "nivel"), (132.0, "equipo"), (168.0, "dones")] {
                font::draw(head, lx + col, row(4), 1.0, hex(DIM));
            }
            for (k, ((name, total), ((_, l), ((_, e), (_, b))))) in attr_rows(a).iter().zip(attr_rows(lvl).iter().zip(attr_rows(eq).iter().zip(attr_rows(bo).iter()))).enumerate() {
                let yy = row(5 + k);
                font::draw(name, lx, yy, 1.0, hex(TEXT));
                for (col, v) in [(64.0, *total), (100.0, *l), (132.0, *e), (168.0, *b)] {
                    let txt = if col > 64.0 && v > 0 { format!("+{v}") } else { v.to_string() };
                    font::draw(&txt, lx + col, yy, 1.0, hex(if col == 64.0 { GOLD } else { DIM }));
                }
            }
            font::draw(&format!("Esquivas perfectas: {}", hero.perfects), lx, row(10), 1.0, hex(DIM));
            // registro de partida (ticket 058): cuánto dura cada acto (el grupo está en su pestaña)
            let hm = |s: f64| format!("{}:{:02}", (s / 3600.0) as u32, ((s / 60.0) as u32) % 60);
            font::draw(&format!("Tiempo por acto: {} · {} · {}", hm(log.acto[1]), hm(log.acto[2]), hm(log.acto[3])), lx, row(11), 1.0, hex(DIM));
            let _ = party;
            // columna derecha, abajo: el final alcanzado (053) y el récord del día (057)
            let rx = x + w * 0.6;
            if let Some(e) = ending {
                font::draw("Final:", rx, row(7), 1.0, hex(DIM));
                font::draw(e, rx, row(8), 1.0, hex(GOLD));
            }
            if let Some((day, rec)) = daily {
                font::draw(&format!("Tonalli de hoy: {day}"), rx, row(10), 1.0, hex(DIM));
                font::draw(rec, rx, row(11), 1.0, hex(DIM));
            }
            // dones y Códices de la mazmorra (ticket 042)
            let dx = x + w * 0.6;
            font::draw_s("Dones de la mazmorra", dx, row(0), 1.0, hex(GOLD));
            if hero.gifts.build.owned.is_empty() && hero.gifts.codices.owned.is_empty() {
                font::draw("Ninguno: los dioses", dx, row(1), 1.0, hex(DIM));
                font::draw("esperan en el Mictlán.", dx, row(2), 1.0, hex(DIM));
            }
            let mut k = 1;
            for o in hero.gifts.build.owned.iter().take(5) {
                font::draw(crate::boons::def(o.id).name, dx, row(k), 1.0, hex(o.rarity.color()));
                k += 1;
            }
            for c in hero.gifts.codices.owned.iter().take(6 - k.min(6)) {
                font::draw(c.name(), dx, row(k), 1.0, hex(TEXT));
                k += 1;
            }
        }
        Tab::Grupo => {
            // compañeros: activos (a lo más 2) o esperando en la aldea, con sus habilidades
            if party.members.is_empty() {
                font::draw("Aún viajas solo.", lx, row(0), 1.0, hex(DIM));
            }
            for (i, mbr) in party.members.iter().enumerate() {
                sel(i, i == m.cursor, w * 0.47);
                let on = party.active.contains(&i);
                font::draw(mbr.kind.name(), lx, row(i), 1.0, hex(if on { GOLD } else { TEXT }));
                font::draw(&format!("nv {}", mbr.level.level), lx + 92.0, row(i), 1.0, hex(DIM));
                font::draw(if on { "en el grupo" } else { "en la aldea" }, lx + 122.0, row(i), 1.0, hex(if on { UP } else { DIM }));
            }
            if let Some(mbr) = party.members.get(m.cursor) {
                let d = mbr.kind.def();
                font::draw_s(mbr.kind.name(), detail_x, ly, 1.0, hex(GOLD));
                let next = stats::xp_to_next(mbr.level.level);
                font::draw(&format!("Nivel {}  ({}/{} xp)", mbr.level.level, mbr.level.xp, next), detail_x, ly + 12.0, 1.0, hex(DIM));
                font::draw(&format!("Vida {}/{}   Daño {}", mbr.hp, mbr.max_hp, mbr.damage()), detail_x, ly + 24.0, 1.0, hex(TEXT));
                font::draw(if d.distancia { "Ataca de lejos" } else { "Ataca de cerca" }, detail_x, ly + 36.0, 1.0, hex(TEXT));
                font::draw("Habilidades:", detail_x, ly + 52.0, 1.0, hex(DIM));
                for (k, s) in d.habilidades.iter().enumerate() {
                    font::draw(&format!("· {}", s.id.name()), detail_x, ly + 64.0 + k as f32 * 10.0, 1.0, hex(TEXT));
                }
                font::draw("Enter: llevar o dejar en la aldea", detail_x, ly + 96.0, 1.0, hex(DIM));
                font::draw(&format!("Los que esperan ganan {:.0}% de la experiencia.", super::party::datos().xp_inactivos * 100.0), detail_x, ly + 106.0, 1.0, hex(DIM));
            }
        }
        Tab::Diario => {
            // misiones abiertas arriba, cumplidas abajo; a la derecha, el detalle de la marcada
            if journal.is_empty() {
                font::draw("Aún no tienes misiones.", lx, row(0), 1.0, hex(DIM));
                font::draw("Habla con la gente de Tamoanchan.", lx, row(1), 1.0, hex(DIM));
            }
            for (i, e) in journal.iter().enumerate().take(12) {
                sel(i, i == m.cursor, w * 0.47);
                let (mark, col) = if e.objetivo.is_some() { ("·", TEXT) } else { ("+", DIM) };
                font::draw(&format!("{mark} {}", e.nombre), lx, row(i), 1.0, hex(col));
            }
            if let Some(e) = journal.get(m.cursor) {
                font::draw_s(&e.nombre, detail_x, ly, 1.0, hex(GOLD));
                font::draw(&e.origen, detail_x, ly + 12.0, 1.0, hex(DIM));
                font::draw(if e.secundaria { "Misión secundaria" } else { "Historia" }, detail_x, ly + 22.0, 1.0, hex(DIM));
                match &e.objetivo {
                    Some(o) => {
                        font::draw("Objetivo:", detail_x, ly + 38.0, 1.0, hex(GOLD));
                        for (k, l) in font::wrap(o, 32).iter().enumerate() {
                            font::draw(l, detail_x, ly + 50.0 + k as f32 * 9.0, 1.0, hex(TEXT));
                        }
                    }
                    None => {
                        font::draw("Cumplida", detail_x, ly + 38.0, 1.0, hex(UP));
                        if let Some(r) = &e.rama {
                            font::draw(&format!("Elegiste: {r}"), detail_x, ly + 50.0, 1.0, hex(TEXT));
                        }
                    }
                }
            }
        }
        Tab::Codice => {
            // lo descubierto a la izquierda (con su etiqueta: A, T o M); a la derecha, la entrada marcada
            let codice = info.codice;
            if codice.is_empty() {
                font::draw("El códice está en blanco.", lx, row(0), 1.0, hex(DIM));
            }
            let desde = m.cursor.saturating_sub(10);
            for (i, e) in codice.iter().enumerate().skip(desde).take(11) {
                let r = i - desde;
                sel(r, i == m.cursor, w * 0.47);
                let marca = &e.etiqueta.nombre()[..1];
                font::draw(&format!("{marca} {}", e.nombre), lx, row(r), 1.0, hex(TEXT));
            }
            font::draw(&format!("{} entradas · A arqueológico, T tradicional, M mítico", codice.len()), lx, y + h - 29.0, 1.0, hex(DIM));
            if let Some(e) = codice.get(m.cursor) {
                font::draw_s(&e.nombre, detail_x, ly, 1.0, hex(GOLD));
                font::draw(&format!("{} · {}", e.tipo.nombre(), e.etiqueta.nombre()), detail_x, ly + 12.0, 1.0, hex(UP));
                // texto, libertad y fuente, hasta donde quepan (lo que no cabe termina en "...")
                let tope = y + h - 40.0;
                let mut lineas: Vec<(String, u32)> = font::wrap(&e.texto, 40).into_iter().map(|l| (l, TEXT)).collect();
                if let Some(lib) = &e.libertad {
                    lineas.push((String::new(), TEXT));
                    lineas.extend(font::wrap(&format!("Libertad del juego: {lib}"), 40).into_iter().map(|l| (l, GOLD)));
                }
                lineas.push((String::new(), TEXT));
                lineas.extend(font::wrap(&format!("Fuente: {}", e.fuente), 40).into_iter().map(|l| (l, DIM)));
                let mut yy = ly + 26.0;
                for (k, (l, col)) in lineas.iter().enumerate() {
                    if yy + 9.0 > tope && k + 1 < lineas.len() {
                        font::draw("...", detail_x, yy, 1.0, hex(DIM));
                        break;
                    }
                    font::draw(l, detail_x, yy, 1.0, hex(*col));
                    yy += if l.is_empty() { 3.0 } else { 9.0 };
                }
            }
        }
        Tab::Opciones => {
            for (i, o) in OPTIONS.iter().enumerate() {
                sel(i, i == m.cursor, w * 0.47);
                font::draw(o, lx, row(i), 1.0, hex(TEXT));
            }
        }
    }
    let hint = if m.picking.is_some() { "Arriba/abajo: elegir   Enter: poner   Esc: volver" } else { "Izq/der: pestaña   Arriba/abajo: elegir   Enter: aceptar   Esc: cerrar" };
    if ((time * 2.0) as i32) % 4 != 3 {
        font::draw_centered(hint, crate::art::VW / 2.0, y + h - 17.0, 1.0, hex(DIM));
    }
}

fn draw_item(name: &str, desc: &str, bonus: Attrs, x: f32, y: f32, w: f32) {
    font::draw_s(name, x, y, 1.0, hex(GOLD));
    let lines = font::wrap(desc, (w / 4.0) as usize);
    for (k, l) in lines.iter().enumerate() {
        font::draw(l, x, y + 12.0 + k as f32 * 9.0, 1.0, hex(TEXT));
    }
    let by = y + 14.0 + lines.len() as f32 * 9.0;
    let mut k = 0;
    for (n, v) in attr_rows(bonus) {
        if v != 0 {
            font::draw(&format!("{n} +{v}"), x, by + k as f32 * 9.0, 1.0, hex(UP));
            k += 1;
        }
    }
}

/// Comparación con lo que hay puesto: verde lo que mejora, rojo lo que empeora.
fn draw_compare(inv: &Inventory, id: &str, x: f32, y: f32) {
    let Some(diff) = inv.compare(id) else { return };
    font::draw("Contra lo puesto:", x, y, 1.0, hex(DIM));
    let mut k = 1;
    for (n, v) in attr_rows(diff) {
        if v != 0 {
            let (t, c) = if v > 0 { (format!("{n} +{v}"), UP) } else { (format!("{n} {v}"), DOWN) };
            font::draw(&t, x, y + k as f32 * 9.0, 1.0, hex(c));
            k += 1;
        }
    }
    if k == 1 {
        font::draw("igual", x, y + 9.0, 1.0, hex(DIM));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_wrap_and_the_cursor_stays_in_its_list() {
        let inv = Inventory::default();
        let mut m = Menu::default();
        m.open_at(Tab::Equipo);
        m.navigate(MenuInput::Left, &inv);
        assert_eq!(m.tab(), Tab::Opciones, "las pestañas dan la vuelta");
        m.navigate(MenuInput::Right, &inv);
        assert_eq!(m.tab(), Tab::Equipo);
        for _ in 0..7 {
            m.navigate(MenuInput::Down, &inv);
        }
        assert_eq!(m.cursor, 7 % RANURAS.len(), "el cursor da la vuelta en las 5 ranuras");
        m.navigate(MenuInput::Up, &inv);
        m.navigate(MenuInput::Up, &inv);
        m.navigate(MenuInput::Up, &inv);
        assert_eq!(m.cursor, (7 + 5 * 2 - 3) % 5);
        m.navigate(MenuInput::Right, &inv);
        assert_eq!(m.cursor, 0, "cambiar de pestaña vuelve al inicio");
        assert_eq!(m.navigate(MenuInput::Back, &inv), Some(MenuAction::Close));
        assert!(!m.open);
    }

    #[test]
    fn choosing_a_piece_for_a_slot_equips_it_and_the_bag_uses_consumables() {
        let mut inv = Inventory::default();
        inv.add("xiuhcoatl", 1);
        let mut m = Menu::default();
        m.open_at(Tab::Equipo);
        // ranura Arma (0) → elegir → la primera candidata es la xiuhcóatl
        assert_eq!(m.navigate(MenuInput::Accept, &inv), None);
        assert_eq!(m.picking, Some(0));
        assert_eq!(m.navigate(MenuInput::Accept, &inv), Some(MenuAction::Equip("xiuhcoatl".into())));
        assert_eq!(m.picking, None);
        // volver desde la lista no equipa nada
        m.navigate(MenuInput::Accept, &inv);
        assert_eq!(m.navigate(MenuInput::Back, &inv), None);
        assert!(m.open, "Esc dentro de la lista solo cierra la lista");
        // bolsa: el tamal se usa
        m.navigate(MenuInput::Right, &inv);
        assert_eq!(m.tab(), Tab::Bolsa);
        let first = inv.bag[0].id.clone();
        assert_eq!(m.navigate(MenuInput::Accept, &inv), Some(MenuAction::Use(first)));
        // opciones: salir
        m.open_at(Tab::Opciones);
        m.navigate(MenuInput::Down, &inv);
        m.navigate(MenuInput::Down, &inv);
        assert_eq!(m.navigate(MenuInput::Accept, &inv), Some(MenuAction::Quit));
    }

    #[test]
    fn menu_text_reads_well_on_its_panel() {
        let bg = crate::codice::over(Color::new(PANEL.r, PANEL.g, PANEL.b, 1.0), PANEL.a, hex(0xffffff));
        let sel_bg = Color::new(SEL.r, SEL.g, SEL.b, 1.0);
        for c in [TEXT, DIM, GOLD, UP, DOWN] {
            let k = crate::codice::contrast(hex(c), bg);
            assert!(k >= 4.5, "{c:06x} sobre el panel: {k:.2}");
            let k2 = crate::codice::contrast(hex(c), sel_bg);
            assert!(k2 >= 4.5, "{c:06x} sobre la selección: {k2:.2}");
        }
    }
}
