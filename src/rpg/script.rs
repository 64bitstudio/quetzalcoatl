//! Motor de guion (ticket 048, H6 / HU-6 / HU-7 / D6 de `docs/definiciones/rpg-cenital.md`).
//!
//! El guion vive en `assets/historia/*.ron` (incluido en el binario):
//!
//! - **`actores.ron`:** quién habla. Cada actor tiene id, nombre, color y, si aparece en los mapas, su letra.
//! - **Diálogos:** el resto de los archivos (`tamoanchan.ron`, y los actos después).
//!   - **Diálogo:** id, actor, condiciones para abrirse y una lista de nodos. El primero es el de inicio.
//!   - **Nodo:** líneas de texto, opcionalmente opciones, efectos y el nodo que sigue.
//!   - **Opción:** texto, condiciones para mostrarse, efectos, el nodo al que lleva y si el actor "lo recordará".
//!
//! Reglas:
//!
//! - **Elegir diálogo (`pick`):** se abre el primer diálogo **no visto** del actor cuyas condiciones se cumplen. Si
//!   no queda ninguno nuevo, se repite el último disponible.
//! - **Cuándo se aplican los efectos:** los de un nodo, al terminar sus líneas; los de una opción, al elegirla.
//! - **Banderas:** las decisiones y el avance de la historia viven en un `BTreeMap<String, i32>` que se guarda
//!   (`Partida::banderas`).
//! - **Validador:** la prueba `the_whole_script_is_valid` recorre todo el guion. Comprueba que:
//!   - toda referencia existe (actor, nodo, diálogo visto, objeto, compañero);
//!   - toda bandera que se lee se escribe en algún lado;
//!   - todo nodo es alcanzable;
//!   - todo texto tiene sus caracteres en la fuente.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct Actor {
    pub id: String,
    pub nombre: String,
    pub color: u32,
    /// Letra del actor en los mapas (`c`, `x`, `e`, `m`), si aparece en alguno.
    #[serde(default)]
    pub letra: Option<char>,
}

/// Condiciones de un diálogo o de una opción.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Cond {
    /// La bandera vale al menos `n`.
    Bandera(String, i32),
    /// La bandera vale exactamente `n` (0 si no existe).
    Igual(String, i32),
    /// La bandera no existe o vale 0.
    SinBandera(String),
    /// El diálogo ya se vio.
    Visto(String),
    NoVisto(String),
    /// Visitas a mazmorras en total.
    Visitas(u32),
    Muertes(u32),
    /// Nivel del Mictlán más profundo superado.
    Profundidad(u8),
    /// Veces que se venció a Mictlantecuhtli (hoy 0 o 1).
    Victorias(u32),
    /// Ese compañero va en el grupo.
    Activo(String),
    /// Ese nivel del Mictlán ya se superó (ticket 050).
    Superado(u8),
    /// El héroe está en esa zona.
    EnZona(String),
    /// Lleva al menos `n` piezas del objeto.
    Tiene(String, u32),
    /// La misión va en ese paso.
    Mision(String, String),
    MisionHecha(String),
    /// La misión no se ha abierto.
    SinMision(String),
    /// Tiene al menos ese cacao.
    Cacao(u32),
    /// Está en esa zona y no queda ningún enemigo vivo (ticket 052).
    ZonaLimpia(String),
}

