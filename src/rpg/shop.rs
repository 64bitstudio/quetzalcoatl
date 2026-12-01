//! Pantalla del tianguis y del artesano (ticket 055). La navegación es pura (`Shop::navigate`) y lo que el jugador
//! decide sale como `ShopAction`; el mundo lo aplica con `economy`.
//!
//! - **Tianguis:** pestañas Comprar y Vender.
//! - **Artesano:** una lista con el equipo que se tiene (puesto y en la bolsa), su nivel y lo que cuesta mejorarlo.

use macroquad::prelude::*;

use super::economy;
use super::inventory::{self, Inventory};
use super::menu::{MenuInput, DIM, GOLD, PANEL, SEL, TEXT, UP};
use crate::art::hex;
use crate::font;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShopKind {
    Tianguis,
    Artesano,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ShopAction {
    Buy(String),
    Sell(String),
    Upgrade(String),
    Close,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shop {
    pub kind: ShopKind,
    /// Tianguis: 0 Comprar, 1 Vender.
    pub tab: usize,
    pub cursor: usize,
    /// Último aviso (texto, segundos que le quedan).
    pub msg: Option<(String, f32)>,
}

/// Una fila de la lista: id, nombre, precio o costo, detalle.
pub struct Row {
    pub id: String,
    pub name: String,
    pub price: String,
    pub detail: String,
}

impl Shop {
    pub fn new(kind: ShopKind) -> Shop {
        Shop { kind, tab: 0, cursor: 0, msg: None }
    }

    pub fn rows(&self, inv: &Inventory, acto: i32) -> Vec<Row> {
        let desc = |id: &str| {
            inventory::equip_def(id)
                .map(|d| d.desc.clone())
                .or_else(|| inventory::consum_def(id).map(|d| d.desc.clone()))
                .or_else(|| inventory::material_def(id).map(|d| d.desc.clone()))
                .unwrap_or_default()
        };
        match (self.kind, self.tab) {
            (ShopKind::Tianguis, 0) => economy::stock(acto).into_iter().map(|(id, p)| Row { id: id.into(), name: inventory::name_of(id).unwrap_or(id).into(), price: format!("{p}"), detail: desc(id) }).collect(),
            (ShopKind::Tianguis, _) => {
                let mut seen = Vec::new();
                inv.bag
                    .iter()
                    .filter(|s| economy::sell_price(&s.id) > 0)
                    .filter(|s| {
                        let new = !seen.contains(&s.id);
                        seen.push(s.id.clone());
                        new
                    })
                    .map(|s| Row { id: s.id.clone(), name: format!("{} ×{}", inventory::name_of(&s.id).unwrap_or(&s.id), inv.count(&s.id)), price: format!("{}", economy::sell_price(&s.id)), detail: desc(&s.id) })
                    .collect()
            }
            (ShopKind::Artesano, _) => {
                let mut ids: Vec<String> = inv.worn.iter().flatten().cloned().collect();
                for s in &inv.bag {
                    if inventory::equip_def(&s.id).is_some() && !ids.contains(&s.id) {
                        ids.push(s.id.clone());
                    }
                }
                ids.into_iter()
                    .map(|id| {
                        let lv = inv.level_of(&id);
                        let (price, detail) = match economy::upgrade_cost(inv, &id) {
                            Some((c, m, n)) => (format!("{c}"), format!("Nivel {lv} a {}: {c} de cacao y {n} de {}.", lv + 1, inventory::name_of(m).unwrap_or(m))),
                            None => ("—".into(), format!("Nivel {lv}: en su mejor forma.")),
                        };
                        Row { name: format!("{} +{lv}", inventory::name_of(&id).unwrap_or(&id)), id, price, detail }
                    })
                    .collect()
            }
        }
    }

    /// Un paso de navegación. `n`: filas de la lista actual.
    pub fn navigate(&mut self, i: MenuInput, rows: &[Row]) -> Option<ShopAction> {
        let n = rows.len();
        match i {
            MenuInput::Up if n > 0 => self.cursor = (self.cursor + n - 1) % n,
            MenuInput::Down if n > 0 => self.cursor = (self.cursor + 1) % n,
            MenuInput::Left | MenuInput::Right if self.kind == ShopKind::Tianguis => {
                self.tab = 1 - self.tab;
                self.cursor = 0;
            }
            MenuInput::Back => return Some(ShopAction::Close),
            MenuInput::Accept => {
                let id = rows.get(self.cursor)?.id.clone();
                return Some(match (self.kind, self.tab) {
                    (ShopKind::Tianguis, 0) => ShopAction::Buy(id),
                    (ShopKind::Tianguis, _) => ShopAction::Sell(id),
                    (ShopKind::Artesano, _) => ShopAction::Upgrade(id),
                });
            }
            _ => {}
        }
        None
    }

    pub fn clamp(&mut self, n: usize) {
        if self.cursor >= n {
            self.cursor = n.saturating_sub(1);
        }
    }

    pub fn tick(&mut self, dt: f32) {
        if let Some((_, t)) = self.msg.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                self.msg = None;
            }
        }
    }
}

