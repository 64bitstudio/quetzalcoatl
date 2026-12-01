//! Misiones y diario (ticket 050, H6 / HU-8 / D6 de `docs/definiciones/rpg-cenital.md`).
//!
//! Las misiones son máquinas de estados en datos (`assets/historia/misiones.ron`).
//!
//! - **Misión:** nombre, quién la da, dónde, si es secundaria, sus pasos y la recompensa.
//! - **Paso:** el objetivo que sale en el diario y sus **salidas**. Cada salida tiene:
//!   - condiciones (las del guion);
//!   - el paso al que lleva; sin él, la misión se cumple;
//!   - una rama opcional;
//!   - sus efectos.
//!
//! La primera salida cuyas condiciones se cumplen es la que se toma. Si tiene **rama**, queda registrada y las otras
//! salidas de ese paso se cierran: la misión ya está en otro paso, o terminada.
//!
//! Se abren con el efecto del guion `Mision(id)`. Avanzan solas en cuanto se cumplen las condiciones (`advance`, pura).
//! El estado de cada una (paso, rama, terminada) se guarda en `Partida::misiones`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::script::{Cond, Efecto, Facts};

#[derive(Clone, Debug, Deserialize)]
pub struct Salida {
    #[serde(default)]
    pub si: Vec<Cond>,
    /// Paso al que lleva; sin él, la misión se cumple.
    #[serde(default)]
    pub va: Option<String>,
    /// Rama que se toma (las otras salidas del paso se cierran).
    #[serde(default)]
    pub rama: Option<String>,
    #[serde(default)]
    pub efectos: Vec<Efecto>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Paso {
    pub id: String,
    /// Lo que dice el diario.
    pub objetivo: String,
    /// A quién hay que ir a ver (actor): el rastreador da su rumbo y distancia, y el piloto va hacia él (074).
    #[serde(default)]
    pub hacia: Option<String>,
    pub salidas: Vec<Salida>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Mision {
    pub id: String,
    pub nombre: String,
    /// Actor que la da.
    pub dada_por: String,
    /// Dónde se dio (para el diario).
    pub lugar: String,
    #[serde(default)]
    pub secundaria: bool,
    pub pasos: Vec<Paso>,
    /// Recompensa al cumplirla (además de los efectos de la salida final).
    #[serde(default)]
    pub recompensa: Vec<Efecto>,
}

#[derive(Deserialize)]
struct Archivo {
    misiones: Vec<Mision>,
}

pub fn misiones() -> &'static [Mision] {
    static M: OnceLock<Vec<Mision>> = OnceLock::new();
    M.get_or_init(|| ron::from_str::<Archivo>(include_str!("../../assets/historia/misiones.ron")).expect("assets/historia/misiones.ron").misiones)
}

pub fn find(id: &str) -> Option<&'static Mision> {
    misiones().iter().find(|m| m.id == id)
}

/// Estado guardado de una misión abierta.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuestState {
    pub paso: String,
    pub rama: Option<String>,
    pub terminada: bool,
}

/// Estado inicial de una misión (en su primer paso).
pub fn open(id: &str) -> Option<QuestState> {
    find(id).map(|m| QuestState { paso: m.pasos[0].id.clone(), rama: None, terminada: false })
}

/// Lo que pasó al avanzar una misión.
#[derive(Clone, Debug, PartialEq)]
pub enum QuestEvent {
    /// Pasó a otro paso: (misión, nuevo objetivo).
    Paso(String, String),
    /// Se cumplió: (misión, nombre, rama).
    Cumplida(String, String, Option<String>),
}

/// Revisa las misiones abiertas y avanza las que cumplen una salida. Devuelve los nuevos estados, los efectos a
/// aplicar y lo que pasó (una salida por misión y por llamada).
pub fn advance(f: &Facts) -> (Vec<(String, QuestState)>, Vec<Efecto>, Vec<QuestEvent>) {
    let (mut changes, mut effects, mut events) = (Vec::new(), Vec::new(), Vec::new());
    for (id, st) in f.quests.iter().filter(|(_, s)| !s.terminada) {
        let Some(m) = find(id) else { continue };
        let Some(step) = m.pasos.iter().find(|p| p.id == st.paso) else { continue };
        let Some(out) = step.salidas.iter().find(|s| s.si.iter().all(|c| c.ok(f))) else { continue };
        let mut new = st.clone();
        if out.rama.is_some() {
            new.rama = out.rama.clone();
        }
        effects.extend(out.efectos.iter().cloned());
        match &out.va {
            Some(next) => {
                new.paso = next.clone();
                let obj = m.pasos.iter().find(|p| &p.id == next).map(|p| p.objetivo.clone()).unwrap_or_default();
                events.push(QuestEvent::Paso(id.clone(), obj));
            }
            None => {
                new.terminada = true;
                effects.extend(m.recompensa.iter().cloned());
                events.push(QuestEvent::Cumplida(id.clone(), m.nombre.clone(), new.rama.clone()));
            }
        }
        changes.push((id.clone(), new));
    }
    (changes, effects, events)
}

