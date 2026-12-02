//! Tianguis y artesano: compra, venta y mejora de equipo con cacao y materiales (ticket 055, H7 / HU-9 de
//! `docs/definiciones/rpg-cenital.md`).
//!
//! Reglas (puras, con pruebas):
//!
//! - **Comprar:** solo lo que el tianguis vende en el acto actual (`objetos.ron`, lista `tianguis`), a su precio, si
//!   alcanza el cacao y cabe en la bolsa.
//! - **Vender:** cualquier objeto de la bolsa con precio, a la **mitad** (redondeo hacia abajo). Lo que se lleva puesto
//!   no se vende, y el equipo inicial (precio 0) tampoco.
//! - **Mejorar:** una pieza de equipo que se tenga, hasta el **nivel 3**. Pasar del nivel n al n+1 cuesta
//!   `25 × (n+1)` de cacao y `n+1` piezas del material de su ranura:
//!   - obsidiana para el arma y el pectoral;
//!   - pluma de quetzal para la cabeza y la capa;
//!   - jade para las sandalias.
//!
//!   Lo que suma cada nivel está en `inventory::upgrade_bonus`.

use super::inventory::{self, Inventory, Ranura};

pub const MAX_LEVEL: u8 = 3;

/// Por qué no se pudo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum No {
    Ajeno,
    SinCacao,
    BolsaLlena,
    Falta,
    Puesto,
    Tope,
    FaltaMaterial(&'static str, u32),
}

impl No {
    pub fn text(&self) -> String {
        match self {
            No::Ajeno => "Eso no se vende aquí.".into(),
            No::SinCacao => "No te alcanza el cacao.".into(),
            No::BolsaLlena => "La bolsa está llena.".into(),
            No::Falta => "No lo tienes.".into(),
            No::Puesto => "Quítatelo antes de venderlo.".into(),
            No::Tope => "Ya está en su mejor forma.".into(),
            No::FaltaMaterial(m, n) => format!("Faltan materiales: {n} de {}.", inventory::name_of(m).unwrap_or(m)),
        }
    }
}

/// Lo que vende el tianguis en el acto `acto`: (id, precio).
pub fn stock(acto: i32) -> Vec<(&'static str, u32)> {
    inventory::catalogo().tianguis.iter().filter(|v| v.desde <= acto.max(1)).map(|v| (v.id.as_str(), inventory::price_of(&v.id))).filter(|(_, p)| *p > 0).collect()
}

pub fn sell_price(id: &str) -> u32 {
    inventory::price_of(id) / 2
}

pub fn buy(inv: &mut Inventory, cacao: &mut u32, id: &str, acto: i32) -> Result<(), No> {
    let (_, price) = stock(acto).into_iter().find(|(s, _)| *s == id).ok_or(No::Ajeno)?;
    if *cacao < price {
        return Err(No::SinCacao);
    }
    if !inv.add(id, 1) {
        return Err(No::BolsaLlena);
    }
    *cacao -= price;
    Ok(())
}

pub fn sell(inv: &mut Inventory, cacao: &mut u32, id: &str) -> Result<(), No> {
    let price = sell_price(id);
    if price == 0 {
        return Err(No::Ajeno);
    }
    if inv.count(id) == 0 {
        return Err(if inv.owns(id) { No::Puesto } else { No::Falta });
    }
    inv.remove(id, 1);
    *cacao += price;
    Ok(())
}

/// Material que pide una ranura.
pub fn material_for(r: Ranura) -> &'static str {
    match r {
        Ranura::Arma | Ranura::Pectoral => "obsidiana",
        Ranura::Cabeza | Ranura::Capa => "pluma",
        Ranura::Sandalias | Ranura::Chimalli => "jade",
    }
}

/// Costo de subir la pieza un nivel: (cacao, material, cantidad), o `None` si ya está al tope.
pub fn upgrade_cost(inv: &Inventory, id: &str) -> Option<(u32, &'static str, u32)> {
    let d = inventory::equip_def(id)?;
    let n = inv.level_of(id);
    (n < MAX_LEVEL).then(|| (25 * (n as u32 + 1), material_for(d.ranura), n as u32 + 1))
}