/// Dibuja la tienda (cámara de pantalla activa).
pub fn draw(s: &Shop, inv: &Inventory, cacao: u32, acto: i32) {
    let (vw, vh) = (crate::art::VW, crate::art::VH);
    let (x, y, w, h) = (14.0, 12.0, vw - 28.0, vh - 24.0);
    draw_rectangle(0.0, 0.0, vw, vh, Color::new(0.0, 0.0, 0.0, 0.45));
    draw_rectangle(x, y, w, h, PANEL);
    crate::codice::ornate_frame(x, y, w, h, hex(GOLD));
    let title = match s.kind {
        ShopKind::Tianguis => "Tianguis",
        ShopKind::Artesano => "Artesano de obsidiana",
    };
    font::draw_s(title, x + 12.0, y + 9.0, 1.0, hex(GOLD));
    if s.kind == ShopKind::Tianguis {
        for (i, t) in ["Comprar", "Vender"].iter().enumerate() {
            let tx = x + 90.0 + i as f32 * 56.0;
            if i == s.tab {
                draw_rectangle(tx - 4.0, y + 6.0, font::text_width(t, 1.0) + 8.0, 13.0, SEL);
            }
            font::draw(t, tx, y + 9.0, 1.0, hex(if i == s.tab { GOLD } else { DIM }));
        }
    }
    font::draw(&format!("Cacao: {cacao}"), x + w - 80.0, y + 9.0, 1.0, hex(GOLD));
    let rows = s.rows(inv, acto);
    let (lx, ly) = (x + 12.0, y + 30.0);
    if rows.is_empty() {
        font::draw(if s.kind == ShopKind::Tianguis && s.tab == 1 { "No tienes nada que vender." } else { "Nada por ahora." }, lx, ly, 1.0, hex(DIM));
    }
    let first = s.cursor.saturating_sub(10);
    for (k, r) in rows.iter().enumerate().skip(first).take(11) {
        let yy = ly + (k - first) as f32 * 12.0;
        if k == s.cursor {
            draw_rectangle(lx - 4.0, yy - 2.0, w * 0.55, 12.0, SEL);
        }
        font::draw(&r.name, lx, yy, 1.0, hex(TEXT));
        font::draw(&r.price, lx + w * 0.55 - 30.0, yy, 1.0, hex(GOLD));
    }
    if let Some(r) = rows.get(s.cursor) {
        let dx = x + w * 0.6;
        font::draw_s(&r.name, dx, ly, 1.0, hex(GOLD));
        for (k, l) in font::wrap(&r.detail, 26).iter().enumerate() {
            font::draw(l, dx, ly + 14.0 + k as f32 * 9.0, 1.0, hex(TEXT));
        }
        let have = inv.count(&r.id);
        if have > 0 {
            font::draw(&format!("Tienes: {have}"), dx, ly + 60.0, 1.0, hex(DIM));
        }
        if let Some(d) = inventory::equip_def(&r.id) {
            if s.kind == ShopKind::Artesano {
                let m = economy::material_for(d.ranura);
                font::draw(&format!("{}: {}", inventory::name_of(m).unwrap_or(m), inv.count(m)), dx, ly + 72.0, 1.0, hex(DIM));
            }
        }
    }
    if let Some((m, _)) = &s.msg {
        font::draw_centered(m, vw / 2.0, y + h - 26.0, 1.0, hex(UP));
    }
    let help = match s.kind {
        ShopKind::Tianguis => "Izq/der: comprar o vender   Enter: aceptar   Esc: salir",
        ShopKind::Artesano => "Enter: mejorar   Esc: salir",
    };
    font::draw_centered(help, vw / 2.0, y + h - 14.0, 1.0, hex(DIM));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shop_navigates_tabs_and_turns_accept_into_an_action() {
        let mut inv = Inventory::default();
        inv.add("collar-jade", 1);
        let mut s = Shop::new(ShopKind::Tianguis);
        let rows = s.rows(&inv, 1);
        assert!(rows.iter().any(|r| r.id == "atole"));
        assert_eq!(s.navigate(MenuInput::Accept, &rows), Some(ShopAction::Buy(rows[0].id.clone())));
        s.navigate(MenuInput::Right, &rows);
        assert_eq!(s.tab, 1);
        let rows = s.rows(&inv, 1);
        assert!(rows.iter().any(|r| r.id == "collar-jade") && rows.iter().any(|r| r.id == "tamal"));
        assert!(!rows.iter().any(|r| r.id == "macuahuitl"), "lo puesto no se ofrece");
        let k = rows.iter().position(|r| r.id == "collar-jade").unwrap();
        s.cursor = k;
        assert_eq!(s.navigate(MenuInput::Accept, &rows), Some(ShopAction::Sell("collar-jade".into())));
        assert_eq!(s.navigate(MenuInput::Back, &rows), Some(ShopAction::Close));
        // el artesano lista el equipo puesto con su nivel
        let a = Shop::new(ShopKind::Artesano);
        let rows = a.rows(&inv, 1);
        assert_eq!(rows[0].id, "macuahuitl");
        assert!(rows[0].name.ends_with("+0") && rows[0].detail.contains("Obsidiana"));
    }
}
