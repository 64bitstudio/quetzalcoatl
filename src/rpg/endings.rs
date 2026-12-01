//! Los 3 finales (ticket 053, HU-7 de `docs/definiciones/rpg-cenital.md`).
//!
//! Regla pura sobre las banderas de las decisiones de los tres actos. Cada decisión que cuida a la gente nueva o al
//! Sol suma un punto:
//!
//! - pedir los huesos con respeto (`trato_mictlan` = 1);
//! - que el guerrero águila saltara al fuego y moviera al Sol (`aguila_destino` = 2);
//! - que Cihuacóatl volviera a tener listo el metate (`cihua_camino` = 2);
//! - encerrar a las tzitzimime (`itz_trato` = 2);
//! - vencer la prueba del caracol con astucia (`mictlan_prueba` = 1);
//! - salvar parte de los huesos en la caída (`huesos_salvados` ≥ 1).
//!
//! Hacer enemiga a Mictecacíhuatl (`micteca` = 3) resta dos.
//!
//! | Puntos | Final |
//! |---|---|
//! | 4 o más | **El Quinto Sol camina** |
//! | 2 o 3 | **Gente de huesos rotos** (el final del mito: la humanidad nace pequeña y mortal) |
//! | menos de 2 | **La noche de Tezcatlipoca** |

use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Final {
    Sol = 1,
    Rotos = 2,
    Noche = 3,
}

impl Final {
    pub fn name(self) -> &'static str {
        match self {
            Final::Sol => "El Quinto Sol camina",
            Final::Rotos => "Gente de huesos rotos",
            Final::Noche => "La noche de Tezcatlipoca",
        }
    }
}

/// Puntos de las decisiones (ver el módulo).
pub fn score(flags: &BTreeMap<String, i32>) -> i32 {
    let f = |k: &str| *flags.get(k).unwrap_or(&0);
    let mut s = 0;
    s += (f("trato_mictlan") == 1) as i32;
    s += (f("aguila_destino") == 2) as i32;
    s += (f("cihua_camino") == 2) as i32;
    s += (f("itz_trato") == 2) as i32;
    s += (f("mictlan_prueba") == 1) as i32;
    s += (f("huesos_salvados") >= 1) as i32;
    if f("micteca") == 3 {
        s -= 2;
    }
    s
}

/// El final ya visto, si la historia terminó (para el menú de Estado).
pub fn reached(flags: &BTreeMap<String, i32>) -> Option<Final> {
    if flags.get("fin") != Some(&1) {
        return None;
    }
    match flags.get("final") {
        Some(1) => Some(Final::Sol),
        Some(2) => Some(Final::Rotos),
        Some(3) => Some(Final::Noche),
        _ => None,
    }
}

pub fn ending(flags: &BTreeMap<String, i32>) -> Final {
    match score(flags) {
        s if s >= 4 => Final::Sol,
        s if s >= 2 => Final::Rotos,
        _ => Final::Noche,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags(kv: &[(&str, i32)]) -> BTreeMap<String, i32> {
        kv.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn every_ending_is_reachable_with_some_combination_of_decisions() {
        // todas las combinaciones de las decisiones de los tres actos
        let mut seen = std::collections::BTreeSet::new();
        for trato in 1..=2 {
            for aguila in 1..=2 {
                for cihua in 1..=2 {
                    for itz in 1..=2 {
                        for micteca in 1..=3 {
                            for prueba in 1..=2 {
                                for salvados in 0..=1 {
                                    let f = flags(&[("trato_mictlan", trato), ("aguila_destino", aguila), ("cihua_camino", cihua), ("itz_trato", itz), ("micteca", micteca), ("mictlan_prueba", prueba), ("huesos_salvados", salvados)]);
                                    seen.insert(ending(&f) as i32);
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(seen.len(), 3, "los tres finales salen: {seen:?}");
    }

    #[test]
    fn the_rule_rewards_care_and_punishes_making_an_enemy_of_mictecacihuatl() {
        let best = flags(&[("trato_mictlan", 1), ("aguila_destino", 2), ("cihua_camino", 2), ("itz_trato", 2), ("micteca", 1), ("mictlan_prueba", 1), ("huesos_salvados", 1)]);
        assert_eq!(ending(&best), Final::Sol);
        let worst = flags(&[("trato_mictlan", 2), ("aguila_destino", 1), ("cihua_camino", 1), ("itz_trato", 1), ("micteca", 3), ("mictlan_prueba", 2)]);
        assert_eq!(ending(&worst), Final::Noche);
        let middle = flags(&[("trato_mictlan", 1), ("mictlan_prueba", 1)]);
        assert_eq!(ending(&middle), Final::Rotos);
        // la misma partida, con Mictecacíhuatl enemiga, baja de final
        let mut f = best.clone();
        f.insert("micteca".into(), 3);
        f.insert("huesos_salvados".into(), 0);
        assert_eq!(ending(&f), Final::Rotos);
        assert_eq!(ending(&BTreeMap::new()), Final::Noche, "sin decisiones, la noche");
    }
}
