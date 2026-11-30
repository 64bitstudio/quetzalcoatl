//! Tamoanchan, la aldea que crece con los huesos rescatados (ticket 007, HU-5/HU-6 de
//! `docs/definiciones/roguelite-mictlan.md`). Lógica pura: catálogo de habitantes, desbloqueos
//! horizontales y la regla de huesos al morir (decisión P2: se conserva el 50%).

use crate::items::Set;

/// Qué abre un habitante. Casi todo amplía opciones; el único poder permanente está topado
/// (regla de horizontalidad de la definición).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unlock {
    /// Arma sagrada disponible en Tamoanchan.
    Arma(Set),
    /// Atavíos (cabeza y capa) de un set.
    Atavio(Set),
    /// Los Códices aparecen el doble en las puertas.
    MasCodices,
    /// Las salas de combate siempre ofrecen 3 puertas.
    TresPuertas,
    /// Las bendiciones duales aparecen más.
    MasDuales,
    /// +1 vida máxima permanente.
    VidaExtra,
    /// Xólotl puede revivirte una vez más por nivel (ticket 008).
    XolotlRevive,
}

pub struct Habitante {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub cost: u32,
    pub unlocks: &'static [Unlock],
}

pub const HABITANTES: [Habitante; 9] = [
    Habitante { id: "amanteca", name: "Amanteca", role: "artista de la pluma", cost: 20, unlocks: &[Unlock::Atavio(Set::Viento)] },
    Habitante { id: "ehecatzin", name: "Ehecatzin", role: "flautista del viento", cost: 40, unlocks: &[Unlock::Arma(Set::Viento)] },
    Habitante { id: "tlacuilo", name: "Tlacuilo", role: "pintor de códices", cost: 50, unlocks: &[Unlock::MasCodices] },
    Habitante { id: "tlatlauhqui", name: "Tlatlauhqui", role: "guardián del fuego", cost: 60, unlocks: &[Unlock::Arma(Set::Fuego), Unlock::Atavio(Set::Fuego)] },
    Habitante { id: "pochteca", name: "Pochteca", role: "comerciante", cost: 70, unlocks: &[Unlock::TresPuertas] },
    Habitante { id: "chalchiuhtli", name: "Chalchiuhtli", role: "tallador de jade", cost: 90, unlocks: &[Unlock::Arma(Set::Jade), Unlock::Atavio(Set::Jade)] },
    Habitante { id: "tlamatini", name: "Tlamatini", role: "sabio", cost: 100, unlocks: &[Unlock::MasDuales] },
    Habitante { id: "ticitl", name: "Ticitl", role: "curandera", cost: 120, unlocks: &[Unlock::VidaExtra] },
    Habitante { id: "xoloitzcuintli", name: "Tlacuicuilli", role: "criador de xolos", cost: 150, unlocks: &[Unlock::XolotlRevive] },
];

/// Tope de poder permanente de toda la aldea (regla de horizontalidad).
pub const MAX_VIDA_EXTRA: usize = 1;
pub const MAX_XOLOTL_REVIVE: usize = 1;

pub fn habitante(id: &str) -> Option<&'static Habitante> {
    HABITANTES.iter().find(|h| h.id == id)
}

pub fn describe(u: Unlock) -> String {
    let set = |s: Set| match s {
        Set::Quetzal => "Quetzal",
        Set::Viento => "Ehécatl",
        Set::Fuego => "Xiuhcóatl",
        Set::Jade => "Jade",
    };
    match u {
        Unlock::Arma(s) => format!("Arma sagrada: {}", crate::items::item_name(crate::items::Slot::Arma, s)),
        Unlock::Atavio(s) => format!("Atavíos de {}", set(s)),
        Unlock::MasCodices => "Los Códices aparecen el doble".into(),
        Unlock::TresPuertas => "Siempre 3 puertas por sala".into(),
        Unlock::MasDuales => "Bendiciones duales más frecuentes".into(),
        Unlock::VidaExtra => "+1 vida máxima".into(),
        Unlock::XolotlRevive => "Xólotl te revive una vez más".into(),
    }
}

/// Estado de la aldea a partir de los habitantes creados (ids guardados).
pub struct Village<'a> {
    pub habitantes: &'a [String],
}

impl<'a> Village<'a> {
    /// La aldea que vale dentro de una partida: en el Tonalli del día no cuenta ninguna mejora (decisión del PO,
    /// 2026-11-30), para que todos jueguen el mismo día en igualdad de condiciones.
    pub fn for_run(habitantes: &'a [String], daily: bool) -> Village<'a> {
        Village { habitantes: if daily { &[] } else { habitantes } }
    }
    fn unlocks(&self) -> impl Iterator<Item = Unlock> + '_ {
        self.habitantes.iter().filter_map(|id| habitante(id)).flat_map(|h| h.unlocks.iter().copied())
    }
    pub fn has(&self, u: Unlock) -> bool {
        self.unlocks().any(|x| x == u)
    }
    pub fn has_habitante(&self, id: &str) -> bool {
        self.habitantes.iter().any(|h| h == id)
    }
    /// Las armas y atavíos de Quetzal siempre están; el resto los abre la aldea.
    pub fn weapon_ok(&self, s: Set) -> bool {
        s == Set::Quetzal || self.has(Unlock::Arma(s))
    }
    pub fn outfit_ok(&self, s: Set) -> bool {
        s == Set::Quetzal || self.has(Unlock::Atavio(s))
    }
    pub fn vida_extra(&self) -> i32 {
        self.unlocks().filter(|u| *u == Unlock::VidaExtra).count().min(MAX_VIDA_EXTRA) as i32
    }
    pub fn xolotl_revives(&self) -> u32 {
        self.unlocks().filter(|u| *u == Unlock::XolotlRevive).count().min(MAX_XOLOTL_REVIVE) as u32
    }
    /// Cuántas estructuras dibuja la aldea (casas, fogatas, milpa, mercado…).
    pub fn size(&self) -> usize {
        self.habitantes.len()
    }
}

