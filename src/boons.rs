//! Bendiciones de los dioses (ticket 004, HU-2 y HU-3 de `docs/definiciones/roguelite-mictlan.md`).
//!
//! Catálogo orientado a datos + "puntos de enganche" puros que el combate consulta:
//! `on_hit` (al golpear), `on_dodge` (al esquivar), `on_kill` (al matar), `on_hurt` (al recibir daño),
//! `on_launch` (al lanzar), `on_slam` (al clavar). Cada dios gobierna una acción distinta del moveset:
//! Ehécatl la esquiva, Tláloc el ataque básico, Xiuhtecuhtli el especial y el fuego, Coatlicue el
//! lanzador/clavado y la defensa. Tezcatlipoca ofrece pactos: mucho poder con una maldición visible.
//! Las bendiciones son poder de la partida: se pierden al terminarla.

use crate::rng::Rng;

/// Habilidades que conceden ciertas bendiciones (antes eran el árbol de habilidades).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ability {
    Rafaga,
    Torbellino,
    SerpienteFuego,
    Combustion,
    NuevoFuego,
    SangrePreciosa,
    Renacer,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum God {
    Ehecatl,
    Tlaloc,
    Xiuhtecuhtli,
    Coatlicue,
    Tezcatlipoca,
}

pub const GODS: [God; 4] = [God::Ehecatl, God::Tlaloc, God::Xiuhtecuhtli, God::Coatlicue];

