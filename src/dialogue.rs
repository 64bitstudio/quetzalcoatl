//! Diálogos de Tamoanchan (ticket 007, HU-7) y burlas de Mictlantecuhtli al caer (HU-5).
//! Narrativa en borrador (decisión P8): español con términos en náhuatl, pendiente de revisión del PO.
//! Lógica pura: cada diálogo se abre con condiciones sobre el progreso guardado.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Npc {
    Cihuacoatl,
    Xolotl,
    Ehecatl,
    Macehualtin,
}

pub const NPCS: [Npc; 4] = [Npc::Cihuacoatl, Npc::Xolotl, Npc::Ehecatl, Npc::Macehualtin];

impl Npc {
    pub fn name(self) -> &'static str {
        match self {
            Npc::Cihuacoatl => "Cihuacóatl",
            Npc::Xolotl => "Xólotl",
            Npc::Ehecatl => "Eco de Ehécatl",
            Npc::Macehualtin => "Los primeros humanos",
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Npc::Cihuacoatl => 0xd8a0c0,
            Npc::Xolotl => 0xc8a070,
            Npc::Ehecatl => 0x9ad8ff,
            Npc::Macehualtin => 0xf0dcb0,
        }
    }
}

/// Progreso que abre diálogos (sale del guardado).
#[derive(Clone, Copy, Debug, Default)]
pub struct Ctx {
    pub runs: u32,
    pub deaths: u32,
    pub victories: u32,
    /// Nivel más profundo alcanzado (1–9).
    pub depth: u8,
    pub habitants: usize,
    pub codices: u32,
}

#[derive(Clone, Copy, Debug)]
pub enum Cond {
    Runs(u32),
    Deaths(u32),
    Victories(u32),
    Depth(u8),
    Habitants(usize),
    Codices(u32),
}

impl Cond {
    fn ok(self, c: &Ctx) -> bool {
        match self {
            Cond::Runs(n) => c.runs >= n,
            Cond::Deaths(n) => c.deaths >= n,
            Cond::Victories(n) => c.victories >= n,
            Cond::Depth(n) => c.depth >= n,
            Cond::Habitants(n) => c.habitants >= n,
            Cond::Codices(n) => c.codices >= n,
        }
    }
}

pub struct Dialog {
    pub id: &'static str,
    pub npc: Npc,
    pub conds: &'static [Cond],
    pub lines: &'static [&'static str],
}

macro_rules! d {
    ($id:expr, $npc:ident, [$($c:expr),*], [$($l:expr),+ $(,)?]) => {
        Dialog { id: $id, npc: Npc::$npc, conds: &[$($c),*], lines: &[$($l),+] }
    };
}

/// Orden = prioridad: se muestra el primer diálogo no visto cuyas condiciones se cumplen.
pub const DIALOGS: [Dialog; 19] = [
    d!("c01", Cihuacoatl, [], [
        "Quetzalcóatl, hermano. Mictlantecuhtli guarda los huesos de la gente del cuarto sol.",
        "Bájalos del Mictlán y yo los moleré en mi metate. De ese polvo nacerá la gente nueva.",
    ]),
    d!("c02", Cihuacoatl, [Cond::Runs(1)], [
        "Caíste, y aun así traes huesos en las manos. Ninguna bajada es en vano.",
        "Con cada hueso que salvas, Tamoanchan respira un poco más.",
    ]),
    d!("c03", Cihuacoatl, [Cond::Habitants(1)], [
        "¿Ves? Tu sangre sobre el polvo de hueso dio vida. Esa es la primera de muchas.",
        "Cada habitante te dará algo: armas, atavíos, consejo. Pero el poder lo ganas allá abajo.",
    ]),
    d!("c04", Cihuacoatl, [Cond::Depth(3)], [
        "Llegaste a Itztépetl, el cerro de navajas. Ahí te espera Tezcatlipoca, tu hermano y tu sombra.",
        "No pelees con rabia: él se alimenta de ella.",
    ]),
    d!("c05", Cihuacoatl, [Cond::Deaths(5)], [
        "Cinco veces te devolvió el Mictlán. Mictlantecuhtli se ríe, pero los huesos no mienten:",
        "cada vez llegas más lejos.",
    ]),
    d!("c06", Cihuacoatl, [Cond::Depth(6)], [
        "Temiminaloyan, la de las flechas. Itzpapálotl vuela sobre ella con alas de obsidiana.",
        "Que Ehécatl te preste su soplo para desviarlas.",
    ]),
    d!("c07", Cihuacoatl, [Cond::Victories(1)], [
        "Lo lograste. Los huesos de la humanidad están en mi metate.",
        "Yo muelo, tú sangras, y el Quinto Sol se enciende. Gracias, hermano.",
    ]),
    d!("x01", Xolotl, [], [
        "Hermano. Yo conozco los nueve pasos del Mictlán: guío a los muertos desde siempre.",
        "Bajo contigo. Si caes, te traigo de vuelta, una vez por cada nivel. Y si ves algo que morder, dime: Q.",
    ]),
    d!("x02", Xolotl, [Cond::Runs(2)], ["El río Apanohuaya se cruza mejor con un perro. Te lo digo por experiencia."]),
    d!("x03", Xolotl, [Cond::Codices(1)], [
        "Huele a amate: encontraste un códice.",
        "Los tlacuilos pintaron reglas que ni los dioses respetan.",
    ]),
    d!("x04", Xolotl, [Cond::Depth(4)], ["En Itzehecayan el viento corta como navaja. Esquiva hacia él, no contra él."]),
    d!("x05", Xolotl, [Cond::Habitants(3)], ["La aldea huele a tortillas otra vez. Hacía cuatro soles que no pasaba."]),
    d!("e01", Ehecatl, [], ["Soy el aliento que movió al Sol. Esquiva, y el viento esquivará contigo."]),
    d!("e02", Ehecatl, [Cond::Deaths(3)], ["Morir no es caer: es volver a soplar desde el principio."]),
    d!("e03", Ehecatl, [Cond::Depth(5)], ["Pancuetlacalaya ondea sus banderas. Donde ondea una, hay escudos. Rodéalos."]),
    d!("e04", Ehecatl, [Cond::Victories(2)], ["Dos veces venciste al señor del Mictlán. Los soles anteriores te miran desde el cielo."]),
    d!("m01", Macehualtin, [Cond::Habitants(1)], ["Despertamos del polvo y lo primero que vimos fue tu penacho. ¿Eres tú quien nos trajo?"]),
    d!("m02", Macehualtin, [Cond::Habitants(4)], ["Ya somos muchos. Hay milpa, hay fuego, hay mercado. Solo falta que el Sol camine."]),
    d!("m03", Macehualtin, [Cond::Runs(10)], ["Te vimos bajar diez veces y diez veces volviste. Cantaremos eso cuando seamos viejos."]),
];

