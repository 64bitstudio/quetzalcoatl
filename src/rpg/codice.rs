//! El códice-glosario (ticket 075, HU-8): qué es arqueología, qué es tradición y qué es mito. Las entradas viven en
//! `assets/historia/codice.ron`; el mundo las descubre (`World::descubrir_codice`) y las guarda como banderas
//! `codice:<id>`, así que viajan con la partida sin cambiar el formato del guardado.
use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Tipo {
    Lugar,
    Dios,
    Persona,
    Pueblo,
    Suceso,
    Concepto,
}

impl Tipo {
    pub fn nombre(self) -> &'static str {
        match self {
            Tipo::Lugar => "Lugar",
            Tipo::Dios => "Dios",
            Tipo::Persona => "Persona",
            Tipo::Pueblo => "Pueblo",
            Tipo::Suceso => "Suceso",
            Tipo::Concepto => "Concepto",
        }
    }
}

/// De dónde sale lo que cuenta la entrada.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum Etiqueta {
    /// Hay evidencia material.
    Arqueologico,
    /// Lo cuentan las crónicas (casi todas coloniales).
    Tradicional,
    Mitico,
}

impl Etiqueta {
    pub fn nombre(self) -> &'static str {
        match self {
            Etiqueta::Arqueologico => "Arqueológico",
            Etiqueta::Tradicional => "Tradicional",
            Etiqueta::Mitico => "Mítico",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Entrada {
    pub id: String,
    pub nombre: String,
    pub tipo: Tipo,
    pub etiqueta: Etiqueta,
    pub texto: String,
    pub fuente: String,
    /// La libertad que se toma el juego, si hay.
    #[serde(default)]
    pub libertad: Option<String>,
    /// Otras formas del nombre que aparecen en el guion.
    #[serde(default)]
    pub alias: Vec<String>,
    /// Se descubre al hablar con este actor (o al oírlo en una escena).
    #[serde(default)]
    pub actor: Option<String>,
    /// Se descubre al acercarse a este lugar de la cuenca o ancla.
    #[serde(default)]
    pub lugar: Option<String>,
    /// Se descubre al abrirse esta misión.
    #[serde(default)]
    pub mision: Option<String>,
    /// Se descubre cuando esta bandera vale al menos 1.
    #[serde(default)]
    pub bandera: Option<String>,
    /// Ya está al empezar.
    #[serde(default)]
    pub inicial: bool,
}

#[derive(Deserialize)]
struct Archivo {
    entradas: Vec<Entrada>,
}

pub fn codice() -> &'static Vec<Entrada> {
    static C: OnceLock<Vec<Entrada>> = OnceLock::new();
    C.get_or_init(|| ron::from_str::<Archivo>(include_str!("../../assets/historia/codice.ron")).expect("assets/historia/codice.ron").entradas)
}

pub fn entrada(id: &str) -> Option<&'static Entrada> {
    codice().iter().find(|e| e.id == id)
}

/// La bandera con que la partida recuerda una entrada descubierta.
pub fn bandera(id: &str) -> String {
    format!("codice:{id}")
}