impl God {
    pub fn name(self) -> &'static str {
        match self {
            God::Ehecatl => "Ehécatl",
            God::Tlaloc => "Tláloc",
            God::Xiuhtecuhtli => "Xiuhtecuhtli",
            God::Coatlicue => "Coatlicue",
            God::Tezcatlipoca => "Tezcatlipoca",
        }
    }
    pub fn color(self) -> u32 {
        match self {
            God::Ehecatl => 0x9ad8ff,
            God::Tlaloc => 0x4a9cff,
            God::Xiuhtecuhtli => 0xff8a1f,
            God::Coatlicue => 0x7ac05a,
            God::Tezcatlipoca => 0xb05ae0,
        }
    }
    /// Qué acción del moveset gobierna.
    pub fn domain(self) -> &'static str {
        match self {
            God::Ehecatl => "esquiva",
            God::Tlaloc => "ataque",
            God::Xiuhtecuhtli => "especial y fuego",
            God::Coatlicue => "lanzador, clavado y defensa",
            God::Tezcatlipoca => "pactos",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Rarity {
    Comun,
    Rara,
    Epica,
    Legendaria,
}

impl Rarity {
    pub fn up(self) -> Rarity {
        match self {
            Rarity::Comun => Rarity::Rara,
            Rarity::Rara => Rarity::Epica,
            _ => Rarity::Legendaria,
        }
    }
    pub fn mult(self) -> f32 {
        match self {
            Rarity::Comun => 1.0,
            Rarity::Rara => 1.5,
            Rarity::Epica => 2.0,
            Rarity::Legendaria => 3.0,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Rarity::Comun => "Común",
            Rarity::Rara => "Rara",
            Rarity::Epica => "Épica",
            Rarity::Legendaria => "Legendaria",
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Rarity::Comun => 0xdddddd,
            Rarity::Rara => 0x6ab0ff,
            Rarity::Epica => 0xc07aff,
            Rarity::Legendaria => 0xffd23f,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Curse {
    /// Recibes +1 de daño por golpe.
    DanoExtra,
    /// No puedes curarte hasta bajar al siguiente nivel.
    SinCuracion,
    /// -1 vida máxima.
    MenosVida,
    /// El combo se pierde completo al recibir daño.
    ComboFragil,
}

impl Curse {
    pub fn text(self) -> &'static str {
        match self {
            Curse::DanoExtra => "Recibes +1 de daño",
            Curse::SinCuracion => "Sin curación en este nivel",
            Curse::MenosVida => "-1 vida máxima",
            Curse::ComboFragil => "El combo se pierde entero al recibir daño",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BoonId {
    // Ehécatl — esquiva
    PasoDelViento,
    RafagaCortante,
    DobleSalto,
    PiesLigeros,
    Torbellino,
    EsquivaDivina,
    // Tláloc — ataque
    RayoDeTlaloc,
    TormentaEncadenada,
    LluviaFertil,
    Granizo,
    Diluvio,
    // Xiuhtecuhtli — especial y fuego
    SerpienteDeFuego,
    FiloArdiente,
    Combustion,
    FuegoNuevo,
    BrasaEterna,
    SerpienteDoble,
    // Coatlicue — lanzador, clavado, defensa
    FaldaDeSerpientes,
    ClavadoSismico,
    PielDeJade,
    EscudoDeJade,
    Renacer,
    SangrePreciosa,
    // Tezcatlipoca — pactos
    EspejoHumeante,
    NocheSinLuna,
    CorazonDeJaguar,
    HumoNegro,
    // Duales
    Huracan,
    LluviaDeFuego,
    SerpienteDeLava,
    VendavalDeTierra,
}

pub struct BoonDef {
    pub id: BoonId,
    pub god: God,
    /// Segundo dios requerido (bendiciones duales).
    pub partner: Option<God>,
    pub name: &'static str,
    /// `{n}` se reemplaza por el valor según la rareza.
    pub desc: &'static str,
    pub stack: bool,
    pub curse: Option<Curse>,
    /// Bendición que hay que tener antes (p. ej. Serpiente doble requiere Serpiente de fuego).
    pub requires: Option<BoonId>,
}

macro_rules! b {
    ($id:ident, $god:ident, $name:expr, $desc:expr, $stack:expr) => {
        BoonDef { id: BoonId::$id, god: God::$god, partner: None, name: $name, desc: $desc, stack: $stack, curse: None, requires: None }
    };
}

pub const CATALOG: [BoonDef; 31] = [
    b!(PasoDelViento, Ehecatl, "Paso del viento", "Cada esquiva suelta un vendaval que hace {n} de daño.", true),
    b!(RafagaCortante, Ehecatl, "Ráfaga cortante", "Tu esquiva corta a quien atraviesas: {n} de daño.", true),
    b!(DobleSalto, Ehecatl, "Doble salto", "Las plumas de Quetzalcóatl te dejan saltar otra vez en el aire.", false),
    b!(PiesLigeros, Ehecatl, "Pies ligeros", "+{n}% de velocidad y la esquiva se recarga más rápido.", true),
    b!(Torbellino, Ehecatl, "Torbellino", "V / U: un remolino te rodea 3 s y destroza a quien se acerque.", false),
    b!(EsquivaDivina, Ehecatl, "Esquiva divina", "La esquiva perfecta da {n} de energía y el contraataque pega x3.", true),
    b!(RayoDeTlaloc, Tlaloc, "Rayo de Tláloc", "El tercer golpe de cada combo llama un rayo: {n} de daño.", true),
    b!(TormentaEncadenada, Tlaloc, "Tormenta encadenada", "Tus golpes tienen {n}% de saltar como rayo a 2 enemigos cercanos.", true),
    b!(LluviaFertil, Tlaloc, "Lluvia fértil", "Cada enemigo derrotado tiene {n}% de curarte 1 vida.", true),
    b!(Granizo, Tlaloc, "Granizo", "+{n} de daño a tus golpes.", true),
    b!(Diluvio, Tlaloc, "Diluvio", "Tus golpes mojan; los rayos hacen {n}% más daño a los mojados.", true),
    b!(SerpienteDeFuego, Xiuhtecuhtli, "Serpiente de fuego", "X / K: lanzas una Xiuhcóatl que quema. +{n} de daño.", true),
    b!(FiloArdiente, Xiuhtecuhtli, "Filo ardiente", "Tus golpes queman y hacen +1 de daño.", false),
    b!(Combustion, Xiuhtecuhtli, "Combustión", "Los enemigos que mueren quemándose explotan.", false),
    b!(FuegoNuevo, Xiuhtecuhtli, "Fuego Nuevo", "B / I: una lluvia de fuego cae del cielo frente a ti.", false),
    b!(BrasaEterna, Xiuhtecuhtli, "Brasa eterna", "Las quemaduras hacen x{n} de daño.", true),
    BoonDef {
        id: BoonId::SerpienteDoble,
        god: God::Xiuhtecuhtli,
        partner: None,
        name: "Serpiente doble",
        desc: "Tu Xiuhcóatl sale de dos en dos.",
        stack: false,
        curse: None,
        requires: Some(BoonId::SerpienteDeFuego),
    },
    b!(FaldaDeSerpientes, Coatlicue, "Falda de serpientes", "Tu lanzador suelta serpientes que muerden: {n} de daño.", true),
    b!(ClavadoSismico, Coatlicue, "Clavado sísmico", "El clavado abarca más y hace +{n} de daño.", true),
    b!(PielDeJade, Coatlicue, "Piel de jade", "+{n} de vida máxima.", true),
    b!(EscudoDeJade, Coatlicue, "Escudo de jade", "Un escudo absorbe un golpe; se recarga en 8 s.", false),
    b!(Renacer, Coatlicue, "Renacer", "Al caer, renaces una vez con la mitad de vida.", false),
    b!(SangrePreciosa, Coatlicue, "Sangre preciosa", "Cada enemigo derrotado da 10 de energía y puede curarte.", false),
    BoonDef { id: BoonId::EspejoHumeante, god: God::Tezcatlipoca, partner: None, name: "Espejo humeante", desc: "+60% de daño.", stack: false, curse: Some(Curse::DanoExtra), requires: None },
    BoonDef { id: BoonId::NocheSinLuna, god: God::Tezcatlipoca, partner: None, name: "Noche sin luna", desc: "El frenesí se llena el doble de rápido.", stack: false, curse: Some(Curse::SinCuracion), requires: None },
    BoonDef { id: BoonId::CorazonDeJaguar, god: God::Tezcatlipoca, partner: None, name: "Corazón de jaguar", desc: "20% de golpes críticos (x2).", stack: false, curse: Some(Curse::MenosVida), requires: None },
    BoonDef { id: BoonId::HumoNegro, god: God::Tezcatlipoca, partner: None, name: "Humo negro", desc: "El frenesí dura 12 s y te cura mientras dura.", stack: false, curse: Some(Curse::ComboFragil), requires: None },
    BoonDef { id: BoonId::Huracan, god: God::Ehecatl, partner: Some(God::Tlaloc), name: "Huracán", desc: "Al esquivar, rayos caen sobre los enemigos cercanos: {n} de daño.", stack: false, curse: None, requires: None },
    BoonDef { id: BoonId::LluviaDeFuego, god: God::Xiuhtecuhtli, partner: Some(God::Tlaloc), name: "Lluvia de fuego", desc: "Tus rayos queman.", stack: false, curse: None, requires: None },
    BoonDef { id: BoonId::SerpienteDeLava, god: God::Coatlicue, partner: Some(God::Xiuhtecuhtli), name: "Serpiente de lava", desc: "El clavado deja a los enemigos ardiendo.", stack: false, curse: None, requires: None },
    BoonDef { id: BoonId::VendavalDeTierra, god: God::Ehecatl, partner: Some(God::Coatlicue), name: "Vendaval de tierra", desc: "El lanzador levanta también a los enemigos cercanos.", stack: false, curse: None, requires: None },
];

pub fn def(id: BoonId) -> &'static BoonDef {
    CATALOG.iter().find(|d| d.id == id).expect("toda bendición está en el catálogo")
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Owned {
    pub id: BoonId,
    pub rarity: Rarity,
}

/// Valor mostrado en la descripción según la rareza.
pub fn value(id: BoonId, r: Rarity) -> i32 {
    let m = r.mult();
    let v = match id {
        BoonId::PasoDelViento => 2.0 * m,
        BoonId::RafagaCortante => 2.0 * m,
        BoonId::PiesLigeros => 10.0 * m,
        BoonId::EsquivaDivina => 20.0 * m,
        BoonId::RayoDeTlaloc => 3.0 * m,
        BoonId::TormentaEncadenada => 20.0 * m,
        BoonId::LluviaFertil => 15.0 * m,
        BoonId::Granizo => m,
        BoonId::Diluvio => 50.0 * m,
        BoonId::SerpienteDeFuego => m,
        BoonId::BrasaEterna => 1.0 + m,
        BoonId::FaldaDeSerpientes => 2.0 * m,
        BoonId::ClavadoSismico => 2.0 * m,
        BoonId::PielDeJade => 1.0 + m,
        BoonId::Huracan => 2.0 * m,
        _ => 0.0,
    };
    v.round() as i32
}

pub fn describe(o: &Owned) -> String {
    def(o.id).desc.replace("{n}", &value(o.id, o.rarity).to_string())
}

/// Golpe del jugador según el combo (para `on_hit`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HitKind {
    Normal,
    /// Tercer golpe del combo en el suelo o tercer golpe aéreo.
    Finisher,
}

#[derive(Debug, Default, PartialEq)]
pub struct OnHit {
    /// Rayo sobre el objetivo.
    pub lightning: Option<i32>,
    /// Rayo que salta a (daño, número de enemigos).
    pub chain: Option<(i32, usize)>,
    pub wet: bool,
    /// Los rayos queman (Lluvia de fuego).
    pub burning_bolts: bool,
    /// Multiplicador de daño de rayo contra enemigos mojados.
    pub wet_bonus: f32,
}

#[derive(Debug, Default, PartialEq)]
pub struct OnDodge {
    pub gust: Option<i32>,
    pub cut: Option<i32>,
    pub storm: Option<i32>,
    pub energy: f32,
    pub counter_mult: i32,
}

#[derive(Debug, Default, PartialEq)]
pub struct OnKill {
    pub heal: i32,
    pub energy: f32,
}

#[derive(Debug, Default, PartialEq)]
pub struct OnHurt {
    pub dmg: i32,
    pub lose_whole_combo: bool,
}

#[derive(Debug, Default, PartialEq)]
pub struct OnLaunch {
    pub snakes: Option<i32>,
    pub area: Option<f32>,
}

#[derive(Debug, PartialEq)]
pub struct OnSlam {
    pub radius_mult: f32,
    pub extra_dmg: i32,
    pub burn: bool,
}

#[derive(Debug, PartialEq)]
pub struct StatMods {
    pub dmg_mult: f32,
    pub melee_flat: i32,
    pub fire_flat: i32,
    pub speed_add: f32,
    pub dash_cd_mult: f32,
    pub max_hp_add: i32,
    pub air_jumps: i32,
    pub burn_mult_add: i32,
    pub crit: f32,
    pub melee_burn: bool,
    pub shield: bool,
}

impl Default for StatMods {
    fn default() -> Self {
        StatMods {
            dmg_mult: 1.0,
            melee_flat: 0,
            fire_flat: 0,
            speed_add: 0.0,
            dash_cd_mult: 1.0,
            max_hp_add: 0,
            air_jumps: 0,
            burn_mult_add: 0,
            crit: 0.0,
            melee_burn: false,
            shield: false,
        }
    }
}

/// Bendiciones y maldiciones de la partida en curso.
#[derive(Clone, Debug, Default)]
pub struct Build {
    pub owned: Vec<Owned>,
    /// Maldición y nivel en que expira (`None` = toda la partida).
    pub curses: Vec<(Curse, Option<u8>)>,
}

impl Build {
    pub fn has(&self, id: BoonId) -> bool {
        self.owned.iter().any(|o| o.id == id)
    }

    /// Suma de multiplicadores de rareza de una bendición (apilable).
    pub fn power(&self, id: BoonId) -> f32 {
        self.owned.iter().filter(|o| o.id == id).map(|o| o.rarity.mult()).sum()
    }

    fn val(&self, id: BoonId) -> i32 {
        self.owned.iter().filter(|o| o.id == id).map(|o| value(id, o.rarity)).sum()
    }

    pub fn add(&mut self, o: Owned, depth: u8) {
        if let Some(c) = def(o.id).curse {
            let until = if c == Curse::SinCuracion { Some(depth + 1) } else { None };
            self.curses.push((c, until));
        }
        self.owned.push(o);
    }

    pub fn active_curses(&self, depth: u8) -> Vec<Curse> {
        self.curses.iter().filter(|(_, until)| until.is_none_or(|u| depth < u)).map(|(c, _)| *c).collect()
    }

    pub fn has_god(&self, g: God) -> bool {
        self.owned.iter().any(|o| def(o.id).god == g || def(o.id).partner == Some(g))
    }

    /// Dios con más bendiciones (para el color del penacho).
    pub fn dominant_god(&self) -> Option<God> {
        let mut best = None;
        let mut n_best = 0;
        for g in GODS {
            let n = self.owned.iter().filter(|o| def(o.id).god == g).count();
            if n > n_best {
                n_best = n;
                best = Some(g);
            }
        }
        best
    }

    /// Habilidad que concede una bendición.
    pub fn grants(&self, s: Ability) -> bool {
        let id = match s {
            Ability::Rafaga => BoonId::RafagaCortante,
            Ability::Torbellino => BoonId::Torbellino,
            Ability::SerpienteFuego => BoonId::SerpienteDeFuego,
            Ability::Combustion => BoonId::Combustion,
            Ability::NuevoFuego => BoonId::FuegoNuevo,
            Ability::SangrePreciosa => BoonId::SangrePreciosa,
            Ability::Renacer => BoonId::Renacer,
        };
        self.has(id)
    }

    pub fn stat_mods(&self, depth: u8) -> StatMods {
        let curses = self.active_curses(depth);
        StatMods {
            dmg_mult: if self.has(BoonId::EspejoHumeante) { 1.6 } else { 1.0 },
            melee_flat: self.val(BoonId::Granizo),
            fire_flat: self.val(BoonId::SerpienteDeFuego).max(1) - 1,
            speed_add: self.val(BoonId::PiesLigeros) as f32 / 100.0,
            dash_cd_mult: if self.has(BoonId::PiesLigeros) { 0.6 } else { 1.0 },
            max_hp_add: self.val(BoonId::PielDeJade) - if curses.contains(&Curse::MenosVida) { 1 } else { 0 },
            air_jumps: if self.has(BoonId::DobleSalto) { 1 } else { 0 },
            burn_mult_add: if self.has(BoonId::BrasaEterna) { self.val(BoonId::BrasaEterna) - 1 } else { 0 },
            crit: if self.has(BoonId::CorazonDeJaguar) { 0.2 } else { 0.0 },
            melee_burn: self.has(BoonId::FiloArdiente),
            shield: self.has(BoonId::EscudoDeJade),
        }
    }

    /// Al golpear con un ataque cuerpo a cuerpo. `roll` ∈ [0,1) decide las probabilidades.
    pub fn on_hit(&self, kind: HitKind, roll: f32) -> OnHit {
        let mut r = OnHit { wet_bonus: 1.0, ..OnHit::default() };
        if kind == HitKind::Finisher && self.has(BoonId::RayoDeTlaloc) {
            r.lightning = Some(self.val(BoonId::RayoDeTlaloc));
        }
        let chance = self.val(BoonId::TormentaEncadenada) as f32 / 100.0;
        if chance > 0.0 && roll < chance {
            r.chain = Some((2 * self.power(BoonId::TormentaEncadenada).round() as i32, 2));
        }
        if self.has(BoonId::Diluvio) {
            r.wet = true;
            r.wet_bonus = 1.0 + self.val(BoonId::Diluvio) as f32 / 100.0;
        }
        r.burning_bolts = self.has(BoonId::LluviaDeFuego);
        r
    }

    pub fn on_dodge(&self, perfect: bool) -> OnDodge {
        let mut r = OnDodge { counter_mult: 2, ..OnDodge::default() };
        if self.has(BoonId::PasoDelViento) {
            r.gust = Some(self.val(BoonId::PasoDelViento));
        }
        if self.has(BoonId::RafagaCortante) {
            r.cut = Some(self.val(BoonId::RafagaCortante));
        }
        if self.has(BoonId::Huracan) {
            r.storm = Some(self.val(BoonId::Huracan));
        }
        if perfect && self.has(BoonId::EsquivaDivina) {
            r.energy = self.val(BoonId::EsquivaDivina) as f32;
            r.counter_mult = 3;
        }
        r
    }

    pub fn on_kill(&self, roll: f32) -> OnKill {
        let mut r = OnKill::default();
        let chance = self.val(BoonId::LluviaFertil) as f32 / 100.0;
        if chance > 0.0 && roll < chance {
            r.heal = 1;
        }
        r
    }

    pub fn on_hurt(&self, dmg: i32, depth: u8) -> OnHurt {
        let curses = self.active_curses(depth);
        OnHurt {
            dmg: dmg + if curses.contains(&Curse::DanoExtra) { 1 } else { 0 },
            lose_whole_combo: curses.contains(&Curse::ComboFragil),
        }
    }

    pub fn on_launch(&self) -> OnLaunch {
        OnLaunch {
            snakes: self.has(BoonId::FaldaDeSerpientes).then(|| self.val(BoonId::FaldaDeSerpientes)),
            area: self.has(BoonId::VendavalDeTierra).then_some(44.0),
        }
    }

    pub fn on_slam(&self) -> OnSlam {
        OnSlam {
            radius_mult: 1.0 + 0.3 * self.power(BoonId::ClavadoSismico),
            extra_dmg: self.val(BoonId::ClavadoSismico),
            burn: self.has(BoonId::SerpienteDeLava),
        }
    }

    pub fn can_heal(&self, depth: u8) -> bool {
        !self.active_curses(depth).contains(&Curse::SinCuracion)
    }

    /// Pluma de quetzal: sube un nivel la rareza de una bendición al azar (que no sea legendaria ni pacto).
    pub fn upgrade_random(&mut self, r: &mut Rng) -> Option<Owned> {
        let idx: Vec<usize> = self
            .owned
            .iter()
            .enumerate()
            .filter(|(_, o)| o.rarity < Rarity::Legendaria && def(o.id).curse.is_none())
            .map(|(i, _)| i)
            .collect();
        if idx.is_empty() {
            return None;
        }
        let i = idx[(r.next_u32() as usize) % idx.len()];
        let o = &mut self.owned[i];
        o.rarity = match o.rarity {
            Rarity::Comun => Rarity::Rara,
            Rarity::Rara => Rarity::Epica,
            _ => Rarity::Legendaria,
        };
        Some(*o)
    }

    pub fn frenzy_gain(&self) -> f32 {
        if self.has(BoonId::NocheSinLuna) {
            2.0
        } else {
            1.0
        }
    }

    pub fn frenzy_time(&self) -> f32 {
        if self.has(BoonId::HumoNegro) {
            12.0
        } else {
            8.0
        }
    }

    pub fn frenzy_heals(&self) -> bool {
        self.has(BoonId::HumoNegro)
    }

    pub fn double_serpent(&self) -> bool {
        self.has(BoonId::SerpienteDoble)
    }
}

fn eligible(d: &BoonDef, b: &Build) -> bool {
    if !d.stack && b.has(d.id) {
        return false;
    }
    if let Some(req) = d.requires {
        if !b.has(req) {
            return false;
        }
    }
    if let Some(p) = d.partner {
        // dual: hay que tener bendiciones de ambos dioses
        if !(b.has_god(d.god) && b.has_god(p)) {
            return false;
        }
    }
    true
}

pub fn roll_rarity(r: &mut Rng, depth: u8) -> Rarity {
    let d = depth as u32;
    let weights = [60u32, 27 + d * 2, 10 + d, 3 + d / 2];
    let total: u32 = weights.iter().sum();
    let mut t = r.next_u32() % total;
    for (i, w) in weights.iter().enumerate() {
        if t < *w {
            return [Rarity::Comun, Rarity::Rara, Rarity::Epica, Rarity::Legendaria][i];
        }
        t -= w;
    }
    Rarity::Comun
}

/// Hasta 3 opciones del dios de la puerta (incluye duales en las que participa, si se cumplen requisitos).
/// `dual_bias` (Tlamatini, el sabio): las duales elegibles cuentan doble.
pub fn offer(god: God, b: &Build, r: &mut Rng, depth: u8, dual_bias: bool) -> Vec<Owned> {
    let mut pool: Vec<&BoonDef> =
        CATALOG.iter().filter(|d| (d.god == god || d.partner == Some(god)) && eligible(d, b)).collect();
    if dual_bias {
        let duals: Vec<&BoonDef> = pool.iter().copied().filter(|d| d.partner.is_some()).collect();
        pool.extend(duals);
    }
    let mut out = Vec::new();
    let n = if god == God::Tezcatlipoca { 2 } else { 3 };
    while out.len() < n && !pool.is_empty() {
        let i = (r.next_u32() as usize) % pool.len();
        let d = pool.remove(i);
        pool.retain(|x| x.id != d.id);
        let rarity = if d.curse.is_some() || d.partner.is_some() { Rarity::Epica } else { roll_rarity(r, depth) };
        out.push(Owned { id: d.id, rarity });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(ids: &[(BoonId, Rarity)]) -> Build {
        let mut b = Build::default();
        for (id, r) in ids {
            b.add(Owned { id: *id, rarity: *r }, 1);
        }
        b
    }

    #[test]
    fn catalog_is_consistent() {
        for (i, d) in CATALOG.iter().enumerate() {
            assert!(CATALOG[i + 1..].iter().all(|o| o.id != d.id), "id repetido: {:?}", d.id);
            assert_eq!(d.curse.is_some(), d.god == God::Tezcatlipoca, "{:?}: solo los pactos traen maldición", d.id);
            if d.desc.contains("{n}") {
                assert!(value(d.id, Rarity::Comun) > 0, "{:?} muestra un valor pero no lo define", d.id);
            }
        }
        // cada dios principal ofrece al menos 5 bendiciones propias
        for g in GODS {
            assert!(CATALOG.iter().filter(|d| d.god == g && d.partner.is_none()).count() >= 5);
        }
        assert_eq!(CATALOG.iter().filter(|d| d.partner.is_some()).count(), 4);
    }

    #[test]
    fn each_god_governs_a_distinct_action() {
        let domains: Vec<&str> = GODS.iter().map(|g| g.domain()).collect();
        for (i, d) in domains.iter().enumerate() {
            assert!(!domains[i + 1..].contains(d));
        }
    }

    #[test]
    fn offer_gives_three_options_from_that_god() {
        let mut r = Rng::new(5);
        for g in GODS {
            let o = offer(g, &Build::default(), &mut r, 1, false);
            assert_eq!(o.len(), 3);
            assert!(o.iter().all(|x| def(x.id).god == g));
            assert!(o.iter().all(|x| def(x.id).partner.is_none()), "sin requisitos no hay duales");
            for (i, a) in o.iter().enumerate() {
                assert!(o[i + 1..].iter().all(|b| b.id != a.id));
            }
        }
    }

    #[test]
    fn non_stackable_and_prerequisites_are_respected() {
        let b = with(&[(BoonId::DobleSalto, Rarity::Comun)]);
        let mut r = Rng::new(9);
        for _ in 0..200 {
            assert!(offer(God::Ehecatl, &b, &mut r, 1, false).iter().all(|o| o.id != BoonId::DobleSalto));
            assert!(offer(God::Xiuhtecuhtli, &b, &mut r, 1, false).iter().all(|o| o.id != BoonId::SerpienteDoble));
        }
        let b = with(&[(BoonId::SerpienteDeFuego, Rarity::Comun)]);
        assert!((0..200).any(|_| offer(God::Xiuhtecuhtli, &b, &mut r, 1, false).iter().any(|o| o.id == BoonId::SerpienteDoble)));
    }

    #[test]
    fn duals_need_both_gods() {
        let mut r = Rng::new(3);
        let only_wind = with(&[(BoonId::PasoDelViento, Rarity::Comun)]);
        assert!((0..300).all(|_| offer(God::Ehecatl, &only_wind, &mut r, 1, false).iter().all(|o| o.id != BoonId::Huracan)));
        let both = with(&[(BoonId::PasoDelViento, Rarity::Comun), (BoonId::Granizo, Rarity::Comun)]);
        assert!((0..300).any(|_| offer(God::Ehecatl, &both, &mut r, 1, false).iter().any(|o| o.id == BoonId::Huracan)));
        assert!((0..300).any(|_| offer(God::Tlaloc, &both, &mut r, 1, false).iter().any(|o| o.id == BoonId::Huracan)));
    }

    #[test]
    fn sage_makes_duals_more_frequent() {
        let both = with(&[(BoonId::PasoDelViento, Rarity::Comun), (BoonId::Granizo, Rarity::Comun)]);
        let count = |bias: bool| {
            let mut r = Rng::new(11);
            (0..600).filter(|_| offer(God::Ehecatl, &both, &mut r, 1, bias).iter().any(|o| o.id == BoonId::Huracan)).count()
        };
        assert!(count(true) > count(false));
    }

    #[test]
    fn pacts_offer_two_and_carry_curses() {
        let mut r = Rng::new(1);
        let o = offer(God::Tezcatlipoca, &Build::default(), &mut r, 2, false);
        assert_eq!(o.len(), 2);
        let mut b = Build::default();
        b.add(Owned { id: BoonId::NocheSinLuna, rarity: Rarity::Epica }, 2);
        assert!(!b.can_heal(2), "sin curación en el nivel del pacto");
        assert!(b.can_heal(3), "la maldición se levanta al bajar de nivel");
        b.add(Owned { id: BoonId::EspejoHumeante, rarity: Rarity::Epica }, 2);
        assert_eq!(b.on_hurt(1, 5).dmg, 2);
        assert!((b.stat_mods(5).dmg_mult - 1.6).abs() < 1e-6);
    }

    #[test]
    fn hook_on_hit() {
        let b = with(&[(BoonId::RayoDeTlaloc, Rarity::Epica)]);
        assert_eq!(b.on_hit(HitKind::Finisher, 0.9).lightning, Some(6));
        assert_eq!(b.on_hit(HitKind::Normal, 0.9).lightning, None);
        let b = with(&[(BoonId::TormentaEncadenada, Rarity::Comun)]);
        assert_eq!(b.on_hit(HitKind::Normal, 0.1).chain, Some((2, 2)));
        assert_eq!(b.on_hit(HitKind::Normal, 0.5).chain, None, "20% de probabilidad");
        let b = with(&[(BoonId::Diluvio, Rarity::Comun)]);
        let h = b.on_hit(HitKind::Normal, 0.5);
        assert!(h.wet && (h.wet_bonus - 1.5).abs() < 1e-6);
    }

    #[test]
    fn hook_on_dodge() {
        let b = with(&[(BoonId::PasoDelViento, Rarity::Rara), (BoonId::EsquivaDivina, Rarity::Comun)]);
        let d = b.on_dodge(false);
        assert_eq!(d.gust, Some(3));
        assert_eq!(d.counter_mult, 2);
        let d = b.on_dodge(true);
        assert_eq!(d.counter_mult, 3);
        assert_eq!(d.energy, 20.0);
        assert_eq!(Build::default().on_dodge(true), OnDodge { counter_mult: 2, ..OnDodge::default() });
    }

    #[test]
    fn hook_on_kill_on_launch_on_slam() {
        let b = with(&[(BoonId::LluviaFertil, Rarity::Comun)]);
        assert_eq!(b.on_kill(0.1).heal, 1);
        assert_eq!(b.on_kill(0.9).heal, 0);
        let b = with(&[(BoonId::FaldaDeSerpientes, Rarity::Comun)]);
        assert_eq!(b.on_launch().snakes, Some(2));
        assert_eq!(b.on_launch().area, None);
        let b = with(&[(BoonId::ClavadoSismico, Rarity::Comun)]);
        let s = b.on_slam();
        assert!(s.radius_mult > 1.0 && s.extra_dmg == 2 && !s.burn);
    }

    #[test]
    fn hook_on_hurt_combo_fragile() {
        let mut b = Build::default();
        assert!(!b.on_hurt(1, 1).lose_whole_combo);
        b.add(Owned { id: BoonId::HumoNegro, rarity: Rarity::Epica }, 1);
        assert!(b.on_hurt(1, 1).lose_whole_combo);
        assert_eq!(b.frenzy_time(), 12.0);
    }

    #[test]
    fn stacking_and_stats() {
        let b = with(&[(BoonId::PielDeJade, Rarity::Comun), (BoonId::PielDeJade, Rarity::Rara), (BoonId::DobleSalto, Rarity::Comun)]);
        let m = b.stat_mods(1);
        assert_eq!(m.max_hp_add, 2 + 3);
        assert_eq!(m.air_jumps, 1);
        let b = with(&[(BoonId::CorazonDeJaguar, Rarity::Epica)]);
        assert_eq!(b.stat_mods(1).max_hp_add, -1);
        assert!((b.stat_mods(1).crit - 0.2).abs() < 1e-6);
    }

    #[test]
    fn old_skills_are_granted_by_boons() {
        let b = with(&[(BoonId::SerpienteDeFuego, Rarity::Comun), (BoonId::Renacer, Rarity::Comun)]);
        assert!(b.grants(Ability::SerpienteFuego));
        assert!(b.grants(Ability::Renacer));
        assert!(!b.grants(Ability::Torbellino));
    }

    #[test]
    fn feather_upgrades_a_blessing_rarity() {
        let mut b = with(&[(BoonId::Granizo, Rarity::Comun), (BoonId::EspejoHumeante, Rarity::Epica)]);
        let mut r = Rng::new(1);
        let up = b.upgrade_random(&mut r).expect("hay algo que mejorar");
        assert_eq!(up.id, BoonId::Granizo, "los pactos no se mejoran");
        assert_eq!(up.rarity, Rarity::Rara);
        assert_eq!(b.val(BoonId::Granizo), 2);
        assert!(Build::default().upgrade_random(&mut r).is_none());
    }

    #[test]
    fn deeper_levels_roll_rarer() {
        let count = |depth: u8| {
            let mut r = Rng::new(77);
            (0..4000).filter(|_| roll_rarity(&mut r, depth) >= Rarity::Epica).count()
        };
        assert!(count(9) > count(1));
    }

    #[test]
    fn dominant_god() {
        let b = with(&[(BoonId::Granizo, Rarity::Comun), (BoonId::Diluvio, Rarity::Comun), (BoonId::PielDeJade, Rarity::Comun)]);
        assert_eq!(b.dominant_god(), Some(God::Tlaloc));
        assert_eq!(Build::default().dominant_god(), None);
    }
}