/// Efectos de un nodo o de una opción.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Efecto {
    /// Pone la bandera en `n`.
    Pon(String, i32),
    /// Suma `n` a la bandera.
    Suma(String, i32),
    /// Da `n` piezas del objeto (`assets/datos/objetos.ron`).
    Da(String, u32),
    /// Da (o quita, si es negativo) cacao.
    Cacao(i32),
    /// Recluta al compañero (`xolotl`, `cihuacoatl`, `aguila`, `mictecacihuatl`).
    Recluta(String),
    /// Corre la escena (`assets/historia/escenas.ron`, ticket 049).
    Escena(String),
    /// Abre la misión (`assets/historia/misiones.ron`, ticket 050).
    Mision(String),
    /// Da experiencia (al héroe y, como siempre, al grupo).
    Xp(u32),
    /// Quita `n` piezas del objeto (entregas).
    Quita(String, u32),
    /// Decide el final con la regla de `endings.rs` y lo deja en la bandera `final` (1, 2 o 3; ticket 053).
    Final,
    /// Abre la tienda: `tianguis` o `artesano` (ticket 055).
    Tienda(String),
    /// Entra a la mazmorra del día de hoy (ticket 057).
    Tonalli,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Opcion {
    pub texto: String,
    #[serde(default)]
    pub si: Vec<Cond>,
    #[serde(default)]
    pub efectos: Vec<Efecto>,
    /// Nodo al que lleva; sin él, la conversación termina.
    #[serde(default)]
    pub va: Option<String>,
    /// Muestra "<actor> recordará esto." al elegirla.
    #[serde(default)]
    pub recuerda: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Nodo {
    #[serde(default)]
    pub id: String,
    /// Quién dice este nodo, si no es el actor del diálogo.
    #[serde(default)]
    pub actor: Option<String>,
    pub lineas: Vec<String>,
    #[serde(default)]
    pub opciones: Vec<Opcion>,
    #[serde(default)]
    pub efectos: Vec<Efecto>,
    #[serde(default)]
    pub sigue: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Dialogo {
    pub id: String,
    pub actor: String,
    #[serde(default)]
    pub si: Vec<Cond>,
    pub nodos: Vec<Nodo>,
}

#[derive(Clone, Debug, Deserialize)]
struct Actores {
    actores: Vec<Actor>,
}

#[derive(Clone, Debug, Deserialize)]
struct Archivo {
    dialogos: Vec<Dialogo>,
}

/// Todo el guion cargado.
pub struct Script {
    pub actores: Vec<Actor>,
    pub dialogos: Vec<Dialogo>,
}

/// Archivos de diálogos, en orden de prioridad.
pub const FILES: [(&str, &str); 6] = [
    ("tamoanchan.ron", include_str!("../../assets/historia/tamoanchan.ron")),
    ("acto1.ron", include_str!("../../assets/historia/acto1.ron")),
    ("acto2.ron", include_str!("../../assets/historia/acto2.ron")),
    ("acto3.ron", include_str!("../../assets/historia/acto3.ron")),
    ("secundarias.ron", include_str!("../../assets/historia/secundarias.ron")),
    ("aldea.ron", include_str!("../../assets/historia/aldea.ron")),
];

/// Banderas que escribe el código del juego (no el guion), con quién las escribe. El validador las acepta como
/// escritas.
#[cfg(test)]
pub const ENGINE_FLAGS: [(&str, &str); 4] = [
    ("final", "world.rs: el efecto `Final` aplica la regla de endings.rs"),
    ("semilla", "delve.rs: semilla de las mazmorras"),
    ("codices_hallados", "delve.rs: Códices encontrados en cofres y salas de reto"),
    ("habitantes", "las escenas finales del acto 3 (053) y la aldea (055): habitantes de Tamoanchan"),
];

pub fn script() -> &'static Script {
    static S: OnceLock<Script> = OnceLock::new();
    S.get_or_init(|| {
        let a: Actores = ron::from_str(include_str!("../../assets/historia/actores.ron")).expect("assets/historia/actores.ron");
        let mut dialogos = Vec::new();
        for (name, text) in FILES {
            let f: Archivo = ron::from_str(text).unwrap_or_else(|e| panic!("assets/historia/{name}: {e}"));
            dialogos.extend(f.dialogos);
        }
        Script { actores: a.actores, dialogos }
    })
}

pub fn actor(id: &str) -> Option<&'static Actor> {
    script().actores.iter().find(|a| a.id == id)
}

/// Actor que representa una letra del mapa.
pub fn actor_of_letter(k: u8) -> Option<&'static Actor> {
    script().actores.iter().find(|a| a.letra == Some(k as char))
}

/// Lo que el guion puede consultar del juego.
pub struct Facts<'a> {
    pub flags: &'a BTreeMap<String, i32>,
    pub seen: &'a dyn Fn(&str) -> bool,
    pub visits: u32,
    pub deaths: u32,
    pub depth: u8,
    pub victories: u32,
    /// Ids de los compañeros activos.
    pub active: Vec<&'static str>,
    /// Niveles del Mictlán superados.
    pub cleared: Vec<u8>,
    pub zone: &'a str,
    /// Piezas que lleva de un objeto.
    pub items: &'a dyn Fn(&str) -> u32,
    /// Estado de las misiones abiertas.
    pub quests: &'a BTreeMap<String, super::quests::QuestState>,
    pub cacao: u32,
    /// Enemigos vivos en la zona actual.
    pub foes_alive: usize,
}

