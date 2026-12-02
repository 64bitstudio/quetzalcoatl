//! Pilotos de la historia (073, 074, 076): juegan el prólogo, la era y el tramo de punta a punta (en modo dios para
//! las pruebas). Desde el ticket 077 dan **órdenes** (`orden::Intencion`), como el mouse: ir a, atacar, interactuar.
//! Solo el diálogo y las escenas se llevan con teclas (avanzar y elegir opción).
use macroquad::prelude::*;

use super::motion::TS;
use super::orden::{Intencion, Mando, Objetivo};
use super::world::{Input, World};
use super::zone::Cell;

impl World {
    /// Piloto del tramo completo (076): el prólogo del Mictlán y, al despertar en la cuenca, la era de la fundación.
    pub fn auto_tramo(&self, frame: u32) -> Mando {
        if !self.flags.contains_key("prologo") && self.zone.id == "huesos" {
            self.auto_prologo(frame)
        } else {
            self.auto_era(frame)
        }
    }

    /// Dónde va el piloto del tramo, para el vigilante de trabas: zona y paso de la misión activa.
    pub fn progreso_tramo(&self) -> String {
        let paso = super::quests::journal(&self.quests).into_iter().find_map(|e| e.objetivo.map(|o| format!("{}: {o}", e.nombre))).unwrap_or_default();
        format!("{} · {} · huesos={} capturas={}", self.zone.id, paso, self.flags.get("huesos").copied().unwrap_or(0), self.flags.get("capturas_mision").copied().unwrap_or(0))
    }

    /// Conversación o escena: avanza, y en las opciones lleva el cursor a la que diga `quiere` (de los textos).
    fn piloto_dialogo(&self, frame: u32, quiere: impl Fn(&[String]) -> usize) -> Option<Mando> {
        let pulsa = frame.is_multiple_of(6);
        if let Some(conv) = self.talk {
            let opts: Vec<String> = self.with_facts(|f| if conv.choosing(f) { conv.options(f).iter().map(|(_, o)| o.texto.clone()).collect() } else { vec![] });
            let mut i = Input::default();
            if !opts.is_empty() && conv.cursor != quiere(&opts).min(opts.len() - 1) {
                i.nav_down = pulsa;
            } else {
                i.talk = pulsa;
            }
            return Some(Mando::teclas(i));
        }
        if self.scene.is_some() {
            return Some(Mando::teclas(Input { talk: pulsa, ..Default::default() }));
        }
        None
    }

    /// El enemigo que se puede golpear más cercano dentro de `radio`.
    fn enemigo_cerca(&self, radio: f32) -> Option<u32> {
        let c = self.hero_center();
        self.foes.iter().filter(|f| f.hittable() && (f.center() - c).length() < radio).min_by(|a, b| (a.center() - c).length().total_cmp(&(b.center() - c).length())).map(|f| f.id)
    }

    /// Piloto del prólogo (073): cruza los pasos, pelea lo que le estorba, resuelve el caracol con astucia (gusanos y
    /// abejas) y huye hasta el hoyo. Para la prueba de punta a punta y `QZ_AUTO=prologo`.
    pub fn auto_prologo(&self, frame: u32) -> Mando {
        if self.fade.busy() {
            return Mando::default();
        }
        let astucia = |o: &[String]| o.iter().position(|t| t.contains("abejas")).or_else(|| o.iter().position(|t| t.contains("gusanos"))).unwrap_or(0);
        if let Some(m) = self.piloto_dialogo(frame, astucia) {
            return m;
        }
        if let Some(id) = self.enemigo_cerca(56.0) {
            return Mando::orden(Intencion::Atacar(id));
        }
        if !self.flags.get("huesos").is_some_and(|&v| v >= 1) {
            return Mando::orden(Intencion::Interactuar(Objetivo::Habitante(b'd')));
        }
        match self.zone.tiles_of(Cell::Disparador(b'2')).first() {
            Some(&(x, y)) => Mando::orden(Intencion::IrA(vec2(x as f32 * TS + 8.0, y as f32 * TS + 8.0))),
            None => Mando::default(),
        }
    }

    /// Piloto de la era (074): va hacia el actor del paso activo (`hacia` en `misiones.ron`), habla, elige la opción
    /// `piloto_opcion` de cada decisión, pelea con lo que se le acerca y captura a los rendidos.
    pub fn auto_era(&self, frame: u32) -> Mando {
        if self.fade.busy() {
            return Mando::default();
        }
        let opcion = self.piloto_opcion;
        if let Some(m) = self.piloto_dialogo(frame, |_| opcion) {
            return m;
        }
        if let Some(id) = self.enemigo_cerca(140.0) {
            return Mando::orden(Intencion::Atacar(id));
        }
        let c = self.hero_center();
        if let Some(f) = self.foes.iter().filter(|f| f.rendido()).min_by(|a, b| (a.center() - c).length().total_cmp(&(b.center() - c).length())) {
            return Mando::orden(Intencion::Interactuar(Objetivo::Rendido(f.id)));
        }
        // la misión activa: hacia quien diga su paso
        let journal = super::quests::journal(&self.quests);
        let Some(meta) = journal.iter().find_map(|e| e.objetivo.as_ref().and(e.hacia.clone())) else { return Mando::default() };
        match super::script::actor(&meta).and_then(|a| a.letra) {
            Some(l) => Mando::orden(Intencion::Interactuar(Objetivo::Habitante(l as u8))),
            None => Mando::default(),
        }
    }
}