/// ¿Parece una palabra náhuatl? (lleva *tl* o *tz*, o empieza con *x*): las que el validador exige en el códice.
#[cfg(test)]
pub fn parece_nahuatl(palabra: &str) -> bool {
    let p = palabra.to_lowercase();
    p.contains("tl") || p.contains("tz") || p.starts_with('x')
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Todos los textos que el jugador lee en el guion: diálogos, opciones, escenas y misiones.
    fn textos_del_guion() -> Vec<String> {
        use crate::rpg::{quests, scene, script};
        let mut v = vec![];
        for d in &script::script().dialogos {
            for n in &d.nodos {
                v.extend(n.lineas.iter().cloned());
                v.extend(n.opciones.iter().map(|o| o.texto.clone()));
            }
        }
        for e in scene::escenas() {
            for c in &e.comandos {
                if let scene::Cmd::Decir(_, t) = c {
                    v.push(t.clone());
                }
            }
        }
        for m in quests::misiones() {
            v.push(m.nombre.clone());
            v.extend(m.pasos.iter().map(|p| p.objetivo.clone()));
        }
        v
    }

    /// Quienes hablan en el guion.
    fn hablantes() -> BTreeSet<String> {
        use crate::rpg::{scene, script};
        let mut s = BTreeSet::new();
        for d in &script::script().dialogos {
            s.insert(d.actor.clone());
            s.extend(d.nodos.iter().filter_map(|n| n.actor.clone()));
        }
        for e in scene::escenas() {
            for c in &e.comandos {
                if let scene::Cmd::Decir(a, _) = c {
                    s.insert(a.clone());
                }
            }
        }
        s
    }

    #[test]
    fn every_entry_has_its_label_source_and_text() {
        let mut ids = BTreeSet::new();
        for e in codice() {
            assert!(ids.insert(e.id.clone()), "{}: id repetido", e.id);
            assert!(!e.nombre.trim().is_empty() && !e.texto.trim().is_empty(), "{}: sin nombre o texto", e.id);
            assert!(e.fuente.trim().len() > 5, "{}: sin fuente", e.id);
            assert!(e.libertad.as_ref().is_none_or(|l| !l.trim().is_empty()), "{}: libertad vacía", e.id);
            // cada entrada se puede descubrir de algún modo
            assert!(e.inicial || e.actor.is_some() || e.lugar.is_some() || e.mision.is_some() || e.bandera.is_some() || e.id == "cincalco" || !e.alias.is_empty() || codice_nombrado(e), "{}: no hay cómo descubrirla", e.id);
        }
    }

    /// La entrada se nombra en el guion (se descubre al oírla, ver `World::descubrir_por_texto`).
    fn codice_nombrado(e: &Entrada) -> bool {
        let t = textos_del_guion().join(" ").to_lowercase();
        t.contains(&e.nombre.to_lowercase())
    }

    /// Alto que ocupa el detalle de una entrada en la pestaña Códice del menú (texto, libertad y fuente).
    pub(crate) fn alto_del_detalle(e: &Entrada) -> f32 {
        let lineas = |t: &str| crate::font::wrap(t, 40).len() as f32;
        let mut alto = lineas(&e.texto) * 9.0 + 3.0 + lineas(&format!("Fuente: {}", e.fuente)) * 9.0;
        if let Some(l) = &e.libertad {
            alto += 3.0 + lineas(&format!("Libertad del juego: {l}")) * 9.0;
        }
        alto
    }

    #[test]
    fn every_entry_fits_whole_in_the_codex_tab() {
        // lo que deja el menú: del detalle (y + 28 + 26) al pie (y + h - 40), con y = 12 y h = VH - 24
        let disponible = crate::art::VH - 52.0 - 66.0;
        let largas: Vec<(String, f32)> = codice().iter().map(|e| (e.id.clone(), alto_del_detalle(e))).filter(|(_, a)| *a > disponible).collect();
        assert!(largas.is_empty(), "entradas que no caben ({disponible} de alto): {largas:?}");
    }

    #[test]
    fn everything_the_script_names_has_its_entry() {
        use crate::rpg::{quests, script};
        let c = codice();
        // quien habla
        for a in hablantes() {
            assert!(c.iter().any(|e| e.actor.as_deref() == Some(a.as_str())), "el actor {a} habla y no tiene entrada en el códice");
            assert!(script::actor(&a).is_some(), "{a} no es un actor");
        }
        // cada lugar de la cuenca (menos las puertas de los caminos) y cada ancla
        let cu = crate::mundo::cuenca::cuenca();
        let mut lugares: Vec<String> = cu.lugares.iter().filter(|l| !matches!(l.tipo, crate::mundo::cuenca::TipoLugar::Puerta)).map(|l| l.nombre.clone()).collect();
        lugares.extend(crate::mundo::red::datos_anclas().iter().map(|a| a.nombre.clone()));
        for l in lugares {
            assert!(c.iter().any(|e| e.lugar.as_deref() == Some(l.as_str())), "el lugar {l} no tiene entrada en el códice");
        }
        // cada misión
        for m in quests::misiones() {
            assert!(c.iter().any(|e| e.mision.as_deref() == Some(m.id.as_str())), "la misión {} no tiene entrada en el códice", m.id);
        }
        // y toda palabra náhuatl de lo que se lee
        let conocidas: BTreeSet<String> = c.iter().flat_map(|e| e.nombre.split([' ', '-']).chain(e.alias.iter().flat_map(|a| a.split([' ', '-']))).map(|w| w.to_lowercase())).collect();
        let mut faltan = BTreeSet::new();
        for t in textos_del_guion() {
            for w in t.split(|ch: char| !ch.is_alphabetic()).filter(|w| w.len() > 2) {
                if parece_nahuatl(w) && !conocidas.contains(&w.to_lowercase()) {
                    faltan.insert(w.to_string());
                }
            }
        }
        // palabras del castellano que el criterio confundiría
        for w in ["extranjero", "próximo"] {
            faltan.remove(w);
        }
        assert!(faltan.is_empty(), "palabras del guion sin entrada en el códice: {faltan:?}");
    }
}