impl Cond {
    pub fn ok(&self, f: &Facts) -> bool {
        let flag = |k: &str| *f.flags.get(k).unwrap_or(&0);
        match self {
            Cond::Bandera(k, n) => flag(k) >= *n,
            Cond::Igual(k, n) => flag(k) == *n,
            Cond::SinBandera(k) => flag(k) == 0,
            Cond::Visto(d) => (f.seen)(d),
            Cond::NoVisto(d) => !(f.seen)(d),
            Cond::Visitas(n) => f.visits >= *n,
            Cond::Muertes(n) => f.deaths >= *n,
            Cond::Profundidad(n) => f.depth >= *n,
            Cond::Victorias(n) => f.victories >= *n,
            Cond::Activo(a) => f.active.contains(&a.as_str()),
            Cond::Superado(n) => f.cleared.contains(n),
            Cond::EnZona(z) => f.zone == z,
            Cond::Tiene(id, n) => (f.items)(id) >= *n,
            Cond::Mision(q, p) => f.quests.get(q).is_some_and(|s| !s.terminada && &s.paso == p),
            Cond::MisionHecha(q) => f.quests.get(q).is_some_and(|s| s.terminada),
            Cond::SinMision(q) => !f.quests.contains_key(q),
            Cond::Cacao(n) => f.cacao >= *n,
            Cond::ZonaLimpia(z) => f.zone == z && f.foes_alive == 0,
        }
    }
}

fn all_ok(cs: &[Cond], f: &Facts) -> bool {
    cs.iter().all(|c| c.ok(f))
}

/// Primer diálogo nuevo del actor; si no hay, repite el último disponible. Devuelve (índice, ¿es nuevo?).
pub fn pick(actor: &str, f: &Facts) -> Option<(usize, bool)> {
    let s = script();
    let avail = || s.dialogos.iter().enumerate().filter(move |(_, d)| d.actor == actor && all_ok(&d.si, f));
    if let Some((i, _)) = avail().find(|(_, d)| !(f.seen)(&d.id)) {
        return Some((i, true));
    }
    avail().next_back().map(|(i, _)| (i, false))
}

pub fn has_new(actor: &str, f: &Facts) -> bool {
    matches!(pick(actor, f), Some((_, true)))
}

/// Una conversación en curso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conv {
    pub dialog: usize,
    pub node: usize,
    pub line: usize,
    /// Opción marcada (entre las visibles).
    pub cursor: usize,
}

/// Resultado de avanzar: efectos a aplicar, si terminó y si hay que avisar que se recordará.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    pub effects: Vec<Efecto>,
    pub done: bool,
    pub remember: bool,
}

impl Conv {
    pub fn new(dialog: usize) -> Conv {
        Conv { dialog, node: 0, line: 0, cursor: 0 }
    }

