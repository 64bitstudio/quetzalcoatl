//! Piloto de la era (ticket 074): juega las misiones del mundo abierto de punta a punta (en modo dios para las
//! pruebas). Va hacia el actor del paso activo (`hacia` en `misiones.ron`), habla, elige la opción `piloto_opcion` de
//! cada decisión, pelea con lo que se le acerca y captura a los rendidos.
use macroquad::prelude::*;

use super::motion::TS;
use super::path::{self, Tile};
use super::world::{Input, World};

fn casilla(p: Vec2) -> Tile {
    ((p.x / TS).floor() as i32, (p.y / TS).floor() as i32)
}

impl World {
    /// Piloto del tramo completo (076): el prólogo del Mictlán y, al despertar en la cuenca, la era de la fundación.
    pub fn auto_tramo(&self, frame: u32) -> Input {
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

    pub fn auto_era(&self, frame: u32) -> Input {
        let mut i = Input::default();
        let pulsa = frame.is_multiple_of(6);
        if self.fade.busy() {
            return i;
        }
        // conversación: avanza y, en las decisiones, toma la opción `piloto_opcion` (o la última si hay menos)
        if let Some(conv) = self.talk {
            let n = self.with_facts(|f| if conv.choosing(f) { conv.options(f).len() } else { 0 });
            let quiere = self.piloto_opcion.min(n.saturating_sub(1));
            if n > 0 && conv.cursor != quiere {
                i.nav_down = pulsa;
            } else {
                i.talk = pulsa;
            }
            return i;
        }
        if self.scene.is_some() {
            i.talk = pulsa;
            return i;
        }
        if self.rendido_al_alcance().is_some() {
            i.talk = pulsa;
            return i;
        }
        let c = self.hero_center();
        if self.foes.iter().any(|f| f.hittable() && (f.center() - c).length() < 140.0) {
            return self.auto_fight(frame);
        }
        if let Some(f) = self.foes.iter().filter(|f| f.rendido()).min_by(|a, b| (a.center() - c).length().total_cmp(&(b.center() - c).length())) {
            return self.ir_a(casilla(f.center()));
        }
        // la misión activa: hacia quien diga su paso
        let journal = super::quests::journal(&self.quests);
        let Some(meta) = journal.iter().find_map(|e| e.objetivo.as_ref().and(e.hacia.clone())) else { return i };
        let Some(letra) = super::script::actor(&meta).and_then(|a| a.letra).map(|l| l as u8) else { return i };
        if self.npc_in_reach() == Some(letra) {
            i.talk = pulsa;
            return i;
        }
        match self.npcs().into_iter().find(|(k, _)| *k == letra) {
            // ya cerca: se arrima directo (el choque lo detiene junto a él)
            Some((_, p)) if (p - c).length() < 2.5 * TS => {
                let d = p - c;
                i.left = d.x < -2.0;
                i.right = d.x > 2.0;
                i.up = d.y < -2.0;
                i.down = d.y > 2.0;
                i
            }
            Some((_, p)) => self.ir_a(casilla(p)),
            None => i,
        }
    }

    /// Camina hacia la casilla `meta` (o la pisable de al lado más cercana) por una ruta A* que se guarda y solo se
    /// recalcula si cambia la meta o el héroe se sale de ella.
    fn ir_a(&self, meta: Tile) -> Input {
        let mut i = Input::default();
        let c = self.hero_center();
        let yo = casilla(c);
        let pasa = |t: Tile| path::walkable(&self.zone, t);
        let destino = if pasa(meta) {
            meta
        } else {
            [(0, 1), (1, 0), (-1, 0), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)]
                .iter()
                .map(|(dx, dy)| (meta.0 + dx, meta.1 + dy))
                .filter(|&t| pasa(t))
                .min_by_key(|t| (t.0 - yo.0).pow(2) + (t.1 - yo.1).pow(2))
                .unwrap_or(meta)
        };
        let mut ruta = self.ruta_piloto.borrow_mut();
        let (ref mut dest, ref mut pasos, _) = *ruta;
        // el punto más avanzado de la ruta que queda al lado del héroe; si no hay, se recalcula
        let junto = |pasos: &[Tile]| pasos.iter().rposition(|t| (t.0 - yo.0).abs() <= 1 && (t.1 - yo.1).abs() <= 1);
        if *dest != destino || junto(pasos).is_none() {
            *dest = destino;
            *pasos = path::astar(&pasa, yo, destino, 400_000).unwrap_or_default();
            pasos.insert(0, yo);
        }
        let siguiente = junto(pasos).map(|k| pasos[k]).unwrap_or(destino);
        // un paso en diagonal se da por la casilla de al lado que esté libre (si no, la esquina lo detiene)
        let (dx, dy) = ((siguiente.0 - yo.0).signum(), (siguiente.1 - yo.1).signum());
        let siguiente = if dx != 0 && dy != 0 && (siguiente.0 - yo.0).abs() <= 1 && (siguiente.1 - yo.1).abs() <= 1 {
            if pasa((yo.0 + dx, yo.1)) {
                (yo.0 + dx, yo.1)
            } else if pasa((yo.0, yo.1 + dy)) {
                (yo.0, yo.1 + dy)
            } else {
                siguiente
            }
        } else {
            siguiente
        };
        let d = vec2(siguiente.0 as f32 * TS + 8.0, siguiente.1 as f32 * TS + 8.0) - c;
        i.left = d.x < -3.0;
        i.right = d.x > 3.0;
        i.up = d.y < -3.0;
        i.down = d.y > 3.0;
        i
    }
}