pub fn upgrade(inv: &mut Inventory, cacao: &mut u32, id: &str) -> Result<(), No> {
    if inventory::equip_def(id).is_none() || !inv.owns(id) {
        return Err(No::Falta);
    }
    let (price, mat, n) = upgrade_cost(inv, id).ok_or(No::Tope)?;
    if *cacao < price {
        return Err(No::SinCacao);
    }
    let have = inv.count(mat);
    if have < n {
        return Err(No::FaltaMaterial(mat, n - have));
    }
    inv.remove(mat, n);
    *cacao -= price;
    *inv.mejoras.entry(id.to_string()).or_default() += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buying_costs_the_catalogue_price_and_respects_cacao_bag_and_act() {
        let mut inv = Inventory::default();
        let mut cacao = 40;
        assert_eq!(buy(&mut inv, &mut cacao, "atole", 1), Ok(()));
        assert_eq!(cacao, 40 - inventory::price_of("atole"));
        assert_eq!(inv.count("atole"), 1);
        // sin cacao no hay trato y nada cambia
        let before = (inv.clone(), cacao);
        assert_eq!(buy(&mut inv, &mut cacao, "capa-viento", 1), Err(No::SinCacao));
        assert_eq!((inv.clone(), cacao), before);
        // lo que no vende (o aún no vende en este acto) no se compra
        cacao = 10_000;
        assert_eq!(buy(&mut inv, &mut cacao, "xiuhcoatl", 3), Err(No::Ajeno), "solo sale del Mictlán");
        assert_eq!(buy(&mut inv, &mut cacao, "lanza-jade", 1), Err(No::Ajeno), "hasta el acto 3");
        assert_eq!(buy(&mut inv, &mut cacao, "lanza-jade", 3), Ok(()));
        // con la bolsa llena tampoco (y no cobra)
        while inv.bag.len() < inventory::CAPACITY {
            inv.add("cactli", 1);
        }
        let c = cacao;
        assert_eq!(buy(&mut inv, &mut cacao, "capa-viento", 1), Err(No::BolsaLlena));
        assert_eq!(cacao, c);
        // pero un consumible que se apila en una pila con lugar, sí
        assert_eq!(buy(&mut inv, &mut cacao, "atole", 1), Ok(()));
    }

    #[test]
    fn selling_pays_half_and_never_sells_what_is_worn_or_starting_gear() {
        let mut inv = Inventory::default();
        let mut cacao = 0;
        inv.add("collar-jade", 1);
        assert_eq!(sell(&mut inv, &mut cacao, "collar-jade"), Ok(()));
        assert_eq!(cacao, inventory::price_of("collar-jade") / 2);
        assert_eq!(inv.count("collar-jade"), 0);
        assert_eq!(sell(&mut inv, &mut cacao, "collar-jade"), Err(No::Falta));
        // el equipo inicial vale 0 y lo puesto no se vende
        assert_eq!(sell(&mut inv, &mut cacao, "macuahuitl"), Err(No::Ajeno));
        inv.add("cactli", 1);
        inv.equip("cactli");
        assert_eq!(sell(&mut inv, &mut cacao, "cactli"), Err(No::Puesto));
        // un tamal se vende a 5
        let c = cacao;
        assert_eq!(sell(&mut inv, &mut cacao, "tamal"), Ok(()));
        assert_eq!(cacao, c + 5);
    }

    #[test]
    fn upgrading_costs_more_each_level_stops_at_three_and_adds_to_the_attributes() {
        let mut inv = Inventory::default();
        let mut cacao = 1000;
        let base = inv.bonus();
        assert_eq!(upgrade(&mut inv, &mut cacao, "macuahuitl"), Err(No::FaltaMaterial("obsidiana", 1)));
        inv.add("obsidiana", 6);
        for (n, cost) in [(1u8, 25u32), (2, 50), (3, 75)] {
            let c = cacao;
            assert_eq!(upgrade(&mut inv, &mut cacao, "macuahuitl"), Ok(()));
            assert_eq!(c - cacao, cost);
            assert_eq!(inv.level_of("macuahuitl"), n);
        }
        assert_eq!(inv.count("obsidiana"), 0, "1 + 2 + 3 obsidianas");
        assert_eq!(inv.bonus().fuerza, base.fuerza + 3, "+1 de fuerza por nivel");
        assert_eq!(upgrade(&mut inv, &mut cacao, "macuahuitl"), Err(No::Tope));
        // sin cacao, o sin la pieza, no
        inv.add("pluma", 1);
        let mut poor = 10;
        assert_eq!(upgrade(&mut inv, &mut poor, "penacho-quetzal"), Err(No::SinCacao));
        assert_eq!(upgrade(&mut inv, &mut cacao, "capa-viento"), Err(No::Falta));
        // la cabeza da vida y pide plumas
        assert_eq!(upgrade(&mut inv, &mut cacao, "penacho-quetzal"), Ok(()));
        assert_eq!(inv.bonus().vida, base.vida + 2);
    }

    #[test]
    fn everything_the_tianguis_sells_exists_and_has_a_price() {
        for v in &inventory::catalogo().tianguis {
            assert!(inventory::name_of(&v.id).is_some(), "{} no existe", v.id);
            assert!(inventory::price_of(&v.id) > 0, "{} sin precio", v.id);
            assert!((1..=3).contains(&v.desde));
        }
        assert!(stock(1).len() < stock(3).len(), "el tianguis crece con la historia");
    }
}