fn available<'a>(npc: Npc, c: &'a Ctx) -> impl Iterator<Item = &'static Dialog> + 'a {
    DIALOGS.iter().filter(move |d| d.npc == npc && d.conds.iter().all(|k| k.ok(c)))
}

/// Primer diálogo nuevo (no visto); si no hay, repite el último disponible. `None` si el personaje aún no habla.
pub fn pick(npc: Npc, c: &Ctx, seen: &dyn Fn(&str) -> bool) -> Option<(&'static Dialog, bool)> {
    if let Some(d) = available(npc, c).find(|d| !seen(d.id)) {
        return Some((d, true));
    }
    available(npc, c).last().map(|d| (d, false))
}

pub fn has_new(npc: Npc, c: &Ctx, seen: &dyn Fn(&str) -> bool) -> bool {
    matches!(pick(npc, c, seen), Some((_, true)))
}

/// Burla de Mictlantecuhtli al caer, según el nivel alcanzado (0 = prólogo).
pub fn death_taunt(depth: u8) -> &'static str {
    match depth {
        0 => "Aún no has bajado y ya tropiezas.",
        1 | 2 => "¿Tan pronto? Mis perros ni siquiera ladraron.",
        3 => "El cerro de navajas te cortó. Tezcatlipoca manda saludos.",
        4 | 5 => "El viento y las banderas te detuvieron. Los huesos se quedan conmigo.",
        6 => "Las flechas de Temiminaloyan nunca fallan dos veces.",
        7 | 8 => "Tan cerca de mis aguas negras, y tan lejos de tus huesos.",
        _ => "Llegaste a mi casa y aun así te fuiste con las manos rotas.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: &str) -> bool {
        false
    }

    #[test]
    fn ids_are_unique_and_every_npc_but_humans_speaks_from_the_start() {
        for (i, d) in DIALOGS.iter().enumerate() {
            assert!(DIALOGS[i + 1..].iter().all(|o| o.id != d.id), "id repetido {}", d.id);
            assert!(d.lines.iter().all(|l| !l.is_empty()));
        }
        let c = Ctx::default();
        assert!(pick(Npc::Cihuacoatl, &c, &none).is_some());
        assert!(pick(Npc::Xolotl, &c, &none).is_some());
        assert!(pick(Npc::Macehualtin, &c, &none).is_none(), "sin habitantes no hay humanos que hablen");
    }

    #[test]
    fn first_unseen_dialog_in_priority_order() {
        let c = Ctx { runs: 3, deaths: 3, habitants: 1, ..Ctx::default() };
        let (d, new) = pick(Npc::Cihuacoatl, &c, &none).unwrap();
        assert_eq!((d.id, new), ("c01", true));
        let seen = |id: &str| id == "c01";
        assert_eq!(pick(Npc::Cihuacoatl, &c, &seen).unwrap().0.id, "c02");
        let seen = |id: &str| id == "c01" || id == "c02";
        assert_eq!(pick(Npc::Cihuacoatl, &c, &seen).unwrap().0.id, "c03");
    }

    #[test]
    fn conditions_gate_dialogs() {
        let seen = |id: &str| id == "c01" || id == "c02" || id == "c03";
        // sin llegar al nivel 3 no aparece el aviso de Tezcatlipoca
        let c = Ctx { runs: 1, habitants: 1, depth: 2, ..Ctx::default() };
        assert!(!has_new(Npc::Cihuacoatl, &c, &seen));
        let c = Ctx { depth: 3, ..c };
        assert_eq!(pick(Npc::Cihuacoatl, &c, &seen).unwrap().0.id, "c04");
        // el códice abre el comentario de Xólotl
        let seen_x = |id: &str| id == "x01";
        assert!(!has_new(Npc::Xolotl, &Ctx::default(), &seen_x));
        assert!(has_new(Npc::Xolotl, &Ctx { codices: 1, ..Ctx::default() }, &seen_x));
    }

    #[test]
    fn repeats_last_when_nothing_new() {
        let all = |_: &str| true;
        let (d, new) = pick(Npc::Ehecatl, &Ctx::default(), &all).unwrap();
        assert_eq!((d.id, new), ("e01", false));
    }

    #[test]
    fn taunts_depend_on_depth() {
        assert_ne!(death_taunt(1), death_taunt(3));
        assert_ne!(death_taunt(3), death_taunt(9));
        assert_eq!(death_taunt(1), death_taunt(2));
    }
}