/// Una entrada del diario.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub nombre: String,
    /// Quién la dio y dónde.
    pub origen: String,
    /// Objetivo actual (si sigue abierta).
    pub objetivo: Option<String>,
    pub rama: Option<String>,
    pub secundaria: bool,
    /// Actor al que lleva el paso actual (074).
    pub hacia: Option<String>,
}

/// El diario: primero las abiertas (en el orden de los datos), luego las cumplidas.
pub fn journal(states: &BTreeMap<String, QuestState>) -> Vec<Entry> {
    let entry = |m: &Mision, s: &QuestState| Entry {
        nombre: m.nombre.clone(),
        origen: format!("{} · {}", super::script::actor(&m.dada_por).map(|a| a.nombre.as_str()).unwrap_or(""), m.lugar),
        objetivo: (!s.terminada).then(|| m.pasos.iter().find(|p| p.id == s.paso).map(|p| p.objetivo.clone()).unwrap_or_default()),
        rama: s.rama.clone(),
        secundaria: m.secundaria,
        hacia: (!s.terminada).then(|| m.pasos.iter().find(|p| p.id == s.paso).and_then(|p| p.hacia.clone())).flatten(),
    };
    let open = misiones().iter().filter_map(|m| states.get(&m.id).filter(|s| !s.terminada).map(|s| entry(m, s)));
    let done = misiones().iter().filter_map(|m| states.get(&m.id).filter(|s| s.terminada).map(|s| entry(m, s)));
    open.chain(done).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn facts<'a>(flags: &'a BTreeMap<String, i32>, quests: &'a BTreeMap<String, QuestState>, cleared: Vec<u8>, items: &'a dyn Fn(&str) -> u32) -> Facts<'a> {
        static NONE: fn(&str) -> bool = |_| false;
        Facts { flags, seen: &NONE, visits: 0, deaths: 0, depth: 0, victories: 0, active: vec![], cleared, zone: "tamoanchan", items, quests, cacao: 0, foes_alive: 0 }
    }

    #[test]
    fn every_quest_is_valid() {
        let mut ids = BTreeSet::new();
        for m in misiones() {
            assert!(ids.insert(m.id.as_str()), "misión repetida {}", m.id);
            assert!(super::super::script::actor(&m.dada_por).is_some(), "{}: actor {} no existe", m.id, m.dada_por);
            assert!(!m.pasos.is_empty(), "{}: sin pasos", m.id);
            let pid = |id: &str| m.pasos.iter().position(|p| p.id == id);
            // pasos únicos, salidas a pasos que existen, alguna salida que la cumple
            let mut pids = BTreeSet::new();
            for p in &m.pasos {
                assert!(pids.insert(p.id.as_str()), "{}: paso repetido {}", m.id, p.id);
                assert!(!p.salidas.is_empty(), "{}: el paso {} no tiene salidas", m.id, p.id);
                for s in &p.salidas {
                    if let Some(v) = &s.va {
                        assert!(pid(v).is_some(), "{}: el paso {v} no existe", m.id);
                    }
                }
            }
            assert!(m.pasos.iter().any(|p| p.salidas.iter().any(|s| s.va.is_none())), "{}: nunca se cumple", m.id);
            // todo paso alcanzable desde el primero
            let mut reach = vec![false; m.pasos.len()];
            let mut stack = vec![0usize];
            while let Some(i) = stack.pop() {
                if std::mem::replace(&mut reach[i], true) {
                    continue;
                }
                stack.extend(m.pasos[i].salidas.iter().filter_map(|s| s.va.as_deref()).filter_map(pid));
            }
            assert!(reach.iter().all(|r| *r), "{}: hay pasos que no se alcanzan", m.id);
            // condiciones y efectos: banderas que alguien escribe, objetos y misiones que existen
            let written = super::super::script::tests::written_flags();
            for p in &m.pasos {
                for s in &p.salidas {
                    for c in &s.si {
                        match c {
                            Cond::Bandera(k, _) | Cond::Igual(k, _) | Cond::SinBandera(k) => assert!(written.contains(k.as_str()), "{}: nadie escribe la bandera {k}", m.id),
                            Cond::Tiene(id, _) => assert!(super::super::script::tests::item_exists(id), "{}: objeto {id}", m.id),
                            Cond::EnZona(z) | Cond::ZonaLimpia(z) => assert!(super::super::script::tests::zone_exists(z), "{}: zona {z}", m.id),
                            Cond::Mision(q, _) | Cond::MisionHecha(q) | Cond::SinMision(q) => assert!(find(q).is_some(), "{}: misión {q}", m.id),
                            _ => {}
                        }
                    }
                }
            }
            for e in m.recompensa.iter().chain(m.pasos.iter().flat_map(|p| p.salidas.iter().flat_map(|s| s.efectos.iter()))) {
                match e {
                    Efecto::Da(id, _) | Efecto::Quita(id, _) => assert!(super::super::script::tests::item_exists(id), "{}: objeto {id} no existe", m.id),
                    Efecto::Mision(q) => assert!(find(q).is_some(), "{}: misión {q}", m.id),
                    Efecto::Escena(e) => assert!(super::super::scene::find(e).is_some(), "{}: escena {e}", m.id),
                    Efecto::Recluta(a) => assert!(super::super::party::AllyKind::from_id(a).is_some(), "{}: compañero {a}", m.id),
                    _ => {}
                }
            }
            // la misión se abre en algún lado (diálogo, escena u otra misión)
            let me = Efecto::Mision(m.id.clone());
            let by_dialog = super::super::script::script().dialogos.iter().any(|d| d.nodos.iter().any(|n| n.efectos.iter().chain(n.opciones.iter().flat_map(|o| o.efectos.iter())).any(|e| e == &me)));
            let by_scene = super::super::scene::escenas().iter().any(|e| e.comandos.iter().any(|c| matches!(c, super::super::scene::Cmd::Efectos(es) if es.contains(&me))));
            let by_quest = misiones().iter().any(|q| q.recompensa.contains(&me) || q.pasos.iter().any(|p| p.salidas.iter().any(|s| s.efectos.contains(&me))));
            let opened = by_dialog || by_scene || by_quest;
            assert!(opened, "{}: nadie la abre", m.id);
            // textos con glifos
            for t in std::iter::once(&m.nombre).chain(std::iter::once(&m.lugar)).chain(m.pasos.iter().map(|p| &p.objetivo)).chain(m.pasos.iter().flat_map(|p| p.salidas.iter().filter_map(|s| s.rama.as_ref()))) {
                if let Some(c) = t.chars().find(|c| !crate::font::has_glyph(*c)) {
                    panic!("{}: el carácter {c:?} no está en la fuente ({t})", m.id);
                }
            }
        }
    }

    #[test]
    fn the_branched_quest_closes_the_branch_not_taken() {
        // la fundación (067): Tenoch recibe a Quetzalcóatl como dios (rama 1) o como testigo (rama 2)
        let mut quests = BTreeMap::new();
        quests.insert("fundacion".to_string(), open("fundacion").unwrap());
        let mut flags = BTreeMap::new();
        let none = |_: &str| 0;
        // sin hablar con Tenoch, nada cambia
        let (ch, _, _) = advance(&facts(&flags, &quests, vec![], &none));
        assert!(ch.is_empty());
        // se queda como testigo (rama 2): pasa a "recorrer" por esa rama
        flags.insert("tenoch_trato".into(), 2);
        let (ch, _, ev) = advance(&facts(&flags, &quests, vec![], &none));
        let st = &ch[0].1;
        assert_eq!(st.paso, "recorrer");
        assert_eq!(st.rama.as_deref(), Some("testigo"));
        assert!(matches!(&ev[0], QuestEvent::Paso(_, o) if o.contains("Tenoch")));
        quests.insert(ch[0].0.clone(), st.clone());
        // la otra rama quedó cerrada: aunque ahora se cumpla su condición, la misión sigue por la elegida
        flags.insert("tenoch_trato".into(), 1);
        let (ch, fx, _) = advance(&facts(&flags, &quests, vec![], &none));
        assert!(ch.is_empty() && fx.is_empty());
        assert_eq!(quests["fundacion"].rama.as_deref(), Some("testigo"));
    }

    #[test]
    fn the_journal_shows_the_current_objective_and_where_it_was_given() {
        let mut quests = BTreeMap::new();
        quests.insert("fundacion".to_string(), open("fundacion").unwrap());
        let j = journal(&quests);
        assert_eq!(j.len(), 1);
        assert!(j[0].origen.contains("Tenoch") && j[0].origen.contains("Tenochtitlan"));
        assert_eq!(j[0].objetivo.as_deref(), Some(find("fundacion").unwrap().pasos[0].objetivo.as_str()));
        quests.get_mut("fundacion").unwrap().terminada = true;
        assert_eq!(journal(&quests)[0].objetivo, None, "cumplida: sin objetivo");
    }
}