    pub fn dialogo(&self) -> &'static Dialogo {
        &script().dialogos[self.dialog]
    }

    pub fn nodo(&self) -> &'static Nodo {
        &self.dialogo().nodos[self.node]
    }

    /// Actor que dice la línea actual.
    pub fn speaker(&self) -> &'static str {
        self.nodo().actor.as_deref().unwrap_or(&self.dialogo().actor)
    }

    pub fn text(&self) -> &'static str {
        &self.nodo().lineas[self.line]
    }

    /// Opciones visibles del nodo (índice real, opción).
    pub fn options(&self, f: &Facts) -> Vec<(usize, &'static Opcion)> {
        self.nodo().opciones.iter().enumerate().filter(|(_, o)| all_ok(&o.si, f)).collect()
    }

    /// ¿Se están mostrando opciones? (en la última línea de un nodo con opciones visibles)
    pub fn choosing(&self, f: &Facts) -> bool {
        self.line + 1 >= self.nodo().lineas.len() && !self.options(f).is_empty()
    }

    pub fn move_cursor(&mut self, d: i32, f: &Facts) {
        let n = self.options(f).len() as i32;
        if n > 0 {
            self.cursor = (self.cursor as i32 + d).rem_euclid(n) as usize;
        }
    }

    fn goto(&mut self, id: &str) -> bool {
        match self.dialogo().nodos.iter().position(|n| n.id == id) {
            Some(i) => {
                *self = Conv { node: i, line: 0, cursor: 0, ..*self };
                true
            }
            None => false,
        }
    }

    /// Avanza una línea, o elige la opción marcada.
    pub fn advance(&mut self, f: &Facts) -> Step {
        let node = self.nodo();
        if self.line + 1 < node.lineas.len() {
            self.line += 1;
            return Step::default();
        }
        let mut step = Step { effects: node.efectos.clone(), ..Default::default() };
        let opts = self.options(f);
        let next = if let Some((_, o)) = opts.get(self.cursor.min(opts.len().saturating_sub(1))).filter(|_| !opts.is_empty()) {
            step.effects.extend(o.efectos.iter().cloned());
            step.remember = o.recuerda;
            o.va.clone()
        } else {
            node.sigue.clone()
        };
        step.done = match next {
            Some(id) => !self.goto(&id),
            None => true,
        };
        step
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn facts<'a>(flags: &'a BTreeMap<String, i32>, seen: &'a dyn Fn(&str) -> bool) -> Facts<'a> {
        static NO_ITEMS: fn(&str) -> u32 = |_| 0;
        static NO_QUESTS: std::sync::OnceLock<BTreeMap<String, super::super::quests::QuestState>> = std::sync::OnceLock::new();
        Facts { flags, seen, visits: 0, deaths: 0, depth: 0, victories: 0, active: vec![], cleared: vec![], zone: "tamoanchan", items: &NO_ITEMS, quests: NO_QUESTS.get_or_init(BTreeMap::new), cacao: 0, foes_alive: 0 }
    }

    /// Banderas que alguien escribe: efectos de diálogos, escenas y misiones, y las del código (`ENGINE_FLAGS`).
    pub(crate) fn written_flags() -> BTreeSet<&'static str> {
        let quest_fx = super::super::quests::misiones().iter().flat_map(|m| m.recompensa.iter().chain(m.pasos.iter().flat_map(|p| p.salidas.iter().flat_map(|s| s.efectos.iter()))));
        let scene_fx = super::super::scene::escenas().iter().flat_map(|e| e.comandos.iter()).flat_map(|c| match c {
            super::super::scene::Cmd::Efectos(es) => es.iter().collect::<Vec<_>>(),
            _ => vec![],
        });
        script().dialogos.iter().flat_map(effects_of).chain(quest_fx).chain(scene_fx).filter_map(|e| match e {
            Efecto::Pon(k, _) | Efecto::Suma(k, _) => Some(k.as_str()),
            _ => None,
        }).chain(ENGINE_FLAGS.iter().map(|(k, _)| *k)).collect()
    }

    pub(crate) fn item_exists(id: &str) -> bool {
        super::super::inventory::name_of(id).is_some()
    }

    pub(crate) fn zone_exists(z: &str) -> bool {
        z == "mictlan" || super::super::zone::ZONAS.iter().any(|(id, _)| *id == z)
    }

    fn conds_of(d: &Dialogo) -> Vec<&Cond> {
        d.si.iter().chain(d.nodos.iter().flat_map(|n| n.opciones.iter().flat_map(|o| o.si.iter()))).collect()
    }

    fn effects_of(d: &Dialogo) -> Vec<&Efecto> {
        d.nodos.iter().flat_map(|n| n.efectos.iter().chain(n.opciones.iter().flat_map(|o| o.efectos.iter()))).collect()
    }

    fn texts_of(d: &Dialogo) -> Vec<&str> {
        d.nodos.iter().flat_map(|n| n.lineas.iter().map(|s| s.as_str()).chain(n.opciones.iter().map(|o| o.texto.as_str()))).collect()
    }

    #[test]
    fn the_whole_script_is_valid() {
        let s = script();
        // actores: ids y letras únicas, nombres con glifos
        let mut ids = BTreeSet::new();
        for a in &s.actores {
            assert!(ids.insert(a.id.as_str()), "actor repetido {}", a.id);
            assert!(a.nombre.chars().all(crate::font::has_glyph), "actor {}: nombre sin glifo", a.id);
        }
        let written = written_flags();
        // las condiciones de presencia de los mapas leen banderas que alguien escribe
        for (z, _) in super::super::zone::ZONAS {
            let zone = super::super::zone::load(z).unwrap();
            for (l, conds) in &zone.presence {
                for c in conds {
                    if let Cond::Bandera(k, _) | Cond::Igual(k, _) | Cond::SinBandera(k) = c {
                        assert!(written.contains(k.as_str()), "{z}: presencia {}: nadie escribe la bandera {k}", *l as char);
                    }
                }
            }
        }
        let mut dids = BTreeSet::new();
        for d in &s.dialogos {
            assert!(dids.insert(d.id.as_str()), "diálogo repetido {}", d.id);
            assert!(actor(&d.actor).is_some(), "{}: actor {} no existe", d.id, d.actor);
            assert!(!d.nodos.is_empty(), "{}: sin nodos", d.id);
            // nodos: ids únicos, referencias que existen, líneas no vacías
            let nid = |id: &str| d.nodos.iter().position(|n| n.id == id);
            for (i, n) in d.nodos.iter().enumerate() {
                assert!(n.id.is_empty() || d.nodos[..i].iter().all(|o| o.id != n.id), "{}: nodo repetido {}", d.id, n.id);
                assert!(!n.lineas.is_empty() && n.lineas.iter().all(|l| !l.trim().is_empty()), "{}: nodo {i} sin texto", d.id);
                if let Some(a) = &n.actor {
                    assert!(actor(a).is_some(), "{}: actor {a} no existe", d.id);
                }
                for r in n.sigue.iter().chain(n.opciones.iter().filter_map(|o| o.va.as_ref())) {
                    assert!(nid(r).is_some(), "{}: el nodo {r} no existe", d.id);
                }
            }
            // todo nodo alcanzable desde el primero
            let mut reach = vec![false; d.nodos.len()];
            let mut stack = vec![0usize];
            while let Some(i) = stack.pop() {
                if std::mem::replace(&mut reach[i], true) {
                    continue;
                }
                let n = &d.nodos[i];
                stack.extend(n.sigue.iter().chain(n.opciones.iter().filter_map(|o| o.va.as_ref())).filter_map(|r| nid(r)));
            }
            for (i, r) in reach.iter().enumerate() {
                assert!(r, "{}: el nodo {i} ({}) no se alcanza", d.id, d.nodos[i].id);
            }
            // condiciones: banderas que alguien escribe, diálogos y compañeros que existen
            for c in conds_of(d) {
                match c {
                    Cond::Bandera(k, _) | Cond::Igual(k, _) | Cond::SinBandera(k) => assert!(written.contains(k.as_str()), "{}: nadie escribe la bandera {k}", d.id),
                    Cond::Visto(v) | Cond::NoVisto(v) => assert!(s.dialogos.iter().any(|o| &o.id == v), "{}: el diálogo {v} no existe", d.id),
                    Cond::Activo(a) => assert!(super::super::party::AllyKind::from_id(a).is_some(), "{}: compañero {a} no existe", d.id),
                    Cond::Mision(q, p) => assert!(super::super::quests::find(q).is_some_and(|m| m.pasos.iter().any(|x| &x.id == p)), "{}: misión {q} o paso {p} no existe", d.id),
                    Cond::MisionHecha(q) | Cond::SinMision(q) => assert!(super::super::quests::find(q).is_some(), "{}: misión {q} no existe", d.id),
                    Cond::Tiene(id, _) => assert!(item_exists(id), "{}: objeto {id} no existe", d.id),
                    Cond::Superado(n) => assert!((1..=9).contains(n), "{}: nivel {n}", d.id),
                    Cond::EnZona(z) | Cond::ZonaLimpia(z) => assert!(zone_exists(z), "{}: zona {z} no existe", d.id),
                    _ => {}
                }
            }
            // efectos: objetos y compañeros que existen
            for e in effects_of(d) {
                match e {
                    Efecto::Da(id, n) => assert!(*n > 0 && (super::super::inventory::equip_def(id).is_some() || super::super::inventory::consum_def(id).is_some()), "{}: objeto {id} no existe", d.id),
                    Efecto::Recluta(a) => assert!(super::super::party::AllyKind::from_id(a).is_some(), "{}: compañero {a} no existe", d.id),
                    Efecto::Escena(e) => assert!(super::super::scene::find(e).is_some(), "{}: la escena {e} no existe", d.id),
                    Efecto::Mision(q) => assert!(super::super::quests::find(q).is_some(), "{}: misión {q} no existe", d.id),
                    Efecto::Tienda(t) => assert!(t == "tianguis" || t == "artesano", "{}: tienda {t}", d.id),
                    Efecto::Quita(id, _) => assert!(item_exists(id), "{}: objeto {id} no existe", d.id),
                    _ => {}
                }
            }
            // glifos
            for t in texts_of(d) {
                if let Some(c) = t.chars().find(|c| !crate::font::has_glyph(*c)) {
                    panic!("{}: el carácter {c:?} no está en la fuente ({t})", d.id);
                }
            }
        }
    }

    #[test]
    fn choosing_an_option_sets_its_flag_and_a_later_condition_reads_it() {
        // el diálogo de prueba es el trato con Mictlantecuhtli de Tamoanchan (c08) y lo que dice Xólotl después
        let s = script();
        let c08 = s.dialogos.iter().position(|d| d.id == "c08").expect("c08");
        let mut flags = BTreeMap::new();
        let seen_all_but_new = |id: &str| id != "c08" && id != "x06" && id != "x07";
        let f = facts(&flags, &seen_all_but_new);
        let mut conv = Conv::new(c08);
        // avanzar hasta las opciones
        while !conv.choosing(&f) {
            assert!(!conv.advance(&f).done);
        }
        let opts = conv.options(&f);
        assert_eq!(opts.len(), 2);
        // elegir la segunda: arrebatar los huesos
        conv.move_cursor(1, &f);
        let mut effects = Vec::new();
        let mut remembered = false;
        loop {
            let st = conv.advance(&f);
            effects.extend(st.effects);
            remembered |= st.remember;
            if st.done {
                break;
            }
        }
        assert!(remembered, "Cihuacóatl recordará esto");
        for e in effects {
            if let Efecto::Pon(k, v) = e {
                flags.insert(k, v);
            }
        }
        assert_eq!(flags.get("trato_mictlan"), Some(&2));
        let f = facts(&flags, &seen_all_but_new);
        let (i, new) = pick("xolotl", &f).unwrap();
        assert!(new);
        assert_eq!(s.dialogos[i].id, "x07", "Xólotl comenta la decisión de arrebatar");
    }

    #[test]
    fn the_first_unseen_dialog_opens_and_then_the_last_repeats() {
        let flags = BTreeMap::new();
        let none = |_: &str| false;
        let (i, new) = pick("cihuacoatl", &facts(&flags, &none)).unwrap();
        assert_eq!((script().dialogos[i].id.as_str(), new), ("c01", true));
        let seen = |id: &str| id == "c01";
        assert_ne!(script().dialogos[pick("cihuacoatl", &facts(&flags, &seen)).unwrap().0].id, "c01");
        let all = |_: &str| true;
        let (i, new) = pick("ehecatl", &facts(&flags, &all)).unwrap();
        assert!(!new && script().dialogos[i].actor == "ehecatl");
        assert!(pick("macehualtin", &facts(&flags, &none)).is_none(), "sin habitantes no hablan");
    }

    #[test]
    fn the_tamoanchan_dialogs_were_migrated() {
        // los 19 diálogos del ticket 007 siguen ahí, con su actor
        for (id, actor) in [("c01", "cihuacoatl"), ("c07", "cihuacoatl"), ("x01", "xolotl"), ("x05", "xolotl"), ("e01", "ehecatl"), ("e04", "ehecatl"), ("m01", "macehualtin"), ("m03", "macehualtin")] {
            let d = script().dialogos.iter().find(|d| d.id == id).unwrap_or_else(|| panic!("falta {id}"));
            assert_eq!(d.actor, actor);
        }
        let old = script().dialogos.iter().filter(|d| d.id.len() == 3 && d.id[1..].parse::<u32>().is_ok()).count();
        assert!(old >= 19);
    }
}