/// Puede crearse: no existe ya y alcanzan los huesos.
pub fn can_create(id: &str, created: &[String], bones: u32) -> bool {
    match habitante(id) {
        Some(h) => !created.iter().any(|c| c == id) && bones >= h.cost,
        None => false,
    }
}

/// Huesos que se conservan al terminar una partida: todos si se gana; si se cae, la mitad
/// redondeada hacia arriba ("los huesos se rompen al caer").
pub fn bones_kept(run_bones: u32, victory: bool) -> u32 {
    if victory {
        run_bones
    } else {
        run_bones.div_ceil(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_run_ignores_the_village() {
        // aldea completa: todas las mejoras
        let all: Vec<String> = HABITANTES.iter().map(|h| h.id.to_string()).collect();
        let normal = Village::for_run(&all, false);
        assert!(normal.has(Unlock::TresPuertas) && normal.vida_extra() == 1 && normal.xolotl_revives() == 1);
        let daily = Village::for_run(&all, true);
        for u in [Unlock::TresPuertas, Unlock::MasCodices, Unlock::MasDuales] {
            assert!(!daily.has(u), "{u:?} no debe aplicar en el Tonalli del día");
        }
        assert_eq!(daily.vida_extra(), 0);
        assert_eq!(daily.xolotl_revives(), 0);
        assert!(daily.weapon_ok(Set::Quetzal));
        assert!(!daily.weapon_ok(Set::Fuego) && !daily.outfit_ok(Set::Jade));
    }

    #[test]
    fn half_the_bones_survive_a_fall() {
        assert_eq!(bones_kept(10, false), 5);
        assert_eq!(bones_kept(7, false), 4, "redondeo hacia arriba");
        assert_eq!(bones_kept(1, false), 1);
        assert_eq!(bones_kept(0, false), 0);
        assert_eq!(bones_kept(7, true), 7, "al ganar se conservan todos");
    }

    #[test]
    fn creating_costs_bones_and_is_unique() {
        let none: Vec<String> = vec![];
        assert!(can_create("amanteca", &none, 20));
        assert!(!can_create("amanteca", &none, 19));
        assert!(!can_create("amanteca", &["amanteca".to_string()], 999));
        assert!(!can_create("nadie", &none, 999));
    }

    #[test]
    fn permanent_power_never_exceeds_the_cap() {
        // aunque se repitan ids en un guardado manipulado, el tope se respeta
        let all: Vec<String> = HABITANTES.iter().map(|h| h.id.to_string()).chain(HABITANTES.iter().map(|h| h.id.to_string())).collect();
        let v = Village { habitantes: &all };
        assert!(v.vida_extra() as usize <= MAX_VIDA_EXTRA);
        assert!(v.xolotl_revives() as usize <= MAX_XOLOTL_REVIVE);
        // en el catálogo, solo esos dos desbloqueos dan poder permanente
        let power: usize = HABITANTES.iter().flat_map(|h| h.unlocks.iter()).filter(|u| matches!(u, Unlock::VidaExtra | Unlock::XolotlRevive)).count();
        assert!(power <= MAX_VIDA_EXTRA + MAX_XOLOTL_REVIVE);
    }

    #[test]
    fn unlocks_open_weapons_and_outfits() {
        let none: Vec<String> = vec![];
        let v = Village { habitantes: &none };
        assert!(v.weapon_ok(Set::Quetzal) && !v.weapon_ok(Set::Jade));
        assert!(v.outfit_ok(Set::Quetzal) && !v.outfit_ok(Set::Viento));
        let some = vec!["chalchiuhtli".to_string(), "amanteca".to_string()];
        let v = Village { habitantes: &some };
        assert!(v.weapon_ok(Set::Jade) && v.outfit_ok(Set::Jade) && v.outfit_ok(Set::Viento));
        assert!(!v.weapon_ok(Set::Viento), "el atavío del viento no trae el bastón");
    }

    #[test]
    fn every_set_can_be_unlocked_and_costs_grow() {
        let v_all: Vec<String> = HABITANTES.iter().map(|h| h.id.to_string()).collect();
        let v = Village { habitantes: &v_all };
        for s in crate::items::SETS {
            assert!(v.weapon_ok(s) && v.outfit_ok(s));
        }
        assert!(HABITANTES.windows(2).all(|w| w[0].cost <= w[1].cost));
    }
}
